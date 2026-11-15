use super::*;
use gpui::AnimationExt;

impl Vista {
    pub(super) fn nombre_ciudad(&self, s: &str) -> String {
        if self.textos.idioma == Idioma::Es {
            return s.to_owned();
        }
        let pares: [(&str, &str); 45] = [
            ("Londres", "London"),
            ("Dublín", "Dublin"),
            ("París", "Paris"),
            ("Berlín", "Berlin"),
            ("Múnich", "Munich"),
            ("Ámsterdam", "Amsterdam"),
            ("Bruselas", "Brussels"),
            ("Roma", "Rome"),
            ("Milán", "Milan"),
            ("Zúrich", "Zurich"),
            ("Viena", "Vienna"),
            ("Praga", "Prague"),
            ("Varsovia", "Warsaw"),
            ("Copenhague", "Copenhagen"),
            ("Estocolmo", "Stockholm"),
            ("Reikiavik", "Reykjavik"),
            ("Atenas", "Athens"),
            ("Estambul", "Istanbul"),
            ("Moscú", "Moscow"),
            ("Kiev", "Kyiv"),
            ("Bucarest", "Bucharest"),
            ("Nueva York", "New York"),
            ("Los Ángeles", "Los Angeles"),
            ("Ciudad de México", "Mexico City"),
            ("Cancún", "Cancun"),
            ("La Habana", "Havana"),
            ("Ciudad de Guatemala", "Guatemala City"),
            ("San José", "San Jose"),
            ("Ciudad de Panamá", "Panama City"),
            ("Bogotá", "Bogota"),
            ("Asunción", "Asuncion"),
            ("Río de Janeiro", "Rio de Janeiro"),
            ("Tokio", "Tokyo"),
            ("Seúl", "Seoul"),
            ("Pekín", "Beijing"),
            ("Taipéi", "Taipei"),
            ("Singapur", "Singapore"),
            ("Hanói", "Hanoi"),
            ("Yakarta", "Jakarta"),
            ("Bombay", "Mumbai"),
            ("Nueva Delhi", "New Delhi"),
            ("Calcuta", "Kolkata"),
            ("Daca", "Dhaka"),
            ("Katmandú", "Kathmandu"),
            ("Teherán", "Tehran"),
        ];
        let extra = [
            ("Bagdad", "Baghdad"),
            ("Riad", "Riyadh"),
            ("Dubái", "Dubai"),
            ("Jerusalén", "Jerusalem"),
            ("Ammán", "Amman"),
            ("El Cairo", "Cairo"),
            ("Túnez", "Tunis"),
            ("Argel", "Algiers"),
            ("Addis Abeba", "Addis Ababa"),
            ("Johannesburgo", "Johannesburg"),
            ("Ciudad del Cabo", "Cape Town"),
            ("Acra", "Accra"),
            ("Sídney", "Sydney"),
            ("Adelaida", "Adelaide"),
            ("Fiyi", "Fiji"),
            ("Shanghái", "Shanghai"),
        ];
        pares
            .iter()
            .chain(extra.iter())
            .find(|(es, _)| *es == s)
            .map(|(_, en)| *en)
            .unwrap_or(s)
            .to_owned()
    }
    fn pais(&self, s: &str) -> String {
        if self.textos.idioma == Idioma::Es {
            return s.to_owned();
        }
        let pares = [
            ("España", "Spain"),
            ("Reino Unido", "United Kingdom"),
            ("Irlanda", "Ireland"),
            ("Francia", "France"),
            ("Alemania", "Germany"),
            ("Países Bajos", "Netherlands"),
            ("Bélgica", "Belgium"),
            ("Italia", "Italy"),
            ("Suiza", "Switzerland"),
            ("Austria", "Austria"),
            ("Chequia", "Czechia"),
            ("Polonia", "Poland"),
            ("Dinamarca", "Denmark"),
            ("Noruega", "Norway"),
            ("Suecia", "Sweden"),
            ("Finlandia", "Finland"),
            ("Islandia", "Iceland"),
            ("Grecia", "Greece"),
            ("Turquía", "Türkiye"),
            ("Rusia", "Russia"),
            ("Ucrania", "Ukraine"),
            ("Rumanía", "Romania"),
            ("Hungría", "Hungary"),
            ("Estados Unidos", "United States"),
            ("Canadá", "Canada"),
            ("México", "Mexico"),
            ("R. Dominicana", "Dominican Republic"),
            ("Panamá", "Panama"),
            ("Perú", "Peru"),
            ("Brasil", "Brazil"),
            ("Japón", "Japan"),
            ("Corea del Sur", "South Korea"),
            ("Taiwán", "Taiwan"),
            ("Singapur", "Singapore"),
            ("Tailandia", "Thailand"),
            ("Malasia", "Malaysia"),
            ("Pakistán", "Pakistan"),
            ("Bangladés", "Bangladesh"),
            ("Irán", "Iran"),
            ("Irak", "Iraq"),
            ("Arabia Saudí", "Saudi Arabia"),
            ("E. Á. Unidos", "United Arab Emirates"),
            ("Catar", "Qatar"),
            ("Jordania", "Jordan"),
            ("Líbano", "Lebanon"),
            ("Egipto", "Egypt"),
            ("Marruecos", "Morocco"),
            ("Túnez", "Tunisia"),
            ("Argelia", "Algeria"),
            ("Kenia", "Kenya"),
            ("Etiopía", "Ethiopia"),
            ("Sudáfrica", "South Africa"),
            ("Nueva Zelanda", "New Zealand"),
            ("Fiyi", "Fiji"),
            ("Shanghái", "Shanghai"),
        ];
        pares
            .iter()
            .find(|(es, _)| *es == s)
            .map(|(_, en)| *en)
            .unwrap_or(s)
            .to_owned()
    }
    pub(super) fn ciudades_filtradas(&self, cx: &App) -> Vec<usize> {
        let filtro = normalizar(self.buscador.read(cx).texto());
        self.ciudades
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                [
                    c[0].as_str(),
                    c[1].as_str(),
                    c[3].as_str(),
                    &self.nombre_ciudad(&c[0]),
                    &self.pais(&c[1]),
                ]
                .iter()
                .any(|s| normalizar(s).contains(&filtro))
            })
            .take(80)
            .map(|(i, _)| i)
            .collect()
    }
    pub(super) fn capa(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(t) = &self.timbre {
            let a = &t.alarma;
            let contenido = div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .size(px(108.))
                        .rounded_full()
                        .bg(self.tema.seleccion())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icono("alarm", 64., self.tema.blue)),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .text_size(px(64.))
                        .line_height(px(64.))
                        .font_weight(FontWeight::LIGHT)
                        .child(t.hora.clone()),
                )
                .child(
                    div()
                        .text_size(px(16.))
                        .line_height(px(22.))
                        .text_color(self.tema.tx2)
                        .child(if a.label.is_empty() {
                            self.t("alarm")
                        } else {
                            a.label.clone()
                        }),
                )
                .child(
                    div()
                        .flex()
                        .w_full()
                        .gap(px(10.))
                        .mt(px(18.))
                        .child(
                            self.boton(
                                "posponer-alarma",
                                format!(
                                    "{} {} min",
                                    self.tr("Posponer", "Snooze"),
                                    self.estado.settings.snooze_min
                                ),
                                false,
                                Accion::PosponerAlarma,
                                cx,
                            )
                            .flex_1()
                            .h(px(54.))
                            .rounded(px(14.))
                            .text_size(px(15.))
                            .flex()
                            .items_center()
                            .justify_center(),
                        )
                        .child(
                            self.boton(
                                "detener-alarma",
                                self.tr("Detener", "Stop"),
                                true,
                                Accion::DetenerAlarma,
                                cx,
                            )
                            .bg(self.tema.red)
                            .text_color(gpui::white())
                            .flex_1()
                            .h(px(54.))
                            .rounded(px(14.))
                            .text_size(px(15.))
                            .flex()
                            .items_center()
                            .justify_center(),
                        ),
                );
            return Some(self.overlay(contenido, 420., false, cx));
        }
        match self.dialogo? {
            Dialogo::Alarma(i) => Some(self.dialogo_alarma(i, cx)),
            Dialogo::Ciudad => Some(self.dialogo_ciudad(cx)),
            Dialogo::Sonidos(d) => Some(self.dialogo_sonidos(d, cx)),
        }
    }
    fn overlay(
        &self,
        contenido: impl IntoElement,
        ancho: f32,
        cancelable: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tm = self.tema;
        div()
            .id("overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(if cancelable { 0.45 } else { 0.55 }))
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |v, _, w, cx| {
                if cancelable {
                    v.accion(Accion::Cancelar, w, cx)
                }
            }))
            .child(
                div()
                    .id("dialogo")
                    .w(px(ancho))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .rounded(px(26.))
                    .bg(tm.card)
                    .shadow(bookos_ui::tema::sombra_modal())
                    .p(px(24.))
                    .when(!cancelable, |d| d.px(px(36.)).pt(px(46.)).pb(px(28.)))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .children(self.aviso_error(cx))
                    .child(contenido),
            )
            .with_animation(
                "entrada-overlay",
                gpui::Animation::new(Duration::from_millis(150)),
                |el, t| el.opacity(t),
            )
            .into_any_element()
    }
    fn titulo_dialogo(&self, t: String) -> AnyElement {
        div()
            .text_center()
            .text_size(px(17.))
            .font_weight(FontWeight::BOLD)
            .mb(px(14.))
            .child(t)
            .into_any_element()
    }
    fn campo(&self, titulo: String, campo: impl IntoElement) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .mb(px(14.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(self.tema.tx2)
                    .font_weight(FontWeight::MEDIUM)
                    .child(titulo),
            )
            .child(campo)
            .into_any_element()
    }
    fn dialogo_alarma(&self, i: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let mut dias = div().flex().gap(px(6.));
        for (d, nombre) in self
            .textos
            .idioma
            .texto("L,M,X,J,V,S,D", "M,T,W,T,F,S,S")
            .split(',')
            .enumerate()
        {
            let seleccionado = self.borrador.days.contains(&(d as u32));
            dias = dias.child(
                self.boton(("dia", d), nombre, false, Accion::Dia(d as u32), cx)
                    .px(px(0.))
                    .flex_1()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(seleccionado, |d| d.bg(tm.blue).text_color(tm.on_accent)),
            );
        }
        let contenido = div()
            .flex()
            .flex_col()
            .child(self.titulo_dialogo(if i.is_some() {
                self.tr("Editar alarma", "Edit alarm")
            } else {
                self.tr("Nueva alarma", "New alarm")
            }))
            .child(
                self.campo(
                    self.t("hour"),
                    div()
                        .flex()
                        .justify_center()
                        .gap(px(8.))
                        .child(self.rueda(3, true, "h".into(), cx))
                        .child(self.separador_rueda(true))
                        .child(self.rueda(4, true, "min".into(), cx)),
                ),
            )
            .child(self.campo(
                self.tr("Etiqueta", "Label"),
                self.entrada(&self.etiqueta, cx),
            ))
            .child(self.campo(self.tr("Repetir", "Repeat"), dias))
            .child(
                self.campo(
                    self.tr("Sonido", "Sound"),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(self.selector_sonido(Destino::Alarma, cx))
                        .child(
                            self.boton_icono(
                                "probar-alarma",
                                "play",
                                Accion::Probar(self.borrador.sound.clone()),
                                cx,
                            )
                            .size(px(44.))
                            .bg(tm.sbg)
                            .rounded(px(14.)),
                        )
                        .child(
                            self.boton_icono("subir-alarma", "upload", Accion::Importar, cx)
                                .size(px(44.))
                                .bg(tm.sbg)
                                .rounded(px(14.)),
                        ),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        self.boton("cancelar", self.t("cancel"), false, Accion::Cancelar, cx)
                            .flex_1()
                            .text_center()
                            .h(px(48.)),
                    )
                    .child(
                        self.boton("guardar", self.t("save"), true, Accion::GuardarAlarma, cx)
                            .flex_1()
                            .text_center()
                            .h(px(48.)),
                    ),
            );
        self.overlay(contenido, 360., true, cx)
    }
    fn dialogo_ciudad(&self, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let indices = self.ciudades_filtradas(cx);
        let alto_lista = (indices.len() as f32 * 54.).clamp(64., 360.);
        let mut lista = div()
            .id("lista-ciudades")
            .h(px(alto_lista))
            .overflow_y_scroll()
            .rounded(px(14.))
            .bg(tm.sbg);
        if indices.is_empty() {
            lista = lista.child(
                div()
                    .p(px(28.))
                    .text_center()
                    .text_color(tm.tx2)
                    .text_size(px(13.))
                    .child(self.tr("Sin resultados", "No results")),
            );
        }
        for i in indices {
            let c = &self.ciudades[i];
            let activo = self.seleccion_ciudad == Some(i);
            lista = lista.child(
                div()
                    .id(("resultado-ciudad", i))
                    .px(px(14.))
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .cursor_pointer()
                    .when(activo, |d| d.bg(tm.seleccion()))
                    .hover(move |d| d.bg(tm.hov))
                    .child(
                        div()
                            .w(px(28.))
                            .text_size(px(11.))
                            .text_color(tm.tx2)
                            .child(c[2].clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.nombre_ciudad(&c[0])),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(tm.tx2)
                                    .child(self.pais(&c[1])),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(tm.tx2)
                            .child(self.hora_zona_dialogo(&c[3])),
                    )
                    .on_click(cx.listener(move |v, e: &gpui::ClickEvent, w, cx| {
                        v.accion(Accion::ElegirCiudad(i), w, cx);
                        if e.click_count() == 2 {
                            v.accion(Accion::GuardarCiudad, w, cx);
                        }
                    })),
            );
        }
        let contenido = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(self.titulo_dialogo(self.t("addCity")))
            .child(self.entrada(&self.buscador, cx))
            .child(lista)
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        self.boton("cancelar", self.t("cancel"), false, Accion::Cancelar, cx)
                            .flex_1()
                            .text_center()
                            .h(px(48.)),
                    )
                    .child(
                        self.boton("anadir", self.t("add"), true, Accion::GuardarCiudad, cx)
                            .flex_1()
                            .text_center()
                            .h(px(48.)),
                    ),
            );
        self.overlay(contenido, 360., true, cx)
    }
    fn hora_zona_dialogo(&self, tz: &str) -> String {
        tz.parse::<chrono_tz::Tz>()
            .ok()
            .map(|z| Local::now().with_timezone(&z).format("%H:%M").to_string())
            .unwrap_or_else(|| "—".into())
    }
    fn dialogo_sonidos(&self, destino: Destino, cx: &mut Context<Self>) -> AnyElement {
        let tm = self.tema;
        let actual = self.sonido_actual(destino);
        let mut lista = div()
            .id("lista-sonidos")
            .max_h(px(340.))
            .overflow_y_scroll()
            .bg(tm.sbg)
            .rounded(px(14.))
            .p(px(4.));
        for usuario in [false, true] {
            let grupo: Vec<_> = self
                .sonidos
                .iter()
                .filter(|(id, _)| id.starts_with('/') == usuario)
                .collect();
            if grupo.is_empty() {
                continue;
            }
            lista = lista.child(
                div()
                    .px(px(12.))
                    .pt(px(10.))
                    .pb(px(6.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tm.tx2)
                    .child(if usuario {
                        self.t("sound.user")
                    } else {
                        self.t("sound.system")
                    }),
            );
            for (i, (id, _)) in grupo.into_iter().enumerate() {
                let seleccionado = id == actual;
                let id_accion = id.clone();
                let mut fila = div()
                    .id((if usuario { "usuario" } else { "sistema" }, i))
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .when(seleccionado, |d| d.bg(tm.seleccion()))
                    .hover(move |d| d.bg(tm.hov))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if seleccionado { tm.blue } else { tm.tx })
                            .child(self.nombre_sonido(id)),
                    )
                    .child(self.boton_icono(
                        (if usuario { "probar-usr" } else { "probar-sys" }, i),
                        "play",
                        Accion::Probar(id.clone()),
                        cx,
                    ))
                    .on_click(cx.listener(move |v, _, w, cx| {
                        v.accion(Accion::Sonido(id_accion.clone()), w, cx)
                    }));
                if usuario {
                    fila = fila.child(self.boton_icono(
                        ("borrar-sonido", i),
                        "trash",
                        Accion::BorrarSonido(id.clone()),
                        cx,
                    ));
                }
                lista = lista.child(fila);
            }
        }
        let contenido = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(self.titulo_dialogo(self.tr("Elegir sonido", "Choose sound")))
            .child(lista)
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        self.boton(
                            "subir",
                            self.tr("Subir sonido…", "Upload sound…"),
                            false,
                            Accion::Importar,
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(
                        self.boton(
                            "cerrar-sonidos",
                            self.tr("Cerrar", "Close"),
                            false,
                            Accion::Cancelar,
                            cx,
                        )
                        .flex_1(),
                    ),
            );
        self.overlay(contenido, 420., true, cx)
    }
}
fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}
