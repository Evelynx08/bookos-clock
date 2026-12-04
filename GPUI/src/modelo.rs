use chrono::{DateTime, Datelike, Duration as DuracionCalendario, Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarma {
    pub hour: u32,
    pub minute: u32,
    pub label: String,
    pub days: Vec<u32>,
    pub enabled: bool,
    #[serde(rename = "lastFired")]
    pub last_fired: serde_json::Value,
    pub sound: String,
}
impl Default for Alarma {
    fn default() -> Self {
        Self {
            hour: Local::now().hour(),
            minute: 0,
            label: String::new(),
            days: Vec::new(),
            enabled: true,
            last_fired: 0.into(),
            sound: "alarm-clock-elapsed".into(),
        }
    }
}
impl Alarma {
    pub fn siguiente<T: TimeZone>(&self, ahora: DateTime<T>) -> Option<DateTime<T>> {
        if !self.enabled || self.hour > 23 || self.minute > 59 {
            return None;
        }
        (0..8)
            .filter_map(|d| {
                let fecha = ahora.date_naive() + DuracionCalendario::days(d);
                if !self.days.is_empty()
                    && !self.days.contains(&fecha.weekday().num_days_from_monday())
                {
                    return None;
                }
                let local = fecha.and_hms_opt(self.hour, self.minute, 0)?;
                // Una hora repetida en el cambio de invierno tiene dos instantes reales.
                let candidatos = ahora.timezone().from_local_datetime(&local);
                match candidatos {
                    chrono::LocalResult::Single(v) => (v > ahora).then_some(v),
                    chrono::LocalResult::Ambiguous(a, b) => [a, b]
                        .into_iter()
                        .filter(|v| v > &ahora)
                        .min_by_key(|v| v.timestamp()),
                    chrono::LocalResult::None => None,
                }
            })
            .min_by_key(|v| v.timestamp())
    }
    pub fn comprobar(&mut self, ahora: DateTime<Local>) -> bool {
        let clave = ahora.format("%Y-%m-%dT%H:%M%:z").to_string();
        let coincide = self.enabled
            && self.hour == ahora.hour()
            && self.minute == ahora.minute()
            && (self.days.is_empty()
                || self.days.contains(&ahora.weekday().num_days_from_monday()))
            && self.last_fired.as_str() != Some(&clave);
        if coincide {
            self.last_fired = clave.into();
            if self.days.is_empty() {
                self.enabled = false;
            }
        }
        coincide
    }

    pub fn comprobar_entre(&mut self, anterior: DateTime<Local>, ahora: DateTime<Local>) -> bool {
        // Tras suspender no basta con comparar el minuto actual: puede haber pasado la hora.
        let vencida = self.siguiente(anterior).filter(|fecha| *fecha <= ahora);
        vencida.is_some_and(|fecha| self.comprobar(fecha)) || self.comprobar(ahora)
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Ciudad {
    pub tz: String,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ajustes {
    pub default_sound: String,
    pub timer_sound: String,
    pub snooze_min: u32,
    pub loop_max_min: u32,
    pub show_nav_icons: bool,
    pub format24: bool,
    pub show_seconds: bool,
    pub respect_mute: bool,
    #[serde(rename = "bookos.dynamicPalette")]
    pub paleta_dinamica: bool,
}
impl Default for Ajustes {
    fn default() -> Self {
        Self {
            default_sound: "alarm-clock-elapsed".into(),
            timer_sound: "alarm-clock-elapsed".into(),
            snooze_min: 5,
            loop_max_min: 5,
            show_nav_icons: true,
            format24: true,
            show_seconds: true,
            respect_mute: true,
            paleta_dinamica: true,
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    pub alarms: Vec<Alarma>,
    pub cities: Vec<Ciudad>,
    pub settings: Ajustes,
    pub theme: String,
}

#[derive(Default)]
pub struct Cronometro {
    inicio: Option<Instant>,
    acumulado: Duration,
    pub vueltas: Vec<Duration>,
}
impl Cronometro {
    pub fn corriendo(&self) -> bool {
        self.inicio.is_some()
    }
    pub fn transcurrido(&self) -> Duration {
        self.acumulado + self.inicio.map(|i| i.elapsed()).unwrap_or_default()
    }
    pub fn alternar(&mut self) {
        if let Some(i) = self.inicio.take() {
            self.acumulado += i.elapsed();
        } else {
            self.inicio = Some(Instant::now());
        }
    }
    pub fn vuelta(&mut self) {
        let total = self.transcurrido();
        if !total.is_zero() {
            self.vueltas
                .push(total - self.vueltas.iter().sum::<Duration>());
        }
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub enum Temporizador {
    #[default]
    Inactivo,
    EnMarcha {
        fin: SystemTime,
        total: Duration,
    },
    Pausado {
        restante: Duration,
        total: Duration,
    },
    Cumplido {
        fin: SystemTime,
        total: Duration,
    },
}
impl Temporizador {
    pub fn iniciar(&mut self, total: Duration) {
        if !total.is_zero() {
            *self = Self::EnMarcha {
                fin: SystemTime::now() + total,
                total,
            };
        }
    }
    pub fn restante_ms(&self) -> i64 {
        self.restante_en(SystemTime::now())
    }
    fn restante_en(&self, ahora: SystemTime) -> i64 {
        match self {
            Self::Inactivo => 0,
            Self::Pausado { restante, .. } => restante.as_millis() as i64,
            Self::EnMarcha { fin, .. } => {
                fin.duration_since(ahora).unwrap_or_default().as_millis() as i64
            }
            Self::Cumplido { fin, .. } => {
                -(ahora.duration_since(*fin).unwrap_or_default().as_millis() as i64)
            }
        }
    }
    pub fn total_ms(&self) -> u64 {
        match self {
            Self::Inactivo => 0,
            Self::EnMarcha { total, .. }
            | Self::Pausado { total, .. }
            | Self::Cumplido { total, .. } => total.as_millis() as u64,
        }
    }
    pub fn alternar(&mut self) {
        *self = match *self {
            Self::EnMarcha { fin, total } => Self::Pausado {
                restante: fin.duration_since(SystemTime::now()).unwrap_or_default(),
                total,
            },
            Self::Pausado { restante, total } => Self::EnMarcha {
                fin: SystemTime::now() + restante,
                total,
            },
            _ => return,
        };
    }
    pub fn comprobar(&mut self) -> bool {
        if let Self::EnMarcha { fin, total } = *self
            && SystemTime::now() >= fin
        {
            *self = Self::Cumplido { fin, total };
            true
        } else {
            false
        }
    }
}
pub fn formatear(ms: i64) -> (String, String) {
    let cs = ms.unsigned_abs() / 10;
    let segundos = cs / 100;
    let minutos = segundos / 60;
    let horas = minutos / 60;
    let signo = if ms < 0 { "−" } else { "" };
    let principal = if horas > 0 {
        format!("{signo}{horas}:{:02}:{:02}", minutos % 60, segundos % 60)
    } else {
        format!("{signo}{:02}:{:02}", minutos % 60, segundos % 60)
    };
    (principal, format!(".{:02}", cs % 100))
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn conserva_el_estado_tauri_y_completa_ajustes_antiguos() {
        let e:Estado=serde_json::from_str(r#"{"alarms":[{"hour":7,"minute":30,"days":[0,1,2,3,4],"lastFired":0}],"cities":[{"tz":"Europe/Madrid","label":"Madrid"}],"settings":{"format24":false}}"#).expect("estado Tauri válido");
        assert!(!e.settings.format24);
        assert!(e.settings.respect_mute);
        assert_eq!(e.alarms[0].minute, 30);
        let json = serde_json::to_value(&e).expect("estado serializable");
        assert_eq!(json["settings"]["format24"], false);
        assert_eq!(json["alarms"][0]["lastFired"], 0);
    }
    #[test]
    fn una_alarma_unica_se_desactiva_y_una_repetida_no_se_duplica_en_el_minuto() {
        let ahora = Local::now();
        let mut a = Alarma {
            hour: ahora.hour(),
            minute: ahora.minute(),
            ..Default::default()
        };
        assert!(a.comprobar(ahora));
        assert!(!a.enabled);
        assert!(!a.comprobar(ahora));
        let mut a = Alarma {
            hour: ahora.hour(),
            minute: ahora.minute(),
            days: vec![ahora.weekday().num_days_from_monday()],
            ..Default::default()
        };
        assert!(a.comprobar(ahora));
        assert!(a.enabled);
        assert!(!a.comprobar(ahora));
    }
    #[test]
    fn zona_horaria_respeta_el_cambio_de_verano() {
        let z = chrono_tz::Europe::Madrid;
        let verano = z
            .with_ymd_and_hms(2026, 7, 1, 12, 0, 0)
            .single()
            .expect("hora inequívoca");
        let invierno = z
            .with_ymd_and_hms(2026, 12, 1, 12, 0, 0)
            .single()
            .expect("hora inequívoca");
        assert_eq!(
            verano.naive_local() - verano.naive_utc(),
            DuracionCalendario::hours(2)
        );
        assert_eq!(
            invierno.naive_local() - invierno.naive_utc(),
            DuracionCalendario::hours(1)
        );
    }
    #[test]
    fn alarma_salta_hora_inexistente_y_encuentra_la_repetida() {
        let z = chrono_tz::Europe::Madrid;
        let a = Alarma {
            hour: 2,
            minute: 30,
            ..Default::default()
        };
        let antes = z
            .with_ymd_and_hms(2026, 3, 29, 0, 0, 0)
            .single()
            .expect("hora inequívoca");
        assert_eq!(
            a.siguiente(antes).expect("alarma del día siguiente").day(),
            30
        );
        let entre = z
            .with_ymd_and_hms(2026, 10, 25, 2, 45, 0)
            .earliest()
            .expect("primera hora de invierno");
        assert_eq!(
            a.siguiente(entre)
                .expect("segunda hora disponible")
                .timestamp()
                - entre.timestamp(),
            45 * 60
        );
    }
    #[test]
    fn pausa_y_reanudacion_conservan_el_tiempo() {
        let mut t = Temporizador::default();
        t.iniciar(Duration::from_secs(300));
        t.alternar();
        let antes = t.restante_ms();
        std::thread::sleep(Duration::from_millis(3));
        assert_eq!(t.restante_ms(), antes);
        t.alternar();
        assert!(matches!(t, Temporizador::EnMarcha { .. }));
    }
    #[test]
    fn vencimiento_se_emite_una_vez_y_el_exceso_tiene_signo() {
        let fin = SystemTime::now() - Duration::from_secs(2);
        let mut t = Temporizador::EnMarcha {
            fin,
            total: Duration::from_secs(1),
        };
        assert!(t.comprobar());
        assert!(!t.comprobar());
        assert!(t.restante_ms() <= -2000);
        assert_eq!(formatear(-2130), ("−00:02".into(), ".13".into()));
    }
}
