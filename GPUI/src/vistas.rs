use super::*;
use chrono::Offset;
use gpui::AnimationExt;

impl Vista {
    pub(super) fn cabecera(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let ancho: f32 = window.viewport_size().width.into();
        let mut nav = div()
            .id("navegacion")
            .flex()
            .items_center()
            .gap(px(4.))
            .p(px(5.))
            .rounded(px(14.))
            .bg(tm.sbg);
        for s in SECCIONES {
            let seleccionado = s == self.seccion;
            let mut boton = div()
                .id(SharedString::from(format!("nav-{}", s.clave())))
                .tab_index(0)
                .focus_visible(move |s| s.border_2().border_color(tm.blue))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(3.))
                .h(px(if self.estado.settings.show_nav_icons {
                    46.
                } else {
                    32.
                }))
                .px(px(if ancho < 800. { 8. } else { 14. }))
                .rounded(px(12.))
                .text_color(if seleccionado { tm.tx } else { tm.tx2 })
                .text_size(px(if self.estado.settings.show_nav_icons {
                    11.
                } else {
                    13.
                }))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .when(seleccionado, |d| d.bg(tm.act))
                .hover(move |d| d.bg(tm.hov))
                .on_click(cx.listener(move |v, _, w, cx| v.accion(Accion::Navegar(s), w, cx)));
            if self.estado.settings.show_nav_icons {
                boton = boton.child(icono(
                    s.clave(),
                    19.,
                    if seleccionado { tm.tx } else { tm.tx2 },
                ));
            }
            if ancho >= 700. || !self.estado.settings.show_nav_icons {
                boton = boton.child(self.t(&format!("nav.{}", s.clave())));
            }
            nav = nav.child(boton);
        }
        let tinta = tm.tx.opacity(if window.is_window_active() {
            0.55
        } else {
            0.30
        });
        let control = |id: &'static str, svg: &'static str, cerrar: bool| {
            let grupo = SharedString::from(id);
            div()
                .group(grupo.clone())
                .id(id)
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |d| d.bg(if cerrar { tm.red } else { tm.hov }))
                .child(icono(svg, 16., tinta).group_hover(grupo, move |s| {
                    s.text_color(if cerrar { gpui::white() } else { tm.tx })
                }))
        };
        let botones = div()
            .absolute()
            .right(px(6.))
            .top(px(if self.completa { 7. } else { 17. }))
            .flex()
            .gap(px(4.))
            .child(
                div()
                    .id("pantalla-completa")
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(move |d| d.bg(tm.hov))
                    .child(icono("fullscreen", 16., tm.tx2))
                    .on_click(cx.listener(|v, _, w, cx| v.completa(w, cx))),
            )
            .child(
                control("minimizar", "ventana-minimizar", false)
                    .on_click(|_, w, _| w.minimize_window()),
            )
            .child(
                control(
                    "maximizar",
                    if window.is_maximized() {
                        "ventana-restaurar"
                    } else {
                        "ventana-maximizar"
                    },
                    false,
                )
                .on_click(|_, w, _| w.zoom_window()),
            )
            .child(control("cerrar", "ventana-cerrar", true).on_click(|_, w, _| w.remove_window()));
        div()
            .id("cabecera")
            .relative()
            .flex_none()
            .h(px(if self.completa { 42. } else { 62. }))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |e, w, _| {
                if e.click_count == 2 {
                    w.zoom_window();
                } else {
                    w.start_window_move();
                }
            })
            .when(!self.completa, |d| {
                d.child(
                    div()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(nav),
                )
            })
            .child(botones.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .into_any_element()
    }
    pub(super) fn pagina(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let mut pagina = div()
            .id(SharedString::from(format!(
                "pagina-{}",
                self.seccion.clave()
            )))
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .px(px(if self.seccion == Seccion::Reloj {
                0.
            } else {
                32.
            }))
            .pb(px(if self.seccion == Seccion::Reloj {
                0.
            } else {
                24.
            }))
            .overflow_y_scroll()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &gpui::MouseDownEvent, _, _| {
                    if v.dialogo.is_none() {
                        v.arrastre = Some(e.position);
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, e: &gpui::MouseUpEvent, _, cx| {
                    if let Some(inicio) = v.arrastre.take() {
                        let dx = f32::from(e.position.x - inicio.x);
                        let dy = f32::from(e.position.y - inicio.y);
                        if dx.abs() > 60. && dx.abs() > dy.abs() * 1.4 {
                            v.adyacente(if dx < 0. { 1 } else { -1 }, cx);
                        }
                    }
                }),
            )
            .on_scroll_wheel(cx.listener(|v, e: &gpui::ScrollWheelEvent, _, cx| {
                if v.dialogo.is_some() {
                    return;
                }
                let delta = e.delta.pixel_delta(px(20.));
                let x: f32 = delta.x.into();
                let y: f32 = delta.y.into();
                let ahora = Instant::now();
                if ahora < v.gesto_bloqueado {
                    return;
                }
                if ahora.duration_since(v.gesto_ultimo) > Duration::from_millis(200) {
                    v.gesto_x = 0.;
                    v.gesto_y = 0.;
                }
                v.gesto_ultimo = ahora;
                v.gesto_x += x;
                v.gesto_y += y;
                if v.gesto_y.abs() >= 8. && v.gesto_x.abs() < 16. {
                    v.gesto_bloqueado = ahora + Duration::from_millis(200);
                    return;
                }
                if v.gesto_x.abs() > 60. && v.gesto_x.abs() > v.gesto_y.abs() * 2. {
                    let sentido = if v.gesto_x < 0. { 1 } else { -1 };
                    v.adyacente(sentido, cx);
                    v.gesto_x = 0.;
                    v.gesto_y = 0.;
                    v.gesto_bloqueado = ahora + Duration::from_millis(800);
                }
            }));
        if let Some(error) = &self.error {
            pagina = pagina.child(
                div()
                    .m(px(16.))
                    .p(px(14.))
                    .rounded(px(14.))
                    .bg(tm.card)
                    .text_size(px(13.))
                    .child(error.clone())
                    .children(
                        self.error_detalle
                            .as_ref()
                            .map(|e| div().text_color(tm.tx2).child(e.clone())),
                    )
                    .child(self.boton(
                        "reintentar",
                        self.tr("Reintentar", "Retry"),
                        false,
                        Accion::Reintentar,
                        cx,
                    )),
            );
        }
        match self.seccion {
            Seccion::Reloj => {
                pagina = pagina
                    .justify_center()
                    .items_center()
                    .child(self.reloj(window))
            }
            Seccion::Alarmas => {
                pagina = pagina
                    .child(self.cabecera_pagina(
                        self.t("page.alarms"),
                        Some(Accion::NuevaAlarma),
                        cx,
                    ))
                    .child(self.alarmas(cx))
            }
            Seccion::Mundial => {
                pagina = pagina
                    .child(self.cabecera_pagina(self.t("nav.world"), Some(Accion::NuevaCiudad), cx))
                    .child(self.mundial(cx))
            }
            Seccion::Cronometro => {
                pagina = pagina
                    .when(self.cronometro.vueltas.is_empty(), |d| d.justify_center())
                    .child(self.cronometro_vista(window, cx))
            }
            Seccion::Temporizador => {
                pagina = pagina.justify_center().child(self.temporizador(window, cx))
            }
            Seccion::Ajustes => {
                pagina = pagina
                    .child(self.cabecera_pagina(self.t("settings"), None, cx))
                    .child(self.ajustes(cx))
            }
        }
        pagina
            .with_animation(
                "entrada-pagina",
                gpui::Animation::new(Duration::from_millis(140)),
                |el, t| el.opacity(0.55 + 0.45 * t),
            )
            .into_any_element()
    }
    fn cabecera_pagina(
        &self,
        titulo: String,
        accion: Option<Accion>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex_none()
            .mt(px(14.))
            .mb(px(if self.seccion == Seccion::Ajustes {
                0.
            } else {
                18.
            }))
            .px(px(4.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(24.2))
                    .font_weight(FontWeight::BOLD)
                    .child(titulo),
            )
            .children(accion.map(|a| self.boton_icono("agregar", "plus", a, cx).bg(self.tema.sbg)))
            .into_any_element()
    }
    fn cifras(&self, texto: &str, tamano: f32, peso: FontWeight, espaciado: f32) -> AnyElement {
        div()
            .flex()
            .items_baseline()
            .text_size(px(tamano))
            .line_height(px(tamano))
            .font_weight(peso)
            .children(
                texto
                    .chars()
                    .map(|c| div().mr(px(espaciado)).child(c.to_string())),
            )
            .into_any_element()
    }
    fn reloj(&self, window: &Window) -> AnyElement {
        let ahora = Local::now();
        let tm = self.tema;
        let ancho: f32 = window.viewport_size().width.into();
        let tam = if self.completa {
            (ancho * 0.26).min(340.)
        } else {
            (ancho * 0.20).min(260.)
        };
        let hora = if self.estado.settings.format24 {
            ahora.format("%H:%M").to_string()
        } else {
            ahora.format("%I:%M").to_string()
        };
        let dias = self.textos.idioma.texto(
            "Lunes,Martes,Miércoles,Jueves,Viernes,Sábado,Domingo",
            "Monday,Tuesday,Wednesday,Thursday,Friday,Saturday,Sunday",
        );
        let meses=self.textos.idioma.texto("Enero,Febrero,Marzo,Abril,Mayo,Junio,Julio,Agosto,Septiembre,Octubre,Noviembre,Diciembre","January,February,March,April,May,June,July,August,September,October,November,December");
        let fecha = format!(
            "{}, {} {} {}",
            dias.split(',')
                .nth(ahora.weekday().num_days_from_monday() as usize)
                .expect("siete días"),
            ahora.day(),
            meses
                .split(',')
                .nth(ahora.month0() as usize)
                .expect("doce meses"),
            ahora.year()
        );
        let mut bloque = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(if self.completa { 24. } else { 14. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(6.))
                    .child(self.cifras(
                        &hora,
                        tam,
                        FontWeight::EXTRA_LIGHT,
                        if self.completa { -10. } else { -8. },
                    ))
                    .when(self.estado.settings.show_seconds, |d| {
                        d.child(
                            div()
                                .ml(px(if self.completa { 8. } else { 6. }))
                                .text_size(px(if self.completa {
                                    (ancho * 0.06).min(72.)
                                } else {
                                    (ancho * 0.05).min(60.)
                                }))
                                .font_weight(FontWeight::LIGHT)
                                .text_color(tm.tx2.opacity(0.5))
                                .child(ahora.format("%S").to_string()),
                        )
                    }),
            )
            .child(
                div()
                    .text_size(px(if self.completa {
                        (ancho * 0.022).min(24.)
                    } else {
                        15.
                    }))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tm.tx2.opacity(if self.completa { 0.6 } else { 0.75 }))
                    .child(fecha),
            );
        if !self.completa
            && let Some((fecha, alarma)) = self
                .estado
                .alarms
                .iter()
                .filter_map(|a| a.siguiente(ahora).map(|f| (f, a)))
                .min_by_key(|(f, _)| f.timestamp())
        {
            let diferencia = fecha
                .date_naive()
                .signed_duration_since(ahora.date_naive())
                .num_days();
            let prefijo = match diferencia {
                0 => self.t("today"),
                1 => self.t("tomorrow"),
                _ => self
                    .textos
                    .idioma
                    .texto(
                        "lunes,martes,miércoles,jueves,viernes,sábado,domingo",
                        "Monday,Tuesday,Wednesday,Thursday,Friday,Saturday,Sunday",
                    )
                    .split(',')
                    .nth(fecha.weekday().num_days_from_monday() as usize)
                    .expect("siete días de la semana")
                    .to_owned(),
            };
            let detalle = format!(
                "{prefijo} {}{}",
                fecha.format("%H:%M"),
                if alarma.label.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", alarma.label)
                }
            );
            bloque = bloque.child(
                div()
                    .mt(px(14.))
                    .px(px(16.))
                    .py(px(8.))
                    .rounded_full()
                    .bg(tm.sbg)
                    .text_color(tm.tx2)
                    .text_size(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(icono("alarm", 14., tm.blue))
                    .child(self.t("next").replace("{t}", &detalle)),
            );
        }
        bloque.into_any_element()
    }
    fn vacio(&self, svg: &'static str, titulo: String, descripcion: String) -> AnyElement {
        div()
            .py(px(48.))
            .px(px(20.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .child(icono(svg, 48., self.tema.tx2.opacity(0.35)))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(titulo),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(self.tema.tx2)
                    .child(descripcion),
            )
            .into_any_element()
    }
    fn meta_alarma(&self, a: &Alarma) -> String {
        let dias = self.textos.idioma.dias();
        let repeticion = if a.days.is_empty() {
            self.t("once")
        } else if a.days.len() == 7 {
            self.t("everyday")
        } else if a.days == [0, 1, 2, 3, 4] {
            self.t("weekdays")
        } else if a.days == [5, 6] {
            self.t("weekend")
        } else {
            a.days
                .iter()
                .filter_map(|d| dias.get(*d as usize))
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "{} · {repeticion}",
            if a.label.is_empty() {
                self.t("alarm")
            } else {
                a.label.clone()
            }
        )
    }
    fn alarmas(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.estado.alarms.is_empty() {
            return self.vacio(
                "alarm",
                self.tr("Sin alarmas", "No alarms"),
                self.tr(
                    "Pulsa + para crear una alarma",
                    "Press + to create an alarm",
                ),
            );
        }
        let tm = self.tema;
        self.tarjeta(
            self.estado
                .alarms
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    div()
                        .id(("alarma", i))
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .px(px(18.))
                        .py(px(14.))
                        .when(i > 0, |d| d.border_t_1().border_color(tm.div))
                        .child(
                            div()
                                .id(("editar", i))
                                .flex_1()
                                .min_w_0()
                                .cursor_pointer()
                                .on_click(cx.listener(move |v, _, w, cx| {
                                    v.accion(Accion::EditarAlarma(i), w, cx)
                                }))
                                .child(
                                    div()
                                        .text_size(px(34.))
                                        .font_weight(FontWeight::LIGHT)
                                        .text_color(if a.enabled { tm.tx } else { tm.tx2 })
                                        .child(format!("{:02}:{:02}", a.hour, a.minute)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(tm.tx2)
                                        .child(self.meta_alarma(a)),
                                ),
                        )
                        .child(controles::interruptor(
                            &tm,
                            ("activar", i),
                            a.enabled,
                            cx.listener(move |v, _, w, cx| {
                                v.accion(Accion::AlternarAlarma(i), w, cx)
                            }),
                        ))
                        .child(self.boton_icono(
                            ("borrar", i),
                            "trash",
                            Accion::BorrarAlarma(i),
                            cx,
                        ))
                        .into_any_element()
                })
                .collect(),
        )
    }
    fn hora_zona(&self, tz: &str) -> Option<(String, i32)> {
        let zona: chrono_tz::Tz = tz.parse().ok()?;
        let ahora = Local::now();
        let fecha = ahora.with_timezone(&zona);
        Some((
            fecha
                .format(if self.estado.settings.format24 {
                    "%H:%M"
                } else {
                    "%I:%M"
                })
                .to_string(),
            fecha.offset().fix().local_minus_utc() - ahora.offset().local_minus_utc(),
        ))
    }
    fn mundial(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.estado.cities.is_empty() {
            return self.vacio(
                "globe",
                self.tr("Sin ciudades", "No cities"),
                self.tr(
                    "Añade ciudades para ver su hora actual",
                    "Add cities to see their current time",
                ),
            );
        }
        let tm = self.tema;
        self.tarjeta(
            self.estado
                .cities
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let (hora, diferencia) = match self.hora_zona(&c.tz) {
                        Some((h, d)) => (
                            h,
                            if d == 0 {
                                self.t("sameTime")
                            } else {
                                let minutos = d.unsigned_abs() / 60;
                                format!(
                                    "{}{}{} h",
                                    if d > 0 { "+" } else { "−" },
                                    minutos / 60,
                                    if minutos % 60 > 0 {
                                        format!(":{:02}", minutos % 60)
                                    } else {
                                        String::new()
                                    }
                                )
                            },
                        ),
                        None => (
                            "—".into(),
                            self.tr("Zona horaria desconocida", "Unknown time zone"),
                        ),
                    };
                    div()
                        .id(("ciudad", i))
                        .px(px(18.))
                        .py(px(14.))
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .when(i > 0, |d| d.border_t_1().border_color(tm.div))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(self.nombre_ciudad(&c.label)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(tm.tx2)
                                        .child(c.tz.replace('_', " ")),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .child(
                                    div()
                                        .text_size(px(34.))
                                        .font_weight(FontWeight::LIGHT)
                                        .child(hora),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(tm.tx2)
                                        .child(diferencia),
                                ),
                        )
                        .child(self.boton_icono(
                            ("borrar-ciudad", i),
                            "trash",
                            Accion::BorrarCiudad(i),
                            cx,
                        ))
                        .into_any_element()
                })
                .collect(),
        )
    }
    fn tarjeta(&self, hijos: Vec<AnyElement>) -> AnyElement {
        div()
            .flex_none()
            .w_full()
            .mb(px(16.))
            .rounded(px(25.))
            .bg(self.tema.card)
            .shadow(self.tema.sombra_reposo())
            .overflow_hidden()
            .children(hijos)
            .into_any_element()
    }
    fn display(&self, ms: i64, window: &Window) -> AnyElement {
        let (principal, fraccion) = modelo::formatear(ms);
        let ancho: f32 = window.viewport_size().width.into();
        let tam = 120f32.min((ancho - 64.) / 6.);
        div()
            .py(px(28.))
            .flex()
            .justify_center()
            .items_baseline()
            .gap(px(8.))
            .child(self.cifras(&principal, tam, FontWeight::EXTRA_LIGHT, -5.))
            .child(
                div()
                    .text_size(px(40.))
                    .text_color(self.tema.tx2.opacity(0.7))
                    .font_weight(FontWeight::LIGHT)
                    .child(fraccion),
            )
            .into_any_element()
    }
    fn boton_grande(
        &self,
        id: &'static str,
        label: String,
        principal: bool,
        ancho: bool,
        a: Accion,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.boton(id, label, principal, a, cx)
            .px(px(26.))
            .py(px(14.))
            .text_size(px(15.))
            .rounded(px(18.))
            .when(ancho, |d| d.min_w(px(200.)).text_center())
            .into_any_element()
    }
    fn cronometro_vista(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let ms = self.cronometro.transcurrido().as_millis() as i64;
        let mut botones = div().flex().justify_center().gap(px(14.)).mb(px(24.));
        if ms > 0 || self.cronometro.corriendo() {
            botones = botones.child(self.boton_grande(
                "reiniciar",
                self.t("reset"),
                false,
                false,
                Accion::Reiniciar,
                cx,
            ));
        }
        botones = botones.child(self.boton_grande(
            "iniciar",
            self.t(if self.cronometro.corriendo() {
                "pause"
            } else if ms > 0 {
                "resume"
            } else {
                "start"
            }),
            true,
            ms == 0,
            Accion::CronometroAlternar,
            cx,
        ));
        if ms > 0 || self.cronometro.corriendo() {
            botones = botones.child(self.boton_grande(
                "vuelta",
                self.t("lap"),
                false,
                false,
                Accion::Vuelta,
                cx,
            ));
        }
        let tm = self.tema;
        let min = self.cronometro.vueltas.iter().min();
        let max = self.cronometro.vueltas.iter().max();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(24.2))
                    .font_weight(FontWeight::BOLD)
                    .when(self.cronometro.vueltas.is_empty(), |d| {
                        d.text_center().mb(px(24.))
                    })
                    .when(!self.cronometro.vueltas.is_empty(), |d| {
                        d.mt(px(14.)).ml(px(4.))
                    })
                    .child(self.t("page.stopwatch")),
            )
            .child(self.display(ms, window))
            .child(botones)
            .when(!self.cronometro.vueltas.is_empty(), |d| {
                d.child(self.seccion_grupo(self.t("sec.laps"), 0.)).child(
                    self.tarjeta(
                        self.cronometro
                            .vueltas
                            .iter()
                            .enumerate()
                            .rev()
                            .map(|(i, t)| {
                                let color = if self.cronometro.vueltas.len() > 2 && Some(t) == min {
                                    tm.green
                                } else if self.cronometro.vueltas.len() > 2 && Some(t) == max {
                                    tm.red
                                } else {
                                    tm.tx
                                };
                                let (a, b) = modelo::formatear(t.as_millis() as i64);
                                div()
                                    .px(px(18.))
                                    .py(px(12.))
                                    .text_size(px(14.))
                                    .text_color(color)
                                    .flex()
                                    .justify_between()
                                    .child(format!("{} {}", self.t("lap"), i + 1))
                                    .child(format!("{a}{b}"))
                                    .into_any_element()
                            })
                            .collect(),
                    ),
                )
            })
            .into_any_element()
    }
    fn temporizador(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let mut bloque = div().flex().flex_col().child(
            div()
                .text_center()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .mb(px(24.))
                .child(self.t("page.timer")),
        );
        if matches!(self.timer, Temporizador::Inactivo) {
            bloque = bloque
                .child(
                    div()
                        .py(px(28.))
                        .flex()
                        .justify_center()
                        .gap(px(6.))
                        .child(self.rueda(0, false, self.t("hour"), cx))
                        .child(self.separador_rueda(false))
                        .child(self.rueda(1, false, self.t("minute"), cx))
                        .child(self.separador_rueda(false))
                        .child(self.rueda(2, false, self.t("second"), cx)),
                )
                .child(div().flex().justify_center().child(self.boton_grande(
                    "iniciar-timer",
                    self.t("start"),
                    true,
                    true,
                    Accion::TemporizadorIniciar,
                    cx,
                )));
        } else {
            bloque = bloque
                .child(self.display(self.timer.restante_ms(), window))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .gap(px(14.))
                        .child(self.boton_grande(
                            "cancelar-timer",
                            self.t("cancel"),
                            false,
                            false,
                            Accion::TemporizadorCancelar,
                            cx,
                        ))
                        .child(if matches!(self.timer, Temporizador::Cumplido { .. }) {
                            self.boton_grande(
                                "posponer-timer",
                                self.tr("Posponer 5 min", "Snooze 5 min"),
                                true,
                                false,
                                Accion::PosponerTimer,
                                cx,
                            )
                        } else {
                            self.boton_grande(
                                "pausa-timer",
                                self.t(if matches!(self.timer, Temporizador::EnMarcha { .. }) {
                                    "pause"
                                } else {
                                    "resume"
                                }),
                                true,
                                false,
                                Accion::TemporizadorAlternar,
                                cx,
                            )
                        }),
                );
        }
        bloque.into_any_element()
    }
    fn seccion_grupo(&self, titulo: String, margen: f32) -> AnyElement {
        div()
            .mt(px(margen))
            .mb(px(10.))
            .ml(px(6.))
            .text_size(px(12.))
            .line_height(px(16.4))
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.tema.tx2)
            .child(titulo)
            .into_any_element()
    }
    fn tarjeta_ajustes(&self, filas: Vec<Stateful<Div>>) -> AnyElement {
        let ultima = filas.len().saturating_sub(1);
        let divisor = self.tema.div;
        self.tarjeta(
            filas
                .into_iter()
                .enumerate()
                .map(|(i, f)| {
                    f.when(i < ultima, |d| {
                        d.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left(px(20.))
                                .right(px(20.))
                                .h(px(0.5))
                                .bg(divisor),
                        )
                    })
                    .into_any_element()
                })
                .collect(),
        )
    }
    fn ajustes(&self, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let s = &self.estado.settings;
        let fila = |id: &'static str, titulo: String, sub: String, c: AnyElement| {
            div()
                .id(id)
                .relative()
                .min_h(px(48.))
                .px(px(20.))
                .py(px(14.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(14.))
                                .line_height(px(19.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(titulo),
                        )
                        .child(
                            div()
                                .mt(px(2.))
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .text_color(tm.tx2)
                                .child(sub),
                        ),
                )
                .child(c)
        };
        let interruptor = |id: &'static str, valor: bool, cx: &mut Context<Self>| {
            controles::interruptor(
                &tm,
                id,
                valor,
                cx.listener(move |v, _, w, cx| v.accion(Accion::Ajuste(id), w, cx)),
            )
            .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .child(self.seccion_grupo(self.t("sec.sound"), 20.))
            .child(self.tarjeta_ajustes(vec![
                fila(
                    "sonido-alarma",
                    self.tr("Sonido de alarma por defecto", "Default alarm sound"),
                    self.tr("Se usa en nuevas alarmas", "Used for new alarms"),
                    self.selector_sonido(Destino::Predeterminado, cx),
                ),
                fila(
                    "sonido-timer",
                    self.tr("Sonido de cuenta atrás", "Timer sound"),
                    self.tr("Cuando acaba el temporizador", "When the countdown ends"),
                    self.selector_sonido(Destino::Temporizador, cx),
                ),
                fila(
                    "silencio",
                    self.tr("Respetar silencio del sistema", "Respect system mute"),
                    self.tr(
                        "No sonar si el audio está silenciado",
                        "Do not play when audio is muted",
                    ),
                    interruptor("respectMute", s.respect_mute, cx),
                ),
                fila(
                    "posponer",
                    self.tr("Posponer (snooze)", "Snooze"),
                    self.tr("Minutos al pulsar Posponer", "Minutes when pressing Snooze"),
                    self.pasos("snoozeMin", s.snooze_min, cx),
                ),
                fila(
                    "duracion",
                    self.tr("Duración máxima del bucle", "Maximum alarm duration"),
                    self.tr(
                        "La alarma se detiene sola tras estos minutos",
                        "Alarm stops automatically after these minutes",
                    ),
                    self.pasos("loopMaxMin", s.loop_max_min, cx),
                ),
            ]))
            .child(self.seccion_grupo(self.t("sec.appearance"), 4.))
            .child(self.tarjeta_ajustes(vec![
                fila(
                    "formato",
                    self.tr("Formato 24 horas", "24-hour format"),
                    self.tr("13:45 en lugar de 1:45 PM", "13:45 instead of 1:45 PM"),
                    interruptor("format24", s.format24, cx),
                ),
                fila(
                    "segundos",
                    self.tr("Mostrar segundos en Reloj", "Show clock seconds"),
                    self.tr("Segundero junto a la hora", "Seconds next to the time"),
                    interruptor("showSeconds", s.show_seconds, cx),
                ),
                fila(
                    "iconos",
                    self.tr("Iconos en la navegación", "Navigation icons"),
                    self.tr(
                        "Alterna entre iconos con nombre y solo texto",
                        "Switch between icons with labels and text only",
                    ),
                    interruptor("showNavIcons", s.show_nav_icons, cx),
                ),
                fila(
                    "paleta",
                    self.tr("Paleta dinámica de BookOS", "BookOS dynamic palette"),
                    self.tr(
                        "Usar los colores del fondo de pantalla",
                        "Use wallpaper colors",
                    ),
                    interruptor("dynamicPalette", s.paleta_dinamica, cx),
                ),
            ]))
            .into_any_element()
    }
    fn pasos(&self, k: &'static str, v: u32, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .p(px(4.))
            .bg(self.tema.sbg)
            .rounded(px(14.))
            .child(
                self.boton_icono((k, 0usize), "minus", Accion::Paso(k, -1), cx)
                    .size(px(30.)),
            )
            .child(
                div()
                    .min_w(px(56.))
                    .text_center()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{v} min")),
            )
            .child(
                self.boton_icono((k, 1usize), "plus", Accion::Paso(k, 1), cx)
                    .size(px(30.)),
            )
            .into_any_element()
    }
    pub(super) fn selector_sonido(&self, d: Destino, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let sonido = self.sonido_actual(d);
        let nombre = self.nombre_sonido(sonido);
        div()
            .id(SharedString::from(format!("sonido-{sonido}")))
            .tab_index(0)
            .flex_1()
            .min_w_0()
            .max_w(px(220.))
            .h(px(if matches!(d, Destino::Alarma) {
                44.
            } else {
                38.
            }))
            .px(px(14.))
            .rounded(px(14.))
            .bg(tm.sbg)
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .hover(move |s| s.bg(tm.hov))
            .child(icono("note", 15., tm.tx2))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(nombre),
            )
            .child(icono("chev", 15., tm.tx2))
            .on_click(cx.listener(move |v, _, w, cx| v.accion(Accion::Sonidos(d), w, cx)))
            .into_any_element()
    }
    pub(super) fn nombre_sonido(&self, s: &str) -> String {
        if s.starts_with('/') {
            std::path::Path::new(s)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        } else {
            let i = servicios::SONIDOS.iter().position(|x| *x == s);
            let es = [
                "Alarma",
                "Campana",
                "Completado",
                "Mensaje",
                "Llamada entrante",
                "Inicio de sesión",
                "Cierre de sesión",
                "Vaciar papelera",
            ];
            let en = [
                "Alarm",
                "Bell",
                "Complete",
                "Message",
                "Incoming call",
                "Login",
                "Logout",
                "Empty trash",
            ];
            i.map(|i| {
                if self.textos.idioma == Idioma::Es {
                    es[i]
                } else {
                    en[i]
                }
                .to_owned()
            })
            .unwrap_or_else(|| s.replace('-', " "))
        }
    }
    pub(super) fn entrada(&self, e: &Entity<Entrada>, cx: &App) -> AnyElement {
        let vacio = e.read(cx).texto().is_empty();
        let pista = if e == &self.buscador {
            self.tr("Buscar ciudad o país…", "Search city or country…")
        } else {
            self.tr("Etiqueta (opcional)", "Label (optional)")
        };
        div()
            .relative()
            .h(px(40.))
            .w_full()
            .px(px(14.))
            .flex()
            .items_center()
            .bg(self.tema.sbg)
            .rounded(px(14.))
            .text_size(px(14.))
            .when(vacio, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(14.))
                        .text_color(self.tema.tx2)
                        .child(pista),
                )
            })
            .child(e.clone())
            .into_any_element()
    }
    pub(super) fn separador_rueda(&self, compacta: bool) -> AnyElement {
        div()
            .mt(px(if compacta { 42. } else { 58. }))
            .text_size(px(38.))
            .font_weight(FontWeight::LIGHT)
            .text_color(self.tema.tx2.opacity(0.5))
            .child(":")
            .into_any_element()
    }
    pub(super) fn rueda(
        &self,
        i: usize,
        compacta: bool,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tm = self.tema;
        let alto = if compacta { 44. } else { 56. };
        let max = if i == 0 || i == 3 { 23 } else { 59 };
        let v = self.ruedas[i];
        let mut rueda = div()
            .id(("rueda", i))
            .relative()
            .w(px(if compacta { 74. } else { 96. }))
            .h(px(alto * 3.))
            .rounded(px(if compacta { 14. } else { 18. }))
            .bg(tm.sbg)
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_scroll_wheel(cx.listener(move |v, e: &gpui::ScrollWheelEvent, w, cx| {
                cx.stop_propagation();
                let d = e.delta.pixel_delta(px(20.));
                v.resto_ruedas[i] -= f32::from(d.y);
                let pasos = (v.resto_ruedas[i] / alto).trunc() as i32;
                v.resto_ruedas[i] -= pasos as f32 * alto;
                if pasos != 0 {
                    v.accion(Accion::Rueda(i, pasos), w, cx);
                }
            }));
        for desplazamiento in [-1i32, 0, 1] {
            let n = v as i32 + desplazamiento;
            rueda = rueda.child(
                div()
                    .id((
                        SharedString::from(format!("rueda-{i}")),
                        (desplazamiento + 1) as usize,
                    ))
                    .h(px(alto))
                    .w_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(if compacta { 26. } else { 34. }))
                    .font_weight(if desplazamiento == 0 {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::LIGHT
                    })
                    .text_color(if desplazamiento == 0 {
                        tm.tx
                    } else {
                        tm.tx2.opacity(0.45)
                    })
                    .when(desplazamiento == 0, |d| {
                        d.border_t_1().border_b_1().border_color(tm.div)
                    })
                    .child(if n >= 0 && n <= max {
                        format!("{n:02}")
                    } else {
                        String::new()
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |v, e: &gpui::MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            v.accion(
                                if e.click_count == 2 {
                                    Accion::EditarRueda(i)
                                } else {
                                    Accion::Rueda(i, desplazamiento)
                                },
                                w,
                                cx,
                            );
                        }),
                    ),
            );
        }
        if self.editando == Some(i) {
            rueda = rueda.child(
                div()
                    .absolute()
                    .top(px(alto))
                    .left_0()
                    .right_0()
                    .h(px(alto))
                    .bg(tm.card)
                    .border_2()
                    .border_color(tm.blue)
                    .text_size(px(if compacta { 26. } else { 34. }))
                    .child(self.numeros[i].clone())
                    .on_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, w, cx| {
                        if e.keystroke.key == "enter" {
                            v.accion(Accion::ConfirmarRueda, w, cx)
                        }
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(rueda)
            .child(
                div()
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tm.tx2)
                    .child(label.to_uppercase()),
            )
            .into_any_element()
    }
}
