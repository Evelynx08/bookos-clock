use crate::{
    idioma::Idioma,
    modelo::{Ajustes, Alarma, Ciudad, Estado, Temporizador},
    servicios::{self, Evento, Orden, TipoAviso},
};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant, SystemTime},
};

#[derive(Clone, Serialize, Deserialize)]
pub enum Peticion {
    Consultar,
    Preferencias {
        settings: Ajustes,
        cities: Vec<Ciudad>,
        theme: String,
    },
    GuardarAlarma {
        indice: Option<usize>,
        alarma: Alarma,
    },
    BorrarAlarma(usize),
    HabilitarAlarma(usize),
    DeshabilitarAlarma(usize),
    RetirarSonido(String),
    IniciarTimer(u64),
    AlternarTimer,
    CancelarTimer,
    PosponerTimer,
    DetenerAlarma,
    PosponerAlarma,
    #[cfg(feature = "comprobacion")]
    ProbarAlarma(Alarma),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Timbre {
    pub alarma: Alarma,
    pub hora: String,
    inicio: SystemTime,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Datos {
    #[serde(flatten)]
    estado: Estado,
    timer: Temporizador,
    timbre: Option<Timbre>,
    pospuestas: Vec<(SystemTime, Alarma)>,
    ultimo_chequeo: Option<SystemTime>,
}

#[derive(Serialize, Deserialize)]
pub struct Instantanea {
    pub estado: Estado,
    pub timer: Temporizador,
    pub timbre: Option<Timbre>,
    pub pospuestas: usize,
    pub error: Option<String>,
}

fn carpeta() -> PathBuf {
    servicios::directorio().join("sesion")
}
fn socket() -> PathBuf {
    carpeta().join("motor.sock")
}
fn preparar_carpeta() -> io::Result<()> {
    fs::create_dir_all(carpeta())?;
    fs::set_permissions(carpeta(), fs::Permissions::from_mode(0o700))
}

pub fn consultar(peticion: &Peticion) -> Result<Instantanea, String> {
    let mut conexion =
        UnixStream::connect(socket()).map_err(|e| format!("Servicio del reloj: {e}"))?;
    conexion
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    conexion
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut conexion, peticion).map_err(|e| e.to_string())?;
    conexion.write_all(b"\n").map_err(|e| e.to_string())?;
    serde_json::from_reader(BufReader::new(conexion))
        .map_err(|e| format!("Respuesta del reloj: {e}"))
}

pub fn asegurar() -> Result<(), String> {
    if consultar(&Peticion::Consultar).is_ok() {
        return Ok(());
    }
    preparar_carpeta().map_err(|e| e.to_string())?;
    let ejecutable = std::env::current_exe().map_err(|e| e.to_string())?;
    // El desarrollo conserva su binario y configuración aislados del servicio instalado.
    let gestionado = ejecutable == std::path::Path::new("/usr/bin/bookos-clock")
        && std::env::var_os("XDG_CONFIG_HOME").is_none()
        && Command::new("systemctl")
            .args(["--user", "start", "bookos-clock.service"])
            .status()
            .is_ok_and(|s| s.success());
    if !gestionado {
        let registro = OpenOptions::new()
            .create(true)
            .append(true)
            .open(carpeta().join("servicio.log"))
            .map_err(|e| e.to_string())?;
        Command::new(ejecutable)
            .arg("--servicio")
            .stdin(Stdio::null())
            .stdout(Stdio::from(
                registro.try_clone().map_err(|e| e.to_string())?,
            ))
            .stderr(Stdio::from(registro))
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    let limite = Instant::now() + Duration::from_secs(5);
    loop {
        match consultar(&Peticion::Consultar) {
            Ok(v) => return v.error.map_or(Ok(()), Err),
            Err(e) if Instant::now() >= limite => return Err(e),
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
}

impl Datos {
    fn cargar() -> Result<Self, String> {
        match fs::read(servicios::directorio().join("state.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("Datos del reloj ilegibles: {e}")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    fn guardar(&self) -> Result<(), String> {
        let ruta = servicios::directorio().join("state.json");
        let temporal = ruta.with_extension("json.tmp");
        let mut archivo = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temporal)
            .map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut archivo, self).map_err(|e| e.to_string())?;
        archivo.sync_all().map_err(|e| e.to_string())?;
        fs::rename(temporal, ruta).map_err(|e| e.to_string())?;
        File::open(servicios::directorio())
            .and_then(|d| d.sync_all())
            .map_err(|e| e.to_string())
    }
    fn instantanea(&self, error: Option<String>) -> Instantanea {
        Instantanea {
            estado: self.estado.clone(),
            timer: self.timer.clone(),
            timbre: self.timbre.clone(),
            pospuestas: self.pospuestas.len(),
            error,
        }
    }
    fn aplicar(&mut self, peticion: Peticion, ahora: SystemTime) -> Result<(), String> {
        match peticion {
            Peticion::Consultar => (),
            Peticion::Preferencias {
                settings,
                cities,
                theme,
            } => {
                self.estado.settings = settings;
                self.estado.cities = cities;
                self.estado.theme = theme;
            }
            Peticion::GuardarAlarma { indice, mut alarma } => {
                if alarma.hour > 23 || alarma.minute > 59 || alarma.days.iter().any(|d| *d > 6) {
                    return Err("Hora o días de alarma no válidos".into());
                }
                alarma.last_fired = 0.into();
                if let Some(i) = indice {
                    *self
                        .estado
                        .alarms
                        .get_mut(i)
                        .ok_or("La alarma ya no existe")? = alarma;
                } else {
                    self.estado.alarms.push(alarma);
                }
            }
            Peticion::BorrarAlarma(i) => {
                if i >= self.estado.alarms.len() {
                    return Err("La alarma ya no existe".into());
                }
                self.estado.alarms.remove(i);
            }
            Peticion::HabilitarAlarma(i) => {
                self.estado
                    .alarms
                    .get_mut(i)
                    .ok_or("La alarma ya no existe")?
                    .enabled = true;
            }
            Peticion::DeshabilitarAlarma(i) => {
                self.estado
                    .alarms
                    .get_mut(i)
                    .ok_or("La alarma ya no existe")?
                    .enabled = false;
            }
            Peticion::RetirarSonido(s) => {
                for a in &mut self.estado.alarms {
                    if a.sound == s {
                        a.sound = servicios::SONIDO.into();
                    }
                }
            }
            Peticion::IniciarTimer(segundos) => {
                if segundos == 0 || segundos > 24 * 3600 {
                    return Err("Duración del temporizador fuera de rango".into());
                }
                self.timer.iniciar(Duration::from_secs(segundos));
            }
            Peticion::AlternarTimer => self.timer.alternar(),
            Peticion::CancelarTimer => self.timer = Temporizador::Inactivo,
            Peticion::PosponerTimer => {
                self.timer = Temporizador::EnMarcha {
                    fin: ahora + Duration::from_secs(300),
                    total: Duration::from_secs(300),
                }
            }
            Peticion::DetenerAlarma => self.timbre = None,
            Peticion::PosponerAlarma => {
                if let Some(t) = self.timbre.take() {
                    self.pospuestas.push((
                        ahora
                            + Duration::from_secs(u64::from(self.estado.settings.snooze_min) * 60),
                        t.alarma,
                    ));
                }
            }
            #[cfg(feature = "comprobacion")]
            Peticion::ProbarAlarma(a) => {
                self.timbre = Some(Timbre {
                    alarma: a,
                    hora: DateTime::<Local>::from(ahora).format("%H:%M").to_string(),
                    inicio: ahora,
                })
            }
        }
        Ok(())
    }
    fn avanzar(&mut self, anterior: SystemTime, ahora: SystemTime) -> Vec<Alarma> {
        let mut disparos = Vec::new();
        for a in &mut self.estado.alarms {
            if a.comprobar_entre(anterior.into(), ahora.into()) {
                disparos.push(a.clone());
            }
        }
        self.pospuestas.retain(|(fin, a)| {
            if *fin <= ahora {
                disparos.push(a.clone());
                false
            } else {
                true
            }
        });
        if self.timbre.as_ref().is_some_and(|t| {
            ahora.duration_since(t.inicio).unwrap_or_default()
                >= Duration::from_secs(u64::from(self.estado.settings.loop_max_min) * 60)
        }) {
            self.timbre = None;
        }
        disparos
    }
}

fn enviar(ordenes: &Sender<Orden>, orden: Orden) {
    if let Err(e) = ordenes.send(orden) {
        eprintln!("No se pudo enviar la orden del reloj: {e}");
    }
}
fn clave(instante: SystemTime) -> String {
    instante
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}
fn avisar_alarma(datos: &Datos, ordenes: &Sender<Orden>) {
    if let Some(t) = &datos.timbre {
        let idioma = Idioma::detectar();
        let id = clave(t.inicio);
        enviar(
            ordenes,
            Orden::Avisar {
                tipo: TipoAviso::Alarma,
                titulo: if t.alarma.label.is_empty() {
                    idioma.texto("Alarma", "Alarm").into()
                } else {
                    t.alarma.label.clone()
                },
                cuerpo: t.hora.clone(),
                acciones: vec![
                    (
                        format!("alarma-detener:{id}"),
                        idioma.texto("Detener", "Stop").into(),
                    ),
                    (
                        format!("alarma-posponer:{id}"),
                        idioma.texto("Posponer", "Snooze").into(),
                    ),
                ],
            },
        );
        enviar(
            ordenes,
            Orden::Reproducir(t.alarma.sound.clone(), datos.estado.settings.respect_mute),
        );
    }
}
fn publicar(datos: &Datos, ordenes: &Sender<Orden>) {
    if matches!(datos.timer, Temporizador::Inactivo) {
        enviar(ordenes, Orden::CerrarActividad);
    } else {
        enviar(
            ordenes,
            Orden::Publicar(servicios::actividad(&datos.timer, Idioma::detectar())),
        );
    }
}
fn accion(datos: &Datos, texto: &str) -> Option<Peticion> {
    if let Some((accion, id)) = texto.split_once(':') {
        match accion {
            "alarma-detener" | "alarma-posponer"
                if datos.timbre.as_ref().is_some_and(|t| clave(t.inicio) == id) =>
            {
                Some(if accion == "alarma-detener" {
                    Peticion::DetenerAlarma
                } else {
                    Peticion::PosponerAlarma
                })
            }
            "timer-detener" | "timer-posponer" if matches!(datos.timer, Temporizador::Cumplido { fin, .. } if clave(fin) == id) => {
                Some(if accion == "timer-detener" {
                    Peticion::CancelarTimer
                } else {
                    Peticion::PosponerTimer
                })
            }
            _ => None,
        }
    } else {
        match texto {
            "pause" if matches!(datos.timer, Temporizador::EnMarcha { .. }) => {
                Some(Peticion::AlternarTimer)
            }
            "resume" if matches!(datos.timer, Temporizador::Pausado { .. }) => {
                Some(Peticion::AlternarTimer)
            }
            "stop" => Some(Peticion::CancelarTimer),
            "snooze" if matches!(datos.timer, Temporizador::Cumplido { .. }) => {
                Some(Peticion::PosponerTimer)
            }
            _ => None,
        }
    }
}

pub fn ejecutar() -> Result<(), String> {
    preparar_carpeta().map_err(|e| e.to_string())?;
    let cerrojo = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(carpeta().join("motor.lock"))
        .map_err(|e| e.to_string())?;
    match cerrojo.try_lock() {
        Ok(()) => (),
        Err(std::fs::TryLockError::WouldBlock) => return Ok(()),
        Err(e) => return Err(e.to_string()),
    }
    match fs::remove_file(socket()) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.to_string()),
    }
    let listener = UnixListener::bind(socket()).map_err(|e| e.to_string())?;
    fs::set_permissions(socket(), fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    // Un JSON dañado no se reemplaza por un estado vacío ni se expone a escrituras.
    let mut datos = Datos::cargar()?;
    let (ordenes, eventos) = servicios::iniciar_auxiliar();
    let mut anterior = datos.ultimo_chequeo.unwrap_or_else(SystemTime::now);
    let mut guardado = Instant::now();
    let mut ultimo_sonido = Instant::now();
    let mut ultima_isla = Instant::now();
    let mut error = None;
    let mut restaurar_timbre = datos.timbre.is_some();
    publicar(&datos, &ordenes);
    loop {
        let ahora = SystemTime::now();
        let tenia_timbre = datos.timbre.is_some();
        let disparos = datos.avanzar(anterior, ahora);
        let mut cambio = tenia_timbre != datos.timbre.is_some();
        if restaurar_timbre {
            avisar_alarma(&datos, &ordenes);
            restaurar_timbre = false;
        }
        if tenia_timbre && datos.timbre.is_none() {
            enviar(&ordenes, Orden::Detener);
            enviar(&ordenes, Orden::CerrarAviso(TipoAviso::Alarma));
        }
        for a in disparos {
            datos.timbre = Some(Timbre {
                alarma: a,
                hora: DateTime::<Local>::from(ahora).format("%H:%M").to_string(),
                inicio: ahora,
            });
            avisar_alarma(&datos, &ordenes);
            ultimo_sonido = Instant::now();
            cambio = true;
        }
        if datos.timer.comprobar() {
            let idioma = Idioma::detectar();
            let id = match datos.timer {
                Temporizador::Cumplido { fin, .. } => clave(fin),
                _ => unreachable!("el temporizador acaba de vencer"),
            };
            enviar(
                &ordenes,
                Orden::Avisar {
                    tipo: TipoAviso::Temporizador,
                    titulo: idioma.texto("Temporizador", "Timer").into(),
                    cuerpo: idioma.texto("¡Tiempo!", "Time is up!").into(),
                    acciones: vec![
                        (
                            format!("timer-detener:{id}"),
                            idioma.texto("Detener", "Stop").into(),
                        ),
                        (
                            format!("timer-posponer:{id}"),
                            idioma.texto("Posponer", "Snooze").into(),
                        ),
                    ],
                },
            );
            enviar(
                &ordenes,
                Orden::Reproducir(
                    datos.estado.settings.timer_sound.clone(),
                    datos.estado.settings.respect_mute,
                ),
            );
            cambio = true;
        }
        if let Some(t) = &datos.timbre
            && ultimo_sonido.elapsed() >= Duration::from_millis(4500)
        {
            enviar(
                &ordenes,
                Orden::Reproducir(t.alarma.sound.clone(), datos.estado.settings.respect_mute),
            );
            ultimo_sonido = Instant::now();
        }
        anterior = ahora;
        if cambio || guardado.elapsed() >= Duration::from_secs(60) {
            datos.ultimo_chequeo = Some(ahora);
            error = datos.guardar().err();
            guardado = Instant::now();
            if let Some(e) = &error {
                eprintln!("No se pudieron guardar los vencimientos: {e}");
            }
        }
        while let Ok(evento) = eventos.try_recv() {
            match evento {
                Evento::Accion(texto) => {
                    if let Some(p) = accion(&datos, &texto) {
                        tramitar(&mut datos, p, &ordenes, &mut error);
                    }
                }
                Evento::Error(e, _) => {
                    eprintln!("Servicio del reloj: {e}");
                    error = Some(e);
                }
                _ => (),
            }
        }
        match listener.accept() {
            Ok((mut conexion, _)) => {
                conexion
                    .set_read_timeout(Some(Duration::from_millis(200)))
                    .map_err(|e| e.to_string())?;
                conexion
                    .set_write_timeout(Some(Duration::from_millis(200)))
                    .map_err(|e| e.to_string())?;
                let mut texto = String::new();
                let peticion = BufReader::new((&conexion).take(1024 * 1024))
                    .read_line(&mut texto)
                    .map_err(|e| e.to_string())
                    .and_then(|_| {
                        serde_json::from_str::<Peticion>(&texto).map_err(|e| e.to_string())
                    });
                let fallo = match peticion {
                    Ok(Peticion::Consultar) => error.clone(),
                    Ok(p) => {
                        tramitar(&mut datos, p, &ordenes, &mut error);
                        error.clone()
                    }
                    Err(e) => Some(e),
                };
                if let Err(e) = serde_json::to_writer(&mut conexion, &datos.instantanea(fallo)) {
                    eprintln!("No se pudo responder a la ventana: {e}");
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50))
            }
            Err(e) => return Err(e.to_string()),
        }
        if cambio
            || ultima_isla.elapsed() >= Duration::from_secs(1)
                && !matches!(datos.timer, Temporizador::Inactivo)
        {
            publicar(&datos, &ordenes);
            ultima_isla = Instant::now();
        }
    }
}
fn tramitar(
    datos: &mut Datos,
    peticion: Peticion,
    ordenes: &Sender<Orden>,
    error: &mut Option<String>,
) {
    let cerrar_aviso = match peticion {
        Peticion::CancelarTimer | Peticion::PosponerTimer | Peticion::IniciarTimer(_) => {
            Some(TipoAviso::Temporizador)
        }
        Peticion::DetenerAlarma | Peticion::PosponerAlarma => Some(TipoAviso::Alarma),
        _ => None,
    };
    #[cfg(feature = "comprobacion")]
    let prueba = matches!(peticion, Peticion::ProbarAlarma(_));
    *error = datos.aplicar(peticion, SystemTime::now()).err();
    if error.is_none() {
        datos.ultimo_chequeo = Some(SystemTime::now());
        *error = datos.guardar().err();
        if let Some(tipo) = cerrar_aviso {
            enviar(ordenes, Orden::Detener);
            enviar(ordenes, Orden::CerrarAviso(tipo));
        }
        #[cfg(feature = "comprobacion")]
        if prueba {
            avisar_alarma(datos, ordenes);
        }
        publicar(datos, ordenes);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use chrono::{Datelike, TimeZone};

    fn instante(hora: u32, minuto: u32) -> SystemTime {
        Local
            .with_ymd_and_hms(2026, 12, 2, hora, minuto, 0)
            .single()
            .expect("hora local inequívoca en diciembre")
            .into()
    }
    fn alarma() -> Alarma {
        Alarma {
            hour: 7,
            minute: 30,
            ..Default::default()
        }
    }
    #[test]
    fn recupera_una_alarma_vencida_durante_la_suspension_sin_repetirla() {
        let mut datos = Datos::default();
        datos.estado.alarms.push(alarma());
        assert_eq!(datos.avanzar(instante(7, 29), instante(8, 0)).len(), 1);
        assert!(!datos.estado.alarms[0].enabled);
        assert!(datos.avanzar(instante(8, 0), instante(8, 1)).is_empty());
    }
    #[test]
    fn una_alarma_repetida_respeta_el_dia_y_el_ultimo_disparo_guardado() {
        let mut datos = Datos::default();
        let mut a = alarma();
        a.days = vec![
            DateTime::<Local>::from(instante(7, 0))
                .weekday()
                .num_days_from_monday(),
        ];
        datos.estado.alarms.push(a);
        assert_eq!(datos.avanzar(instante(7, 29), instante(8, 0)).len(), 1);
        let json = serde_json::to_string(&datos).expect("estado serializable");
        let mut restaurado: Datos = serde_json::from_str(&json).expect("estado guardado válido");
        assert!(
            restaurado
                .avanzar(instante(7, 29), instante(8, 0))
                .is_empty()
        );
        assert!(restaurado.estado.alarms[0].enabled);
    }
    #[test]
    fn adelantar_o_atrasar_el_reloj_no_dispara_una_alarma_futura() {
        let mut datos = Datos::default();
        datos.estado.alarms.push(alarma());
        assert!(datos.avanzar(instante(7, 0), instante(6, 0)).is_empty());
        assert!(datos.avanzar(instante(6, 0), instante(7, 29)).is_empty());
        assert_eq!(datos.avanzar(instante(7, 29), instante(7, 31)).len(), 1);
    }
    #[test]
    fn conserva_el_vencimiento_del_temporizador_tras_reiniciar_el_servicio() {
        let datos = Datos {
            timer: Temporizador::EnMarcha {
                fin: SystemTime::now() - Duration::from_secs(30),
                total: Duration::from_secs(60),
            },
            ..Default::default()
        };
        let texto = serde_json::to_string(&datos).expect("estado serializable");
        let mut restaurado: Datos = serde_json::from_str(&texto).expect("estado guardado válido");
        assert!(restaurado.timer.comprobar());
        assert!(!restaurado.timer.comprobar());
        assert!(restaurado.timer.restante_ms() <= -30_000);
    }
    #[test]
    fn un_temporizador_pausado_no_vence_al_reanudar_el_equipo() {
        let mut datos = Datos {
            timer: Temporizador::Pausado {
                restante: Duration::from_secs(90),
                total: Duration::from_secs(120),
            },
            ..Default::default()
        };
        assert!(datos.avanzar(instante(7, 0), instante(12, 0)).is_empty());
        assert!(!datos.timer.comprobar());
        assert_eq!(datos.timer.restante_ms(), 90_000);
    }
    #[test]
    fn una_alarma_pospuesta_sobrevive_al_cierre_y_al_tiempo_suspendido() {
        let mut datos = Datos {
            timbre: Some(Timbre {
                alarma: alarma(),
                hora: "07:30".into(),
                inicio: instante(7, 30),
            }),
            ..Default::default()
        };
        datos
            .aplicar(Peticion::PosponerAlarma, instante(7, 30))
            .expect("alarma activa");
        let texto = serde_json::to_string(&datos).expect("estado serializable");
        let mut restaurado: Datos = serde_json::from_str(&texto).expect("estado guardado válido");
        assert!(restaurado.timbre.is_none());
        assert_eq!(restaurado.avanzar(instante(7, 30), instante(8, 0)).len(), 1);
        assert!(
            restaurado
                .avanzar(instante(8, 0), instante(8, 1))
                .is_empty()
        );
    }
    #[test]
    fn una_notificacion_antigua_no_detiene_otra_alarma() {
        let datos = Datos {
            timbre: Some(Timbre {
                alarma: alarma(),
                hora: "07:30".into(),
                inicio: instante(7, 30),
            }),
            ..Default::default()
        };
        assert!(accion(&datos, &format!("alarma-detener:{}", clave(instante(7, 0)))).is_none());
        assert!(matches!(
            accion(
                &datos,
                &format!("alarma-detener:{}", clave(instante(7, 30)))
            ),
            Some(Peticion::DetenerAlarma)
        ));
    }
    #[test]
    fn las_preferencias_no_reactivan_una_alarma_que_ya_ha_sonado() {
        let mut datos = Datos::default();
        datos.estado.alarms.push(alarma());
        datos.avanzar(instante(7, 29), instante(8, 0));
        datos
            .aplicar(
                Peticion::Preferencias {
                    settings: Ajustes::default(),
                    cities: Vec::new(),
                    theme: String::new(),
                },
                instante(8, 0),
            )
            .expect("preferencias válidas");
        assert!(!datos.estado.alarms[0].enabled);
    }
    #[test]
    fn desactivar_desde_la_ventana_no_reactiva_una_alarma_que_acaba_de_sonar() {
        let mut datos = Datos::default();
        datos.estado.alarms.push(alarma());
        datos.avanzar(instante(7, 29), instante(8, 0));
        datos
            .aplicar(Peticion::DeshabilitarAlarma(0), instante(8, 0))
            .expect("alarma existente");
        assert!(!datos.estado.alarms[0].enabled);
    }
    #[test]
    fn importa_el_estado_tauri_sin_perder_alarmas_ni_preferencias() {
        let datos: Datos = serde_json::from_str(r#"{"alarms":[{"hour":7,"minute":30,"enabled":true}],"settings":{"format24":false},"cities":[{"tz":"Europe/Madrid","label":"Madrid"}]}"#).expect("estado Tauri válido");
        assert_eq!(datos.estado.alarms[0].hour, 7);
        assert_eq!(datos.estado.alarms[0].minute, 30);
        assert!(!datos.estado.settings.format24);
        assert_eq!(datos.estado.cities[0].tz, "Europe/Madrid");
        assert!(matches!(datos.timer, Temporizador::Inactivo));
    }
    #[test]
    fn rechaza_horas_y_duraciones_fuera_de_rango() {
        let mut datos = Datos::default();
        let ahora = SystemTime::now();
        assert!(
            datos
                .aplicar(
                    Peticion::GuardarAlarma {
                        indice: None,
                        alarma: Alarma {
                            hour: 24,
                            ..alarma()
                        }
                    },
                    ahora
                )
                .is_err()
        );
        assert!(datos.aplicar(Peticion::IniciarTimer(0), ahora).is_err());
        assert!(
            datos
                .aplicar(Peticion::IniciarTimer(86_401), ahora)
                .is_err()
        );
        assert!(datos.estado.alarms.is_empty());
        assert!(matches!(datos.timer, Temporizador::Inactivo));
    }
}
