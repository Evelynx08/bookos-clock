"""Pruebas reales de ventana; requieren un binario con --features comprobacion."""
from pathlib import Path
import json
import os
import subprocess
import socket
import tempfile
import time

RAIZ = Path(__file__).resolve().parents[1]


def probar(idioma):
    with tempfile.TemporaryDirectory(prefix="bookos-clock-prueba-") as temporal:
        base = Path(temporal)
        config = base / "config"
        (config / "bookos").mkdir(parents=True)
        (config / "bookos/settings.json").write_text(json.dumps({"AppLanguage": idioma}))
        orden = base / "orden.json"
        respuesta = orden.with_suffix(".respuesta")
        entorno = os.environ | {"XDG_CONFIG_HOME": str(config), "BOOKOS_CLOCK_PRUEBA": str(orden)}
        with (base / "registro.log").open("w") as registro:
            servicio = subprocess.Popen([str(RAIZ / "target/debug/bookos-clock"), "--servicio"], env=entorno, stdout=registro, stderr=registro)
            limite = time.monotonic() + 10
            ruta_socket = config / "bookos-clock/sesion/motor.sock"
            while not ruta_socket.exists():
                if servicio.poll() is not None or time.monotonic() > limite:
                    servicio.terminate()
                    servicio.wait(timeout=5)
                    raise AssertionError((base / "registro.log").read_text())
                time.sleep(.05)
            app = subprocess.Popen([str(RAIZ / "target/debug/bookos-clock")], env=entorno, stdout=registro, stderr=registro)
            def enviar(**datos):
                respuesta.unlink(missing_ok=True)
                auxiliar = base / "orden.tmp"
                auxiliar.write_text(json.dumps(datos))
                auxiliar.replace(orden)
                limite = time.monotonic() + 15
                while not respuesta.exists():
                    if app.poll() is not None:
                        raise AssertionError((base / "registro.log").read_text())
                    if time.monotonic() > limite:
                        raise AssertionError("La ventana no respondió a " + str(datos))
                    time.sleep(.03)
                salida = json.loads(respuesta.read_text())
                if salida.get("error") and "seccion" not in salida:
                    raise AssertionError(salida)
                time.sleep(.12)
                return salida
            def pedir_servicio(peticion):
                with socket.socket(socket.AF_UNIX) as conexion:
                    conexion.settimeout(3)
                    conexion.connect(str(ruta_socket))
                    conexion.sendall(json.dumps(peticion).encode() + b"\n")
                    partes = []
                    while bloque := conexion.recv(65536):
                        partes.append(bloque)
                return json.loads(b"".join(partes))
            def estado():
                return enviar(accion="estado")
            def tecla(tecla):
                enviar(accion="tecla", tecla=tecla)
            def clic(x, y, veces=1):
                enviar(accion="clic", x=x, y=y, veces=veces)
            def texto(texto):
                enviar(accion="texto", texto=texto)
            try:
                assert estado()["idioma"] == idioma, "El idioma no coincide con Ajustes de BookOS"
                enviar(accion="activar")
                tecla("right")
                assert estado()["seccion"] == "alarms"
                clic(868, 93)
                for x, valor in [(410, "7"), (510, "30")]:
                    clic(x, 188, 2)
                    tecla("secondary-a")
                    texto(valor)
                    tecla("enter")
                clic(440, 344)
                texto("Despertar")
                clic(323, 425)
                clic(539, 556)
                alarma = estado()["alarmas"][0]
                assert (alarma["hour"], alarma["minute"], alarma["label"], alarma["days"]) == (7, 30, "Despertar", [0]), alarma
                clic(800, 175)
                assert not estado()["alarmas"][0]["enabled"]
                clic(800, 175)
                assert estado()["alarmas"][0]["enabled"]
                tecla("right")
                clic(868, 93)
                texto("londres" if idioma == "es" else "london")
                tecla("enter")
                assert estado()["ciudades"][0]["tz"] == "Europe/London"
                tecla("right")
                clic(460, 445)
                time.sleep(.35)
                assert estado()["corriendo"]
                clic(584, 445)
                assert estado()["vueltas"] == 1
                # Con vueltas el contenido deja de estar centrado; el botón cambia de sitio.
                clic(468, 309)
                e = estado()
                assert not e["corriendo"], e
                antes = e["cronometro"]
                time.sleep(.25)
                assert estado()["cronometro"] == antes
                clic(344, 309)
                assert estado()["cronometro"] == 0
                # Regresión: al retirar Reiniciar, las flechas deben seguir navegando.
                tecla("right")
                assert estado()["seccion"] == "timer"
                for x, valor in [(460, "0"), (578, "30")]:
                    clic(x, 328, 2)
                    tecla("secondary-a")
                    texto(valor)
                    tecla("enter")
                clic(460, 496)
                assert "EnMarcha" in estado()["timer"]
                clic(530, 456)
                e = estado()
                assert "Pausado" in e["timer"], e
                antes = e["restante"]
                time.sleep(.3)
                assert estado()["restante"] == antes
                clic(530, 456)
                assert "EnMarcha" in estado()["timer"]
                clic(400, 456)
                assert estado()["timer"] == "Inactivo"
                assert estado()["ruedas"][:3] == [0, 5, 0]
                for x in [460,578]:
                    clic(x,328,2)
                    tecla("secondary-a")
                    texto("0")
                    tecla("enter")
                clic(460,496)
                assert estado()["timer"] == "Inactivo", "Una duración nula no inicia ni publica una cuenta atrás"
                tecla("right")
                assert estado()["seccion"] == "settings"
                guardado = json.loads((config / "bookos-clock/state.json").read_text())
                assert guardado["alarms"][0]["label"] == "Despertar"
                assert guardado["cities"][0]["tz"] == "Europe/London"
                tecla("f11")
                assert estado()["seccion"] == "clock"
                tecla("escape")
                assert estado()["error"] is None, estado()
                pedir_servicio({"IniciarTimer": 60})
                orden.write_text(json.dumps({"accion": "cerrar"}))
                app.wait(timeout=5)
                assert servicio.poll() is None, "Cerrar la ventana no debe terminar el servicio"
                assert "EnMarcha" in pedir_servicio("Consultar")["timer"]
                app = subprocess.Popen([str(RAIZ / "target/debug/bookos-clock")], env=entorno, stdout=registro, stderr=registro)
                limite = time.monotonic() + 5
                while "EnMarcha" not in (e := estado())["timer"]:
                    if time.monotonic() > limite:
                        raise AssertionError("La ventana no recuperó el temporizador: " + str(e))
                assert 40_000 < e["restante"] <= 60_000, e
                pedir_servicio("CancelarTimer")
                print(f"Flujos de ventana ({idioma}): correctos", flush=True)
            finally:
                if app.poll() is None:
                    orden.write_text(json.dumps({"accion": "cerrar"}))
                    try:
                        app.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        app.terminate()
                        app.wait(timeout=5)
                servicio.terminate()
                servicio.wait(timeout=5)


if __name__ == "__main__":
    probar("es")
    probar("en")
