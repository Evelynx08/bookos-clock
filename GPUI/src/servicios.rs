use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
const DESTINO: &str = "org.bookos.Desktop";
const RUTA: &str = "/org/bookos/Desktop";
const ACTIVIDAD: &str = "com.bookos.clock";
pub const SONIDO: &str = "alarm-clock-elapsed";
pub const SONIDOS: [&str; 8] = [
    SONIDO,
    "bell",
    "complete",
    "message",
    "phone-incoming-call",
    "service-login",
    "service-logout",
    "trash-empty",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoAviso {
    Alarma,
    Temporizador,
}

#[derive(Clone)]
pub enum Orden {
    Reconectar,
    Motor(Box<crate::motor::Peticion>),
    CerrarAviso(TipoAviso),
    Avisar {
        tipo: TipoAviso,
        titulo: String,
        cuerpo: String,
        acciones: Vec<(String, String)>,
    },
    Reproducir(String, bool),
    Detener,
    Publicar(Value),
    CerrarActividad,
    Importar(String),
    Borrar(PathBuf),
    RecargarTema,
    Salir,
}
pub enum Evento {
    Motor(Box<crate::motor::Instantanea>, bool),
    Error(String, Option<Orden>),
    Importado(String),
    Borrado(String),
    Accion(String),
    Tema(bool),
}
pub fn directorio() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        })
        .join("bookos-clock")
}
pub fn cargar() -> Result<super::modelo::Estado, String> {
    match fs::read_to_string(directorio().join("state.json")) {
        Ok(texto) => serde_json::from_str(&texto).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e.to_string()),
    }
}
pub fn sonidos_usuario() -> Result<Vec<(String, String)>, io::Error> {
    let dir = directorio().join("sounds");
    let entradas = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut sonidos = Vec::new();
    for entrada in entradas {
        let p = entrada?.path();
        if p.is_file() {
            sonidos.push((
                p.to_string_lossy().into_owned(),
                p.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            ));
        }
    }
    sonidos.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(sonidos)
}
fn parar(reproductor: &mut Option<Child>) {
    if let Some(mut hijo) = reproductor.take() {
        let _ = hijo.kill();
        if let Err(e) = hijo.wait() {
            eprintln!("No se pudo recoger el reproductor: {e}");
        }
    }
}
fn cerrar_avisos(avisos: &mut Vec<(TipoAviso, Child)>, tipo: Option<TipoAviso>) {
    avisos.retain_mut(|(grupo, aviso)| {
        if tipo.is_some_and(|t| t != *grupo) {
            return true;
        }
        let _ = aviso.kill();
        if let Err(e) = aviso.wait() {
            eprintln!("No se pudo recoger la notificación: {e}");
        }
        false
    });
}
fn reproducir(sonido: &str, silencio: bool) -> io::Result<Option<Child>> {
    if silencio {
        let salida = Command::new("pactl")
            .args(["get-sink-mute", "@DEFAULT_SINK@"])
            .env("LC_ALL", "C")
            .output()?;
        if !salida.status.success() {
            return Err(io::Error::other(
                String::from_utf8_lossy(&salida.stderr).into_owned(),
            ));
        }
        if String::from_utf8_lossy(&salida.stdout).contains("yes") {
            return Ok(None);
        }
    }
    let lanzar = |bin: &str, args: &[&str]| {
        Command::new(bin)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    if sonido.starts_with('/') {
        lanzar("paplay", &[sonido]).or_else(|_| {
            lanzar(
                "ffplay",
                &["-nodisp", "-autoexit", "-loglevel", "quiet", sonido],
            )
        })
    } else {
        lanzar("canberra-gtk-play", &["-i", sonido]).or_else(|_| {
            lanzar(
                "paplay",
                &[&format!(
                    "/usr/share/sounds/freedesktop/stereo/{sonido}.oga"
                )],
            )
        })
    }
    .map(Some)
}

fn importar(titulo: &str) -> Result<Option<String>, String> {
    let salida = std::env::temp_dir().join(format!(
        "bookos-clock-pick-{}-{}.txt",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    let resultado = (|| {
        let mut orden = Command::new("bookos-explorer");
        orden.arg("--bookos-portal").arg(&salida).args([
            "--pick-mode",
            "open",
            "--pick-title",
            titulo,
        ]);
        for patron in [
            "*.mp3", "*.ogg", "*.oga", "*.wav", "*.flac", "*.m4a", "*.opus",
        ] {
            orden.args(["--pick-pattern", patron]);
        }
        let status = orden.status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("bookos-explorer: {status}"));
        }
        let texto = match fs::read_to_string(&salida) {
            Ok(s) => s,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        let Some(origen) = texto.lines().next().filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let nombre = Path::new(origen)
            .file_name()
            .ok_or("nombre de archivo vacío")?;
        let dir = directorio().join("sounds");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut destino = dir.join(nombre);
        // Importar dos audios homónimos no debe cambiar el sonido de alarmas existentes.
        if destino.exists() {
            destino = dir.join(format!(
                "{}-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_nanos(),
                nombre.to_string_lossy()
            ));
        }
        fs::copy(origen, &destino).map_err(|e| e.to_string())?;
        Ok(Some(destino.to_string_lossy().into_owned()))
    })();
    if let Err(e) = fs::remove_file(salida)
        && e.kind() != io::ErrorKind::NotFound
    {
        eprintln!("No se pudo limpiar el selector: {e}");
    }
    resultado
}
fn borrar(ruta: &Path) -> Result<(), String> {
    let dir = directorio()
        .join("sounds")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let real = ruta.canonicalize().map_err(|e| e.to_string())?;
    if real.parent() != Some(dir.as_path()) {
        return Err("archivo fuera de los sonidos del reloj".into());
    }
    fs::remove_file(real).map_err(|e| e.to_string())
}
pub fn iniciar() -> (Sender<Orden>, Receiver<Evento>) {
    iniciar_con_motor(true)
}
pub fn iniciar_auxiliar() -> (Sender<Orden>, Receiver<Evento>) {
    iniciar_con_motor(false)
}
fn iniciar_con_motor(consultar_motor: bool) -> (Sender<Orden>, Receiver<Evento>) {
    let (ordenes, rx) = mpsc::channel::<Orden>();
    let (tx, eventos) = mpsc::channel();
    if !consultar_motor {
        let señales = tx.clone();
        thread::spawn(move || {
            let Ok(conn) = zbus::blocking::Connection::session() else {
                return;
            };
            let Ok(proxy) = zbus::blocking::Proxy::new(&conn, DESTINO, RUTA, DESTINO) else {
                return;
            };
            let Ok(mensajes) = proxy.receive_signal("ActivityAction") else {
                return;
            };
            for mensaje in mensajes {
                if let Ok((app, accion, _)) =
                    mensaje.body().deserialize::<(String, String, String)>()
                    && app == ACTIVIDAD
                    && señales.send(Evento::Accion(accion)).is_err()
                {
                    break;
                }
            }
        });
    }
    thread::spawn(move || {
        let conn = zbus::blocking::Connection::session().ok();
        let mut reproductor: Option<Child> = None;
        let mut avisos: Vec<(TipoAviso, Child)> = Vec::new();
        loop {
            if consultar_motor {
                let evento = match crate::motor::consultar(&crate::motor::Peticion::Consultar) {
                    Ok(v) => Evento::Motor(Box::new(v), false),
                    Err(e) => Evento::Error(e, Some(Orden::Reconectar)),
                };
                if tx.send(evento).is_err() {
                    break;
                }
            }
            avisos.retain_mut(|(_, aviso)| match aviso.try_wait() {
                Ok(None) => true,
                Ok(Some(estado)) => {
                    if estado.success() {
                        let mut accion = String::new();
                        if let Some(mut salida) = aviso.stdout.take() {
                            match salida.read_to_string(&mut accion) {
                                Ok(_) if !accion.trim().is_empty() => {
                                    let _ = tx.send(Evento::Accion(accion.trim().to_owned()));
                                }
                                Ok(_) => (),
                                Err(e) => {
                                    let _ = tx.send(Evento::Error(e.to_string(), None));
                                }
                            }
                        }
                    } else {
                        let _ = tx.send(Evento::Error(
                            format!("Notificación del reloj: {estado}"),
                            None,
                        ));
                    }
                    false
                }
                Err(e) => {
                    let _ = tx.send(Evento::Error(e.to_string(), None));
                    let _ = aviso.kill();
                    if let Err(e) = aviso.wait() {
                        eprintln!("No se pudo recoger la notificación: {e}");
                    }
                    false
                }
            });
            if let Some(hijo) = &mut reproductor {
                match hijo.try_wait() {
                    Ok(Some(estado)) => {
                        reproductor = None;
                        if !estado.success() {
                            let _ = tx.send(Evento::Error(
                                format!("reproductor de audio: {estado}"),
                                None,
                            ));
                        }
                    }
                    Ok(None) => (),
                    Err(e) => {
                        let _ = tx.send(Evento::Error(e.to_string(), None));
                        parar(&mut reproductor);
                    }
                }
            }
            let orden = if reproductor.is_some() || !avisos.is_empty() || consultar_motor {
                match rx.recv_timeout(std::time::Duration::from_millis(200)) {
                    Ok(o) => o,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match rx.recv() {
                    Ok(o) => o,
                    Err(_) => break,
                }
            };
            let reintento = orden.clone();
            let resultado: Result<(), String> = match orden {
                Orden::Reconectar => crate::motor::asegurar(),
                Orden::Motor(p) => crate::motor::consultar(&p).map(|v| {
                    let _ = tx.send(Evento::Motor(Box::new(v), true));
                }),
                Orden::CerrarAviso(tipo) => {
                    cerrar_avisos(&mut avisos, Some(tipo));
                    Ok(())
                }
                Orden::Avisar {
                    tipo,
                    titulo,
                    cuerpo,
                    acciones,
                } => {
                    cerrar_avisos(&mut avisos, Some(tipo));
                    let mut comando = Command::new("notify-send");
                    comando.args([
                        "-a",
                        "bookos-clock",
                        "-i",
                        "bookos-clock",
                        "-u",
                        "critical",
                        "-t",
                        "0",
                    ]);
                    for (id, texto) in acciones {
                        comando.arg("--action").arg(format!("{id}={texto}"));
                    }
                    comando
                        .args(["--", &titulo, &cuerpo])
                        .stdout(Stdio::piped())
                        .spawn()
                        .map(|aviso| avisos.push((tipo, aviso)))
                        .map_err(|e| e.to_string())
                }
                Orden::Reproducir(s, m) => {
                    parar(&mut reproductor);
                    match reproducir(&s, m) {
                        Ok(p) => {
                            reproductor = p;
                            Ok(())
                        }
                        Err(e) => Err(e.to_string()),
                    }
                }
                Orden::Detener => {
                    parar(&mut reproductor);
                    Ok(())
                }
                Orden::Importar(t) => {
                    let respuesta = tx.clone();
                    thread::spawn(move || match importar(&t) {
                        Ok(Some(s)) => {
                            let _ = respuesta.send(Evento::Importado(s));
                        }
                        Ok(None) => (),
                        Err(e) => {
                            let _ = respuesta.send(Evento::Error(e, Some(Orden::Importar(t))));
                        }
                    });
                    Ok(())
                }
                Orden::Borrar(p) => borrar(&p).map(|()| {
                    let _ = tx.send(Evento::Borrado(p.to_string_lossy().into_owned()));
                }),
                Orden::Publicar(v) => {
                    if let Some(c) = &conn {
                        match zbus::blocking::Proxy::new(c, DESTINO, RUTA, DESTINO).and_then(|p| {
                            p.call::<_, _, bool>(
                                "PublishActivity",
                                &(ACTIVIDAD, "timer", v.to_string()),
                            )
                        }) {
                            Ok(true) => (),
                            Ok(false) => eprintln!("El escritorio rechazó la actividad del reloj"),
                            Err(e) => eprintln!("Isla no disponible: {e}"),
                        }
                    }
                    Ok(())
                }
                Orden::CerrarActividad => {
                    if let Some(c) = &conn {
                        let r = zbus::blocking::Proxy::new(c, DESTINO, RUTA, DESTINO)
                            .and_then(|p| p.call::<_, _, bool>("CloseActivity", &(ACTIVIDAD,)));
                        if let Err(e) = r {
                            eprintln!("No se pudo cerrar la actividad: {e}");
                        }
                    }
                    Ok(())
                }
                Orden::RecargarTema => {
                    if let Some(c) = &conn {
                        let r = zbus::blocking::Proxy::new(c, DESTINO, RUTA, DESTINO)
                            .and_then(|p| p.call::<_, _, String>("GetConfig", &()));
                        if let Ok(s) = r
                            && let Ok(v) = serde_json::from_str::<Value>(&s)
                            && let Some(t) = v.get("tema_efectivo").and_then(Value::as_str)
                        {
                            let _ = tx.send(Evento::Tema(t == "oscuro"));
                        }
                    }
                    Ok(())
                }
                Orden::Salir => {
                    parar(&mut reproductor);
                    cerrar_avisos(&mut avisos, None);
                    break;
                }
            };
            if let Err(e) = resultado {
                let _ = tx.send(Evento::Error(e, Some(reintento)));
            }
        }
        parar(&mut reproductor);
        cerrar_avisos(&mut avisos, None);
    });
    (ordenes, eventos)
}
pub fn actividad(timer: &super::modelo::Temporizador, idioma: super::idioma::Idioma) -> Value {
    use super::modelo::Temporizador;
    let cumplido = matches!(timer, Temporizador::Cumplido { .. });
    json!({"activo":matches!(timer,Temporizador::EnMarcha{..}|Temporizador::Cumplido{..}),"pausado":matches!(timer,Temporizador::Pausado{..}),"titulo":if cumplido {idioma.texto("Tiempo cumplido","Time is up")} else {idioma.texto("Temporizador","Timer")},"subtitulo":if cumplido {idioma.texto("Cuenta atrás finalizada","Countdown finished")}else{""},"restante_ms":timer.restante_ms(),"duracion_ms":timer.total_ms()})
}
