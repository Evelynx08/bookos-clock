"""Prueba el servicio real sin pantalla, audio ni notificaciones del usuario."""
from datetime import datetime, timedelta
from pathlib import Path
import json
import os
import signal
import socket
import subprocess
import tempfile
import time

RAIZ = Path(__file__).resolve().parents[1]
BINARIO = RAIZ / "target/debug/bookos-clock"


def probar():
    with tempfile.TemporaryDirectory(prefix="reloj-servicio-") as temporal:
        base = Path(temporal)
        config = base / "config"
        datos = config / "bookos-clock"
        datos.mkdir(parents=True)
        herramientas = base / "bin"
        herramientas.mkdir()
        registro = base / "eventos.jsonl"
        auxiliar = herramientas / "auxiliar"
        auxiliar.write_text("""#!/usr/bin/python3
import json, os, sys, time
from pathlib import Path
nombre = Path(sys.argv[0]).name
with open(os.environ['RELOJ_REGISTRO'], 'a') as salida:
    salida.write(json.dumps([nombre, sys.argv[1:]]) + '\\n')
if nombre == 'pactl': print('Mute: no')
if nombre == 'notify-send' and Path(os.environ['RELOJ_ESPERA']).exists():
    Path(os.environ['RELOJ_PID']).write_text(str(os.getpid()))
    time.sleep(10)
accion = Path(os.environ['RELOJ_ACCION'])
if nombre == 'notify-send' and accion.exists():
    prefijo = accion.read_text()
    accion.unlink()
    print(next(a.split('=')[0] for a in sys.argv[1:] if a.startswith(prefijo + ':')))
""")
        auxiliar.chmod(0o755)
        for nombre in ["notify-send", "pactl", "canberra-gtk-play", "paplay"]:
            (herramientas / nombre).symlink_to(auxiliar)
        entorno = os.environ | {"XDG_CONFIG_HOME": str(config), "RELOJ_REGISTRO": str(registro), "RELOJ_ACCION": str(base / "accion"), "RELOJ_ESPERA": str(base / "espera"), "RELOJ_PID": str(base / "aviso.pid"), "PATH": str(herramientas) + os.pathsep + os.environ["PATH"]}
        for nombre in ["WAYLAND_DISPLAY", "DISPLAY", "DBUS_SESSION_BUS_ADDRESS"]:
            entorno.pop(nombre, None)
        entorno["DBUS_SESSION_BUS_ADDRESS"] = "unix:path=/no-existe-reloj"
        log = (base / "servicio.log").open("w")
        servicio = None

        def arrancar():
            nonlocal servicio
            servicio = subprocess.Popen([str(BINARIO), "--servicio"], env=entorno, stdout=log, stderr=log)
            limite = time.monotonic() + 10
            while True:
                try:
                    return pedir("Consultar")
                except (OSError, ValueError):
                    if servicio.poll() is not None or time.monotonic() > limite:
                        raise AssertionError((base / "servicio.log").read_text())
                    time.sleep(.05)

        def detener():
            if servicio is not None and servicio.poll() is None:
                servicio.send_signal(signal.SIGCONT)
                servicio.terminate()
                servicio.wait(timeout=5)

        def pedir(orden):
            with socket.socket(socket.AF_UNIX) as conexion:
                conexion.settimeout(3)
                conexion.connect(str(datos / "sesion/motor.sock"))
                conexion.sendall(json.dumps(orden).encode() + b"\n")
                partes = []
                while bloque := conexion.recv(65536):
                    partes.append(bloque)
            return json.loads(b"".join(partes))

        def esperar(condicion):
            limite = time.monotonic() + 5
            while time.monotonic() < limite:
                if condicion():
                    return
                time.sleep(.05)
            raise AssertionError("No se cumplió la condición del servicio")

        def eventos():
            return [json.loads(linea) for linea in registro.read_text().splitlines()] if registro.exists() else []

        try:
            ahora = datetime.now().astimezone()
            vencida = ahora - timedelta(minutes=10)
            anterior = int((vencida - timedelta(minutes=1)).timestamp())
            estado = {"alarms": [{"hour": vencida.hour, "minute": vencida.minute, "label": "Alarma sin ventana", "enabled": True}], "ultimo_chequeo": {"secs_since_epoch": anterior, "nanos_since_epoch": 0}}
            (datos / "state.json").write_text(json.dumps(estado))
            e = arrancar()
            assert not e["estado"]["alarms"][0]["enabled"], e
            assert e["timbre"]["alarma"]["label"] == "Alarma sin ventana", e
            esperar(lambda: any(n == "notify-send" for n, _ in eventos()))
            notificaciones = [args for n, args in eventos() if n == "notify-send"]
            assert any("--action" in args and "Alarma sin ventana" in args for args in notificaciones)
            assert pedir("PosponerAlarma")["pospuestas"] == 1
            detener()
            e = arrancar()
            assert e["pospuestas"] == 1 and e["timbre"] is None, e
            duplicado = subprocess.run([str(BINARIO), "--servicio"], env=entorno, capture_output=True, timeout=5)
            assert duplicado.returncode == 0, duplicado.stderr
            assert pedir("Consultar")["pospuestas"] == 1
            e = pedir({"IniciarTimer": 1})
            assert "EnMarcha" in e["timer"], e
            servicio.send_signal(signal.SIGSTOP)
            time.sleep(1.3)
            servicio.send_signal(signal.SIGCONT)
            esperar(lambda: "Cumplido" in pedir("Consultar")["timer"])
            esperar(lambda: len([1 for n, _ in eventos() if n == "notify-send"]) == len(notificaciones) + 1)
            cantidad = len([1 for n, _ in eventos() if n == "notify-send"])
            time.sleep(.25)
            assert len([1 for n, _ in eventos() if n == "notify-send"]) == cantidad
            detener()
            e = arrancar()
            assert "Cumplido" in e["timer"], e
            time.sleep(.25)
            assert len([1 for n, _ in eventos() if n == "notify-send"]) == cantidad
            assert pedir("CancelarTimer")["timer"] == "Inactivo"
            pedir({"IniciarTimer": 60})
            e = pedir("AlternarTimer")
            restante = e["timer"]["Pausado"]["restante"]
            detener()
            e = arrancar()
            assert e["timer"]["Pausado"]["restante"] == restante
            assert "EnMarcha" in pedir("AlternarTimer")["timer"]
            pedir("CancelarTimer")
            guardado = json.loads((datos / "state.json").read_text())
            assert not guardado["alarms"][0]["enabled"]
            assert guardado["pospuestas"] and guardado["timer"] == "Inactivo"
            assert not (datos / "state.json.tmp").exists()
            (base / "accion").write_text("alarma-posponer")
            ahora = datetime.now().astimezone()
            pedir({"GuardarAlarma": {"indice": None, "alarma": {"hour": ahora.hour, "minute": ahora.minute, "label": "Acción desde notificación", "enabled": True}}})
            esperar(lambda: pedir("Consultar")["pospuestas"] == 2)
            assert pedir("Consultar")["timbre"] is None
            (base / "espera").touch()
            pedir({"GuardarAlarma": {"indice": None, "alarma": {"hour": ahora.hour, "minute": ahora.minute, "label": "Limpieza de notificación", "enabled": True}}})
            esperar(lambda: (base / "aviso.pid").exists())
            pid_aviso = int((base / "aviso.pid").read_text())
            pedir("CancelarTimer")
            os.kill(pid_aviso, 0)
            pedir("DetenerAlarma")
            def aviso_recogido():
                try:
                    os.kill(pid_aviso, 0)
                    return False
                except ProcessLookupError:
                    return True
            esperar(aviso_recogido)
            (base / "espera").unlink()
            detener()
            contenido_roto = '{"alarms":'
            (datos / "state.json").write_text(contenido_roto)
            roto = subprocess.run([str(BINARIO), "--servicio"], env=entorno, capture_output=True, timeout=5)
            assert roto.returncode != 0
            assert (datos / "state.json").read_text() == contenido_roto
            (datos / "state.json").write_text("{}")
            lanzador = subprocess.Popen([str(BINARIO), "--segundo-plano"], env=entorno, stdout=log, stderr=log, start_new_session=True)
            try:
                assert lanzador.wait(timeout=10) == 0
                assert pedir("Consultar")["timer"] == "Inactivo"
                segundo = subprocess.run([str(BINARIO), "--segundo-plano"], env=entorno, capture_output=True, timeout=5)
                assert segundo.returncode == 0, segundo.stderr
                assert pedir("Consultar")["timer"] == "Inactivo"
            finally:
                os.killpg(lanzador.pid, signal.SIGTERM)
            print("Servicio: alarma sin ventana, posposición, instancia única, vencimiento tras pausa del proceso, persistencia y protección de datos correctos", flush=True)
        finally:
            detener()
            log.close()


if __name__ == "__main__":
    probar()
