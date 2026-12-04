#[cfg(feature = "comprobacion")]
mod comprobacion;
mod dialogos;
mod idioma;
mod modelo;
mod motor;
mod servicios;
mod vistas;

use bookos_ui::{
    Recursos, Tema,
    controles::{self, EstiloBoton},
    entrada::{self, Cambio, Entrada},
    icono, ventana,
};
use chrono::{Datelike, Local};
use gpui::{
    AnyElement, App, Context, Div, ElementId, Entity, Focusable, FontWeight, KeyBinding,
    MouseButton, SharedString, Stateful, Window, actions, div, prelude::*, px, size,
};
use idioma::{Idioma, Traducciones};
use modelo::{Alarma, Cronometro, Estado, Temporizador};
use motor::{Peticion, Timbre};
use servicios::{Evento, Orden};
use std::{
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

const APP_ID: &str = "bookos-clock";
actions!(
    reloj,
    [
        Cerrar,
        Completa,
        Escapar,
        Anterior,
        Siguiente,
        Tabular,
        TabularAtras
    ]
);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seccion {
    Reloj,
    Alarmas,
    Mundial,
    Cronometro,
    Temporizador,
    Ajustes,
}
const SECCIONES: [Seccion; 6] = [
    Seccion::Reloj,
    Seccion::Alarmas,
    Seccion::Mundial,
    Seccion::Cronometro,
    Seccion::Temporizador,
    Seccion::Ajustes,
];
impl Seccion {
    fn clave(self) -> &'static str {
        match self {
            Self::Reloj => "clock",
            Self::Alarmas => "alarms",
            Self::Mundial => "world",
            Self::Cronometro => "stopwatch",
            Self::Temporizador => "timer",
            Self::Ajustes => "settings",
        }
    }
}
#[derive(Clone, Copy)]
enum Destino {
    Alarma,
    Predeterminado,
    Temporizador,
}
#[derive(Clone, Copy)]
enum Dialogo {
    Alarma(Option<usize>),
    Ciudad,
    Sonidos(Destino),
}
#[derive(Clone)]
enum Accion {
    Navegar(Seccion),
    NuevaAlarma,
    EditarAlarma(usize),
    BorrarAlarma(usize),
    AlternarAlarma(usize),
    GuardarAlarma,
    Dia(u32),
    NuevaCiudad,
    ElegirCiudad(usize),
    GuardarCiudad,
    BorrarCiudad(usize),
    Cancelar,
    CronometroAlternar,
    Vuelta,
    Reiniciar,
    TemporizadorAlternar,
    TemporizadorIniciar,
    TemporizadorCancelar,
    PosponerTimer,
    Ajuste(&'static str),
    Paso(&'static str, i32),
    Sonidos(Destino),
    Sonido(String),
    Probar(String),
    BorrarSonido(String),
    Importar,
    Rueda(usize, i32),
    EditarRueda(usize),
    ConfirmarRueda,
    DetenerAlarma,
    PosponerAlarma,
    Reintentar,
}
enum Reintento {
    Leer,
    Servicio(Orden),
    Sonidos,
}
struct Vista {
    tema: Tema,
    oscuro_sistema: Option<bool>,
    estado: Estado,
    textos: Traducciones,
    seccion: Seccion,
    dialogo: Option<Dialogo>,
    edicion_guardada: Option<usize>,
    borrador: Alarma,
    seleccion_ciudad: Option<usize>,
    ciudades: Vec<[String; 4]>,
    sonidos: Vec<(String, String)>,
    etiqueta: Entity<Entrada>,
    buscador: Entity<Entrada>,
    numeros: Vec<Entity<Entrada>>,
    editando: Option<usize>,
    ruedas: [u32; 5],
    resto_ruedas: [f32; 5],
    cronometro: Cronometro,
    timer: Temporizador,
    timbre: Option<Timbre>,
    pospuestas: usize,
    ordenes: Sender<Orden>,
    motor_pendientes: usize,
    error: Option<String>,
    error_detalle: Option<String>,
    toast: Option<bookos_ui::Toast>,
    reintento: Option<Reintento>,
    foco: gpui::FocusHandle,
    completa: bool,
    cromo: bool,
    ultimo_segundo: i64,
    arrastre: Option<gpui::Point<gpui::Pixels>>,
    gesto_x: f32,
    gesto_y: f32,
    gesto_ultimo: Instant,
    gesto_bloqueado: Instant,
    _subs: Vec<gpui::Subscription>,
    _tic: gpui::Task<()>,
    _eventos: gpui::Task<()>,
}
fn recursos(ruta: &str) -> Option<&'static [u8]> {
    macro_rules! incluir {($($n:literal),*)=>{match ruta {$(concat!("iconos/",$n,".svg")=>Some(include_bytes!(concat!("../assets/iconos/",$n,".svg")).as_slice()),)* _=>None}};}
    incluir!(
        "clock",
        "alarms",
        "world",
        "stopwatch",
        "timer",
        "settings",
        "plus",
        "minus",
        "trash",
        "alarm",
        "globe",
        "note",
        "chev",
        "play",
        "upload",
        "fullscreen",
        "ventana-minimizar",
        "ventana-maximizar",
        "ventana-restaurar",
        "ventana-cerrar"
    )
}
impl Vista {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let textos = Traducciones::new();
        let idioma = textos.idioma;
        window.set_window_title(&textos.t("app.title"));
        let (estado, error_detalle) = match servicios::cargar() {
            Ok(e) => (e, None),
            Err(e) => (Estado::default(), Some(e)),
        };
        let error = error_detalle.as_ref().map(|_| {
            idioma
                .texto(
                    "No se pudieron leer los datos del reloj",
                    "Could not read clock data",
                )
                .to_owned()
        });
        let etiqueta = cx.new(|cx| Entrada::new("", "", cx));
        let buscador = cx.new(|cx| Entrada::new("", "", cx));
        let numeros: Vec<Entity<Entrada>> = (0..5)
            .map(|_| cx.new(|cx| Entrada::new("00", "00", cx)))
            .collect();
        let (ordenes, eventos) = servicios::iniciar();
        let mut subs = vec![
            cx.subscribe(&buscador, |_, _, _: &Cambio, cx| cx.notify()),
            cx.subscribe(&etiqueta, |_, _, _: &Cambio, cx| cx.notify()),
            cx.observe_window_appearance(window, |v, w, cx| v.recargar(w, cx)),
            cx.observe_window_activation(window, |v, w, cx| {
                if w.is_window_active() {
                    v.recargar(w, cx)
                }
            }),
        ];
        subs.push(
            cx.subscribe_in(&buscador, window, |v, _, _: &entrada::Confirmado, w, cx| {
                if matches!(v.dialogo, Some(Dialogo::Ciudad)) {
                    v.accion(Accion::GuardarCiudad, w, cx)
                }
            }),
        );
        for (i, numero) in numeros.iter().enumerate() {
            subs.push(
                cx.subscribe_in(numero, window, |v, _, _: &entrada::Confirmado, w, cx| {
                    v.confirmar_rueda(cx);
                    w.focus(&v.foco, cx);
                }),
            );
            subs.push(
                cx.on_blur(&numero.focus_handle(cx), window, move |v, _, cx| {
                    if v.editando == Some(i) {
                        v.confirmar_rueda(cx)
                    }
                }),
            );
        }
        let tic = cx.spawn(async move |vista, cx| {
            loop {
                let intervalo = vista
                    .update(cx, |v, _| {
                        if v.seccion == Seccion::Cronometro && v.cronometro.corriendo() {
                            30
                        } else if matches!(
                            v.timer,
                            Temporizador::EnMarcha { .. } | Temporizador::Cumplido { .. }
                        ) {
                            200
                        } else {
                            1000
                        }
                    })
                    .unwrap_or(1000);
                cx.background_executor()
                    .timer(Duration::from_millis(intervalo))
                    .await;
                if vista.update(cx, |v, cx| v.tic(cx)).is_err() {
                    break;
                }
            }
        });
        let recepcion = cx.spawn(async move |vista, cx| {
            let mut receptor = eventos;
            loop {
                let (siguiente, evento) = cx
                    .background_executor()
                    .spawn(async move {
                        let evento = receptor.recv();
                        (receptor, evento)
                    })
                    .await;
                receptor = siguiente;
                let Ok(evento) = evento else {
                    break;
                };
                if vista.update(cx, |v, cx| v.recibir(evento, cx)).is_err() {
                    break;
                }
            }
        });
        let foco = cx.focus_handle();
        window.focus(&foco, cx);
        let mut v = Self {
            tema: Tema::para_ventana("auto", window),
            oscuro_sistema: None,
            estado,
            textos,
            seccion: Seccion::Reloj,
            dialogo: None,
            edicion_guardada: None,
            borrador: Alarma::default(),
            seleccion_ciudad: None,
            ciudades: serde_json::from_str(include_str!("../assets/cities.json"))
                .expect("catálogo de ciudades válido"),
            sonidos: Vec::new(),
            etiqueta,
            buscador,
            numeros,
            editando: None,
            ruedas: [0, 5, 0, 0, 0],
            resto_ruedas: [0.; 5],
            cronometro: Cronometro::default(),
            timer: Temporizador::default(),
            timbre: None,
            pospuestas: 0,
            ordenes,
            motor_pendientes: 0,
            reintento: error.as_ref().map(|_| Reintento::Leer),
            error,
            error_detalle,
            toast: None,
            foco,
            completa: false,
            cromo: false,
            ultimo_segundo: 0,
            arrastre: None,
            gesto_x: 0.,
            gesto_y: 0.,
            gesto_ultimo: Instant::now(),
            gesto_bloqueado: Instant::now(),
            _subs: subs,
            _tic: tic,
            _eventos: recepcion,
        };
        v.recargar(window, cx);
        v
    }
    fn t(&self, k: &str) -> String {
        self.textos.t(k)
    }
    fn tr(&self, es: &'static str, en: &'static str) -> String {
        self.textos.idioma.texto(es, en).to_owned()
    }
    fn enviar(&mut self, o: Orden) {
        if let Err(e) = self.ordenes.send(o) {
            self.fallo(e.to_string());
        }
    }
    fn fallo(&mut self, detalle: String) {
        self.error = Some(self.tr(
            "No se pudo completar la operación",
            "Could not complete the operation",
        ));
        self.error_detalle = Some(detalle);
        self.reintento = None;
    }
    fn guardar(&mut self) {
        if matches!(self.reintento, Some(Reintento::Leer)) {
            return;
        }
        self.motor(Peticion::Preferencias {
            settings: self.estado.settings.clone(),
            cities: self.estado.cities.clone(),
            theme: self.estado.theme.clone(),
        });
    }
    fn motor(&mut self, peticion: Peticion) {
        match self.ordenes.send(Orden::Motor(Box::new(peticion))) {
            Ok(()) => self.motor_pendientes += 1,
            Err(e) => self.fallo(e.to_string()),
        }
    }

    fn aplicar_tema(&mut self, window: &Window) {
        let oscuro = self.oscuro_sistema.unwrap_or(matches!(
            window.appearance(),
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
        ));
        self.tema = if self.estado.settings.paleta_dinamica {
            Tema::cargar(oscuro)
        } else if oscuro {
            Tema::oscuro()
        } else {
            Tema::claro()
        };
    }
    fn recargar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.textos.idioma = Idioma::detectar();
        window.set_window_title(&self.t("app.title"));
        self.aplicar_tema(window);
        self.enviar(Orden::RecargarTema);
        for e in [&self.etiqueta, &self.buscador]
            .into_iter()
            .chain(self.numeros.iter())
        {
            e.update(cx, |e, _| {
                e.color_cursor = self.tema.blue;
                e.color_pista = self.tema.tx2;
            });
        }
        cx.notify();
    }
    fn recargar_sonidos(&mut self) {
        self.sonidos = servicios::SONIDOS
            .into_iter()
            .map(|s| (s.to_owned(), s.replace('-', " ")))
            .collect();
        match servicios::sonidos_usuario() {
            Ok(s) => self.sonidos.extend(s),
            Err(e) => {
                self.fallo(e.to_string());
                self.reintento = Some(Reintento::Sonidos);
            }
        }
    }
    fn sonido_actual(&self, d: Destino) -> &str {
        match d {
            Destino::Alarma => &self.borrador.sound,
            Destino::Predeterminado => &self.estado.settings.default_sound,
            Destino::Temporizador => &self.estado.settings.timer_sound,
        }
    }
    fn elegir_sonido(&mut self, d: Destino, s: String) {
        match d {
            Destino::Alarma => self.borrador.sound = s,
            Destino::Predeterminado => self.estado.settings.default_sound = s,
            Destino::Temporizador => self.estado.settings.timer_sound = s,
        };
        if !matches!(d, Destino::Alarma) {
            self.guardar();
        }
    }
    fn abrir_alarma(&mut self, i: Option<usize>, cx: &mut Context<Self>) {
        self.borrador = i
            .and_then(|i| self.estado.alarms.get(i))
            .cloned()
            .unwrap_or_else(|| Alarma {
                sound: self.estado.settings.default_sound.clone(),
                ..Default::default()
            });
        self.ruedas[3] = self.borrador.hour;
        self.ruedas[4] = self.borrador.minute;
        self.etiqueta
            .update(cx, |e, cx| e.poner_texto(self.borrador.label.clone(), cx));
        self.dialogo = Some(Dialogo::Alarma(i));
        self.edicion_guardada = i;
    }
    fn cancelar_timer(&mut self) {
        self.timer = Temporizador::Inactivo;
        self.ruedas[..3].copy_from_slice(&[0, 5, 0]);
        self.motor(Peticion::CancelarTimer);
    }
    fn recibir(&mut self, evento: Evento, cx: &mut Context<Self>) {
        match evento {
            Evento::Motor(v, respuesta) => {
                if respuesta {
                    self.motor_pendientes = self.motor_pendientes.saturating_sub(1);
                }
                if self.motor_pendientes != 0 {
                    return;
                }
                self.estado = v.estado;
                self.timer = v.timer;
                self.timbre = v.timbre;
                self.pospuestas = v.pospuestas;
                if let Some(e) = v.error {
                    self.fallo(e);
                }
            }
            Evento::Error(e, orden) => {
                if matches!(orden, Some(Orden::Motor(_))) {
                    self.motor_pendientes = self.motor_pendientes.saturating_sub(1);
                }
                self.fallo(e);
                self.reintento = orden.map(Reintento::Servicio);
            }
            Evento::Tema(oscuro) => {
                self.oscuro_sistema = Some(oscuro);
                self.tema = if self.estado.settings.paleta_dinamica {
                    Tema::cargar(oscuro)
                } else if oscuro {
                    Tema::oscuro()
                } else {
                    Tema::claro()
                };
            }
            Evento::Importado(s) => {
                match self.dialogo {
                    Some(Dialogo::Sonidos(d)) => self.elegir_sonido(d, s),
                    Some(Dialogo::Alarma(_)) => self.borrador.sound = s,
                    _ => (),
                }
                self.recargar_sonidos();
            }
            Evento::Borrado(s) => {
                if self.borrador.sound == s {
                    self.borrador.sound = servicios::SONIDO.into();
                }
                if self.estado.settings.default_sound == s {
                    self.estado.settings.default_sound = servicios::SONIDO.into();
                }
                if self.estado.settings.timer_sound == s {
                    self.estado.settings.timer_sound = servicios::SONIDO.into();
                }
                self.motor(Peticion::RetirarSonido(s));
                self.guardar();
                self.recargar_sonidos();
            }
            Evento::Accion(_) => (),
        }
        cx.notify();
    }
    fn tic(&mut self, cx: &mut Context<Self>) {
        let ahora = Local::now();
        if ahora.timestamp() != self.ultimo_segundo {
            self.ultimo_segundo = ahora.timestamp();
            if matches!(self.seccion, Seccion::Reloj | Seccion::Mundial) {
                cx.notify();
            }
        }
        if (self.seccion == Seccion::Cronometro && self.cronometro.corriendo())
            || (self.seccion == Seccion::Temporizador
                && matches!(
                    self.timer,
                    Temporizador::EnMarcha { .. } | Temporizador::Cumplido { .. }
                ))
        {
            cx.notify();
        }
    }
    fn accion(&mut self, a: Accion, window: &mut Window, cx: &mut Context<Self>) {
        let entrada_con_foco = matches!(a, Accion::NuevaCiudad | Accion::EditarRueda(_));
        match a {
            Accion::Navegar(s) => {
                self.seccion = s;
                window.focus(&self.foco, cx);
            }
            Accion::NuevaAlarma => self.abrir_alarma(None, cx),
            Accion::EditarAlarma(i) => self.abrir_alarma(Some(i), cx),
            Accion::BorrarAlarma(i) => {
                self.estado.alarms.remove(i);
                self.motor(Peticion::BorrarAlarma(i));
            }
            Accion::AlternarAlarma(i) => {
                self.estado.alarms[i].enabled = !self.estado.alarms[i].enabled;
                self.motor(if self.estado.alarms[i].enabled {
                    Peticion::HabilitarAlarma(i)
                } else {
                    Peticion::DeshabilitarAlarma(i)
                });
                self.avisar_proxima(self.estado.alarms[i].siguiente(Local::now()), cx);
            }
            Accion::GuardarAlarma => {
                if let Some(Dialogo::Alarma(i)) = self.dialogo {
                    self.borrador.hour = self.ruedas[3];
                    self.borrador.minute = self.ruedas[4];
                    self.borrador.label = self.etiqueta.read(cx).texto().trim().to_owned();
                    self.borrador.last_fired = 0.into();
                    if let Some(i) = i {
                        self.estado.alarms[i] = self.borrador.clone();
                    } else {
                        self.estado.alarms.push(self.borrador.clone());
                    }
                    self.motor(Peticion::GuardarAlarma {
                        indice: i,
                        alarma: self.borrador.clone(),
                    });
                    self.avisar_proxima(self.borrador.siguiente(Local::now()), cx);
                    self.dialogo = None;
                    self.enviar(Orden::Detener);
                    window.focus(&self.foco, cx);
                }
            }
            Accion::Dia(d) => {
                if self.borrador.days.contains(&d) {
                    self.borrador.days.retain(|x| *x != d);
                } else {
                    self.borrador.days.push(d);
                    self.borrador.days.sort_unstable();
                }
            }
            Accion::NuevaCiudad => {
                self.seleccion_ciudad = None;
                self.buscador.update(cx, |e, cx| e.vaciar(cx));
                self.dialogo = Some(Dialogo::Ciudad);
                window.focus(&self.buscador.focus_handle(cx), cx);
            }
            Accion::ElegirCiudad(i) => self.seleccion_ciudad = Some(i),
            Accion::GuardarCiudad => {
                if let Some(i) = self
                    .seleccion_ciudad
                    .or_else(|| self.ciudades_filtradas(cx).first().copied())
                {
                    let c = &self.ciudades[i];
                    self.estado.cities.push(modelo::Ciudad {
                        tz: c[3].clone(),
                        label: c[0].clone(),
                    });
                    self.guardar();
                }
                self.dialogo = None;
                window.focus(&self.foco, cx);
            }
            Accion::BorrarCiudad(i) => {
                self.estado.cities.remove(i);
                self.guardar();
            }
            Accion::Cancelar => {
                self.enviar(Orden::Detener);
                self.dialogo = if matches!(self.dialogo, Some(Dialogo::Sonidos(Destino::Alarma))) {
                    Some(Dialogo::Alarma(self.indice_edicion()))
                } else {
                    None
                };
                self.editando = None;
                window.focus(&self.foco, cx);
            }
            Accion::CronometroAlternar => self.cronometro.alternar(),
            Accion::Vuelta => self.cronometro.vuelta(),
            Accion::Reiniciar => self.cronometro = Cronometro::default(),
            Accion::TemporizadorIniciar => {
                let [h, m, s, ..] = self.ruedas;
                let total = Duration::from_secs(u64::from(h * 3600 + m * 60 + s));
                if !total.is_zero() {
                    self.motor(Peticion::IniciarTimer(total.as_secs()));
                }
            }
            Accion::TemporizadorAlternar => {
                self.motor(Peticion::AlternarTimer);
            }
            Accion::TemporizadorCancelar => self.cancelar_timer(),
            Accion::PosponerTimer => {
                self.motor(Peticion::PosponerTimer);
            }
            Accion::Ajuste(k) => {
                let s = &mut self.estado.settings;
                match k {
                    "format24" => s.format24 = !s.format24,
                    "showSeconds" => s.show_seconds = !s.show_seconds,
                    "showNavIcons" => s.show_nav_icons = !s.show_nav_icons,
                    "respectMute" => s.respect_mute = !s.respect_mute,
                    "dynamicPalette" => s.paleta_dinamica = !s.paleta_dinamica,
                    _ => (),
                };
                self.aplicar_tema(window);
                self.guardar();
            }
            Accion::Paso(k, d) => {
                let v = if k == "snoozeMin" {
                    &mut self.estado.settings.snooze_min
                } else {
                    &mut self.estado.settings.loop_max_min
                };
                *v = (*v as i32 + d).clamp(1, 30) as u32;
                self.guardar();
            }
            Accion::Sonidos(d) => {
                if let Some(Dialogo::Alarma(i)) = self.dialogo {
                    self.edicion_guardada = i;
                }
                self.recargar_sonidos();
                self.dialogo = Some(Dialogo::Sonidos(d));
            }
            Accion::Sonido(s) => {
                if let Some(Dialogo::Sonidos(d)) = self.dialogo {
                    self.elegir_sonido(d, s);
                    self.enviar(Orden::Detener);
                    self.dialogo = if matches!(d, Destino::Alarma) {
                        Some(Dialogo::Alarma(self.indice_edicion()))
                    } else {
                        None
                    };
                }
            }
            Accion::Probar(s) => self.enviar(Orden::Reproducir(s, false)),
            Accion::BorrarSonido(s) => self.enviar(Orden::Borrar(s.into())),
            Accion::Importar => {
                self.enviar(Orden::Importar(self.tr("Elegir sonido", "Choose sound")))
            }
            Accion::Rueda(i, d) => {
                let max = if i == 0 || i == 3 { 23 } else { 59 };
                self.ruedas[i] = (self.ruedas[i] as i32 + d).clamp(0, max) as u32;
            }
            Accion::EditarRueda(i) => {
                self.confirmar_rueda(cx);
                self.editando = Some(i);
                self.numeros[i].update(cx, |e, cx| {
                    e.poner_texto(format!("{:02}", self.ruedas[i]), cx);
                    e.seleccionar_todo(cx);
                });
                window.focus(&self.numeros[i].focus_handle(cx), cx);
            }
            Accion::ConfirmarRueda => {
                self.confirmar_rueda(cx);
                window.focus(&self.foco, cx);
            }
            Accion::DetenerAlarma => self.motor(Peticion::DetenerAlarma),
            Accion::PosponerAlarma => self.motor(Peticion::PosponerAlarma),
            Accion::Reintentar => {
                self.error = None;
                self.error_detalle = None;
                match self.reintento.take() {
                    Some(Reintento::Leer) => match servicios::cargar() {
                        Ok(e) => self.estado = e,
                        Err(e) => {
                            self.fallo(e);
                            self.reintento = Some(Reintento::Leer);
                        }
                    },
                    Some(Reintento::Servicio(o)) => self.enviar(o),
                    Some(Reintento::Sonidos) => self.recargar_sonidos(),
                    None => (),
                }
            }
        }
        // Reiniciar y guardar retiran el botón enfocado; sin devolver el foco,
        // la siguiente tecla no tiene un árbol de elementos al que llegar.
        if !entrada_con_foco && self.editando.is_none() {
            window.focus(&self.foco, cx);
        }
        cx.notify();
    }
    fn avisar_proxima(&mut self, fecha: Option<chrono::DateTime<Local>>, cx: &mut Context<Self>) {
        if self.error.is_some() {
            return;
        }
        if let Some(fecha) = fecha {
            let minutos = ((fecha - Local::now()).num_seconds() as f64 / 60.).round() as i64;
            let dias = minutos / 1440;
            let horas = minutos % 1440 / 60;
            let min = minutos % 60;
            let mut partes = Vec::new();
            if dias > 0 {
                partes.push(format!(
                    "{dias} {}",
                    if dias == 1 {
                        self.tr("día", "day")
                    } else {
                        self.tr("días", "days")
                    }
                ));
            }
            if horas > 0 {
                partes.push(format!("{horas} h"));
            }
            if min > 0 && dias == 0 {
                partes.push(format!("{min} min"));
            }
            let duracion = if partes.is_empty() {
                self.tr("menos de un minuto", "less than a minute")
            } else {
                partes.join(" ")
            };
            let texto = self.t("alarmIn").replace("{t}", &duracion);
            bookos_ui::toast::mostrar(|v: &mut Self| &mut v.toast, self, texto, false, cx);
        }
    }
    fn aviso_error(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.error.as_ref().map(|error| {
            div()
                .p(px(14.))
                .rounded(px(14.))
                .bg(self.tema.card)
                .text_size(px(13.))
                .child(error.clone())
                .children(
                    self.error_detalle
                        .as_ref()
                        .map(|e| div().text_color(self.tema.tx2).child(e.clone())),
                )
                .child(self.boton(
                    "reintentar",
                    if self.reintento.is_some() {
                        self.tr("Reintentar", "Retry")
                    } else {
                        self.tr("Cerrar", "Close")
                    },
                    false,
                    Accion::Reintentar,
                    cx,
                ))
                .into_any_element()
        })
    }
    fn confirmar_rueda(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.editando.take() {
            match self.numeros[i].read(cx).texto().parse::<u32>() {
                Ok(n) => self.ruedas[i] = n.min(if i == 0 || i == 3 { 23 } else { 59 }),
                Err(_) => self.fallo(self.tr("Introduce un número válido", "Enter a valid number")),
            }
            cx.notify();
        }
    }
    fn indice_edicion(&self) -> Option<usize> {
        self.edicion_guardada
    }
    fn boton(
        &self,
        id: impl Into<ElementId>,
        texto: impl Into<SharedString>,
        primario: bool,
        a: Accion,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        controles::boton(
            &self.tema,
            id,
            texto,
            if primario {
                EstiloBoton::Primario
            } else {
                EstiloBoton::Secundario
            },
        )
        .tab_index(0)
        .focus_visible(|s| s.border_2().border_color(self.tema.blue))
        .when(primario, |d| d.text_color(self.tema.on_accent))
        .on_click(cx.listener(move |v, _, w, cx| v.accion(a.clone(), w, cx)))
    }
    fn boton_icono(
        &self,
        id: impl Into<ElementId>,
        nombre: &'static str,
        a: Accion,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tm = self.tema;
        div()
            .id(id)
            .tab_index(0)
            .focus_visible(|s| s.border_2().border_color(self.tema.blue))
            .size(px(34.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(tm.hov))
            .child(icono(nombre, 18., tm.tx2))
            .on_click(cx.listener(move |v, _, w, cx| {
                cx.stop_propagation();
                v.accion(a.clone(), w, cx)
            }))
    }
    fn completa(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.toggle_fullscreen();
        self.completa = !self.completa;
        if self.completa {
            self.seccion = Seccion::Reloj;
        }
        cx.notify();
    }
    fn adyacente(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.dialogo.is_none() && self.timbre.is_none() {
            let i = SECCIONES
                .iter()
                .position(|s| *s == self.seccion)
                .expect("sección registrada") as isize
                + delta;
            if let Some(s) = SECCIONES.get(i as usize) {
                self.seccion = *s;
                cx.notify();
            }
        }
    }
}
impl Drop for Vista {
    fn drop(&mut self) {
        let _ = self.ordenes.send(Orden::Salir);
    }
}
impl Render for Vista {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tm = self.tema;
        let completa = self.completa;
        let contenido = self.pagina(window, cx);
        let mut raiz = div()
            .id("reloj")
            .track_focus(&self.foco)
            .tab_group()
            .key_context("Reloj")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(tm.bg)
            .text_color(tm.tx)
            .font_family(bookos_ui::FUENTE_UI)
            .when(!completa && !window.is_maximized(), |d| {
                d.rounded(px(20.))
                    .border_1()
                    .border_color(tm.brd)
                    .overflow_hidden()
            })
            .when(!completa, |d| d.child(self.cabecera(window, cx)))
            .child(contenido)
            .on_action(cx.listener(|v, _: &Completa, w, cx| v.completa(w, cx)))
            .on_action(cx.listener(|_, _: &Cerrar, w, _| w.remove_window()))
            .on_action(cx.listener(|_, _: &Tabular, w, cx| w.focus_next(cx)))
            .on_action(cx.listener(|_, _: &TabularAtras, w, cx| w.focus_prev(cx)))
            .on_action(cx.listener(|v, _: &Anterior, _, cx| v.adyacente(-1, cx)))
            .on_action(cx.listener(|v, _: &Siguiente, _, cx| v.adyacente(1, cx)))
            .on_action(cx.listener(|v, _: &Escapar, w, cx| {
                if v.editando.is_some() {
                    v.accion(Accion::ConfirmarRueda, w, cx);
                } else if v.dialogo.is_some() {
                    v.accion(Accion::Cancelar, w, cx);
                } else if v.completa {
                    v.completa(w, cx);
                } else {
                    v.seccion = Seccion::Reloj;
                    cx.notify();
                }
            }));
        if let Some(capa) = self.capa(cx) {
            raiz = raiz.child(capa);
        }
        if let Some(toast) = &self.toast {
            raiz = raiz.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom(px(74.))
                    .child(bookos_ui::toast::pintar(toast, &tm)),
            );
        }
        if completa {
            raiz = raiz.child(
                div()
                    .id("zona-cromo")
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(14.))
                    .on_hover(cx.listener(|v, b, _, cx| {
                        if *b {
                            v.cromo = true;
                            cx.notify();
                        }
                    })),
            );
            if self.cromo {
                raiz = raiz.child(
                    div()
                        .id("cromo-completo")
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bg(tm.bg)
                        .child(self.cabecera(window, cx))
                        .on_hover(cx.listener(|v, b, _, cx| {
                            v.cromo = *b;
                            cx.notify();
                        })),
                );
            }
        }
        if !completa && !window.is_maximized() {
            use gpui::ResizeEdge;
            for borde in [
                ResizeEdge::Top,
                ResizeEdge::Bottom,
                ResizeEdge::Left,
                ResizeEdge::Right,
                ResizeEdge::TopLeft,
                ResizeEdge::TopRight,
                ResizeEdge::BottomLeft,
                ResizeEdge::BottomRight,
            ] {
                let asa = div()
                    .absolute()
                    .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                        cx.stop_propagation();
                        w.start_window_resize(borde);
                    });
                let asa = match borde {
                    ResizeEdge::Top => asa.top_0().left(px(8.)).right(px(8.)).h(px(8.)),
                    ResizeEdge::Bottom => asa.bottom_0().left(px(8.)).right(px(8.)).h(px(8.)),
                    ResizeEdge::Left => asa.left_0().top(px(8.)).bottom(px(8.)).w(px(8.)),
                    ResizeEdge::Right => asa.right_0().top(px(8.)).bottom(px(8.)).w(px(8.)),
                    ResizeEdge::TopLeft => asa.top_0().left_0().size(px(8.)),
                    ResizeEdge::TopRight => asa.top_0().right_0().size(px(8.)),
                    ResizeEdge::BottomLeft => asa.bottom_0().left_0().size(px(8.)),
                    ResizeEdge::BottomRight => asa.bottom_0().right_0().size(px(8.)),
                };
                raiz = raiz.child(asa);
            }
        }
        raiz
    }
}
fn main() {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    if argumentos.iter().any(|a| a == "--servicio") {
        if let Err(e) = motor::ejecutar() {
            eprintln!("Servicio del reloj: {e}");
            std::process::exit(1);
        }
        return;
    }
    if let Err(e) = motor::asegurar() {
        eprintln!("No se pudo iniciar el servicio del reloj: {e}");
        if argumentos.iter().any(|a| a == "--segundo-plano") {
            std::process::exit(1);
        }
    }
    if argumentos.iter().any(|a| a == "--segundo-plano") {
        return;
    }
    gpui_platform::application()
        .with_assets(Recursos(recursos))
        .run(|cx: &mut App| {
            cx.bind_keys(entrada::atajos());
            cx.bind_keys([
                KeyBinding::new("secondary-q", Cerrar, None),
                KeyBinding::new("f11", Completa, None),
                KeyBinding::new("tab", Tabular, None),
                KeyBinding::new("shift-tab", TabularAtras, None),
                KeyBinding::new("escape", Escapar, None),
                KeyBinding::new("left", Anterior, Some("Reloj")),
                KeyBinding::new("right", Siguiente, Some("Reloj")),
            ]);
            let opciones = ventana::opciones(
                APP_ID,
                size(px(920.), px(640.)),
                size(px(520.), px(420.)),
                cx,
            );
            cx.open_window(opciones, |w, cx| {
                let vista = cx.new(|cx| Vista::new(w, cx));
                #[cfg(feature = "comprobacion")]
                comprobacion::iniciar(&vista, w, cx);
                vista
            })
            .expect("el compositor acepta la ventana del reloj");
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}
