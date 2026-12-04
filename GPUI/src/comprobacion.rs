//! Control de pruebas locales; solo se compila con `--features comprobacion`.
use super::*;
use gpui::{InputEvent, KeyDownEvent, Keystroke, MouseDownEvent, MouseUpEvent, point};
use serde_json::{Value, json};

pub fn iniciar(vista: &Entity<Vista>, window: &Window, cx: &mut App) {
    let Some(ruta) = std::env::var_os("BOOKOS_CLOCK_PRUEBA").map(std::path::PathBuf::from) else {
        return;
    };
    let vista = vista.downgrade();
    window
        .spawn(cx, async move |cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let Ok(texto) = std::fs::read_to_string(&ruta) else {
                    continue;
                };
                if let Err(e) = std::fs::remove_file(&ruta) {
                    eprintln!("No se pudo consumir la orden de prueba: {e}");
                    break;
                }
                let orden = serde_json::from_str::<Value>(&texto);
                let r = match orden {
                    Ok(o) => cx
                        .update(|w, cx| ejecutar(&vista, w, cx, &o))
                        .map_err(|e| e.to_string())
                        .and_then(|v| v),
                    Err(e) => Err(e.to_string()),
                };
                let salida = match r {
                    Ok(v) => v,
                    Err(e) => json!({"error":e}),
                };
                if let Err(e) = std::fs::write(ruta.with_extension("respuesta"), salida.to_string())
                {
                    eprintln!("No se pudo escribir el resultado de prueba: {e}");
                }
            }
        })
        .detach();
}
fn ejecutar(
    vista: &gpui::WeakEntity<Vista>,
    w: &mut Window,
    cx: &mut App,
    o: &Value,
) -> Result<Value, String> {
    let accion = o["accion"].as_str().ok_or("falta acción")?;
    match accion {
        "activar"=>w.activate_window(),
        "clic"=>{
            let p=point(px(o["x"].as_f64().ok_or("falta x")? as f32),px(o["y"].as_f64().ok_or("falta y")? as f32));
            let cuenta=o["veces"].as_u64().unwrap_or(1) as usize;
            w.dispatch_event(MouseDownEvent{button:MouseButton::Left,position:p,click_count:cuenta,..Default::default()}.to_platform_input(),cx);
            w.dispatch_event(MouseUpEvent{button:MouseButton::Left,position:p,click_count:cuenta,..Default::default()}.to_platform_input(),cx);
        },
        "rueda"=>{
            w.dispatch_event(gpui::ScrollWheelEvent{position:point(px(o["x"].as_f64().unwrap_or(450.) as f32),px(o["y"].as_f64().unwrap_or(300.) as f32)),delta:gpui::ScrollDelta::Pixels(point(px(o["dx"].as_f64().unwrap_or(0.) as f32),px(o["dy"].as_f64().unwrap_or(0.) as f32))),modifiers:Default::default(),touch_phase:gpui::TouchPhase::Moved}.to_platform_input(),cx);
        },
        "mover"=>{w.dispatch_event(gpui::MouseMoveEvent{position:point(px(o["x"].as_f64().unwrap_or(10.) as f32),px(o["y"].as_f64().unwrap_or(10.) as f32)),pressed_button:None,modifiers:Default::default()}.to_platform_input(),cx);},
        "tecla"=>{
            let tecla=Keystroke::parse(o["tecla"].as_str().ok_or("falta tecla")?).map_err(|e|e.to_string())?;
            w.dispatch_event(KeyDownEvent{keystroke:tecla,is_held:false,prefer_character_input:false}.to_platform_input(),cx);
        },
        "tamano"=>w.resize(size(px(o["ancho"].as_f64().ok_or("falta ancho")? as f32),px(o["alto"].as_f64().ok_or("falta alto")? as f32))),
        "cerrar"=>w.remove_window(),
        _=>return vista.update(cx,|v,cx|{
            match accion {
                "tema"=>{let oscuro=o["oscuro"].as_bool().ok_or("falta oscuro")?;v.oscuro_sistema=Some(oscuro);v.tema=if v.estado.settings.paleta_dinamica{Tema::cargar(oscuro)}else if oscuro{Tema::oscuro()}else{Tema::claro()};},
                "texto"=>{
                    use gpui::EntityInputHandler;
                    let campo=[&v.etiqueta,&v.buscador].into_iter().chain(v.numeros.iter()).find(|e|e.focus_handle(cx).is_focused(w)).cloned().ok_or("ningún campo de texto tiene el foco")?;
                    campo.update(cx,|e,cx|e.replace_text_in_range(None,o["texto"].as_str().unwrap_or_default(),w,cx));
                },
                "sonar"=>v.motor(Peticion::ProbarAlarma(Alarma{label:"Prueba de alarma".into(),..Default::default()})),
                "estado"=>return Ok(json!({"seccion":v.seccion.clave(),"idioma":v.textos.idioma.texto("es","en"),"alarmas":v.estado.alarms,"ciudades":v.estado.cities,"ajustes":v.estado.settings,"timer":format!("{:?}",v.timer),"restante":v.timer.restante_ms(),"cronometro":v.cronometro.transcurrido().as_millis(),"corriendo":v.cronometro.corriendo(),"vueltas":v.cronometro.vueltas.len(),"dialogo":v.dialogo.map(|d|match d{Dialogo::Alarma(_)=>"alarma",Dialogo::Ciudad=>"ciudad",Dialogo::Sonidos(_)=>"sonidos"}),"error":v.error,"detalle":v.error_detalle,"timbre":v.timbre.is_some(),"pospuestas":v.pospuestas,"ruedas":v.ruedas,"tamano":[f32::from(w.viewport_size().width),f32::from(w.viewport_size().height)]})),
                _=>return Err("acción de prueba desconocida".into()),
            }cx.notify();Ok(json!({"correcto":true}))
        }).map_err(|e|e.to_string())?,
    }
    Ok(json!({"correcto":true}))
}
