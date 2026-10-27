#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bookos_activity;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn config_path() -> PathBuf {
    let mut p = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("bookos-clock");
    let _ = fs::create_dir_all(&p);
    p.push("state.json");
    p
}

#[tauri::command]
fn load_state() -> serde_json::Value {
    let p = config_path();
    if let Ok(s) = fs::read_to_string(&p) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
            return v;
        }
    }
    serde_json::json!({ "alarms": [], "cities": [], "theme": "auto" })
}

#[tauri::command]
fn save_state(state: serde_json::Value) -> Result<(), String> {
    let p = config_path();
    let s = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
    fs::write(&p, s).map_err(|e| e.to_string())
}

#[tauri::command]
fn notify_alarm(title: String, body: String) {
    let _ = Command::new("notify-send")
        .args(["-a", "Bookos Clock", "-i", "alarm-symbolic", "-u", "critical", &title, &body])
        .spawn();
}

fn is_default_sink_muted() -> bool {
    let out = Command::new("pactl").args(["get-sink-mute", "@DEFAULT_SINK@"]).output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout).to_lowercase();
        return s.contains("yes");
    }
    false
}

// Solo el reproductor que lanzó Clock: el `pkill -f paplay` de antes cortaba
// también la música o los avisos de cualquier otra aplicación del usuario.
static PLAYER: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);

fn kill_audio_processes() {
    if let Some(mut child) = PLAYER.lock().expect("nadie entra en pánico con el candado cogido").take() {
        let _ = child.kill();
        // Recoge el proceso para que no quede zombi, haya terminado ya o no.
        let _ = child.wait();
    }
}

#[tauri::command]
fn play_sound(sound: Option<String>, respect_mute: Option<bool>) {
    if respect_mute.unwrap_or(false) && is_default_sink_muted() { return; }
    // Always kill any previous playback before starting new one
    kill_audio_processes();
    let path = sound.unwrap_or_else(|| "alarm-clock-elapsed".to_string());
    let child = if path.starts_with('/') {
        Command::new("paplay").arg(&path).spawn()
            .or_else(|_| Command::new("ffplay").args(["-nodisp","-autoexit","-loglevel","quiet", &path]).spawn())
    } else {
        Command::new("canberra-gtk-play").args(["-i", &path]).spawn().or_else(|_| {
            let p = format!("/usr/share/sounds/freedesktop/stereo/{}.oga", path);
            Command::new("paplay").arg(&p).spawn()
        })
    };
    *PLAYER.lock().expect("nadie entra en pánico con el candado cogido") = child.ok();
}

#[tauri::command]
fn stop_sound() {
    kill_audio_processes();
}

#[tauri::command]
fn list_system_sounds() -> Vec<serde_json::Value> {
    let mut out = vec![];
    // freedesktop ids commonly available
    for id in ["alarm-clock-elapsed","bell","complete","message","phone-incoming-call","service-login","service-logout","trash-empty"] {
        out.push(serde_json::json!({"id": id, "name": id.replace('-'," "), "kind":"system"}));
    }
    out
}

#[tauri::command]
fn upload_sound(src: String, name: String) -> Result<String, String> {
    use std::path::Path;
    let mut dest = dirs::config_dir().ok_or("no config dir")?;
    dest.push("bookos-clock");
    dest.push("sounds");
    let _ = fs::create_dir_all(&dest);
    let ext = Path::new(&src).extension().and_then(|e| e.to_str()).unwrap_or("ogg");
    let safe = name.chars().filter(|c| c.is_alphanumeric() || *c=='-' || *c=='_').collect::<String>();
    let filename = if safe.is_empty() { format!("sound.{}", ext) } else { format!("{}.{}", safe, ext) };
    dest.push(&filename);
    fs::copy(&src, &dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

#[tauri::command]
fn delete_user_sound(path: String) -> Result<(), String> {
    // Only allow deleting from our sounds dir
    let mut dir = dirs::config_dir().ok_or("no config dir")?;
    dir.push("bookos-clock");
    dir.push("sounds");
    let p = std::path::PathBuf::from(&path);
    if !p.starts_with(&dir) { return Err("forbidden".into()); }
    fs::remove_file(&p).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_user_sounds() -> Vec<serde_json::Value> {
    let mut out = vec![];
    let mut dir = match dirs::config_dir() { Some(d) => d, None => return out };
    dir.push("bookos-clock");
    dir.push("sounds");
    if let Ok(entries) = fs::read_dir(&dir) {
        for e in entries.flatten() {
            if let Some(p) = e.path().to_str() {
                let name = e.path().file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
                out.push(serde_json::json!({"id": p, "name": name, "kind":"user"}));
            }
        }
    }
    out
}

/// El tema del escritorio, preguntado al portal XDG.
///
/// Va **antes** que `kreadconfig6`: esa orden solo sabe de Plasma y lee el
/// `kdeglobals` del usuario, que en una sesión BookOS no lo escribe nadie —el
/// tema se elige en la tarjeta de Apariencia y vive en `panel.conf`—, así que
/// la app se quedaba con el tema con el que se instaló el sistema. El portal
/// lo sirve la sesión que esté corriendo: BookOS desde el propio compositor,
/// y Plasma y GNOME también, de modo que esto funciona en las tres.
///
/// `color-scheme`: 1 oscuro, 2 claro, 0 sin preferencia. `gdbus` viene con
/// GLib, que ya es dependencia de cualquier app Tauri: no añade nada.
fn portal_color_scheme() -> Option<String> {
    let salida = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.ReadOne",
            "org.freedesktop.appearance",
            "color-scheme",
        ])
        .output()
        .ok()?;
    // Contesta «(<uint32 1>,)»; el 0 es «sin preferencia» y no es respuesta.
    let texto = String::from_utf8_lossy(&salida.stdout);
    let n = texto.split("uint32").nth(1)?.trim_start().chars().next()?;
    match n {
        '1' => Some("dark".to_string()),
        '2' => Some("light".to_string()),
        _ => None,
    }
}

#[tauri::command]
fn detect_system_theme() -> String {
    if let Some(tema) = portal_color_scheme() {
        return tema;
    }
    // Try KDE: kreadconfig6/5 → ColorScheme name contains "Dark"/"Light"
    let kde_attempts = [
        ("kreadconfig6", &["--group", "General", "--key", "ColorScheme"][..]),
        ("kreadconfig5", &["--group", "General", "--key", "ColorScheme"][..]),
    ];
    for (bin, args) in kde_attempts {
        if let Ok(out) = Command::new(bin).args(args).output() {
            let s = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if s.contains("dark") { return "dark".into(); }
            if s.contains("light") { return "light".into(); }
        }
    }
    // GNOME
    if let Ok(out) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
    {
        let s = String::from_utf8_lossy(&out.stdout).to_lowercase();
        if s.contains("dark") { return "dark".into(); }
        if s.contains("light") { return "light".into(); }
    }
    "auto".into()
}

/// Quita el zoom de página que WebKitGTK hace con el pellizco del touchpad.
///
/// No hay ajuste para eso ni en WebKit ni en Tauri, y la página no se entera:
/// el pellizco lo consume un `GtkGestureZoom` de la propia vista y llega como
/// `setMagnification`, no como `wheel` ni `touch*`, así que ningún
/// `preventDefault` lo frena. Se apaga ese gesto y ningún otro: con fase `None`
/// GTK deja de pasarle eventos (gtkeventcontroller.c, 3.24). Va en
/// `on_page_load` para cubrir también las ventanas que se abran después.
fn desactivar_zoom_por_pellizco<R: tauri::Runtime>(
    webview: &tauri::Webview<R>,
    _: &tauri::webview::PageLoadPayload<'_>,
) {
    #[cfg(target_os = "linux")]
    let _ = webview.with_webview(|webview| {
        use gtk::glib::translate::from_glib_none;
        use gtk::prelude::*;

        // WebKitGTK guarda ahí el gesto (WebKitWebViewBase.cpp, 2.52.5). No es
        // API pública: si la clave cambia, no se encuentra y el zoom vuelve.
        // Lo guardado es un puntero C a un GObject, no un tipo de Rust.
        let Some(gesto) = (unsafe { webview.inner().data::<gtk::ffi::GtkGesture>("wk-view-zoom-gesture") }) else {
            return;
        };
        let gesto: gtk::Gesture = unsafe { from_glib_none(gesto.as_ptr()) };
        gesto.set_propagation_phase(gtk::PropagationPhase::None);
    });
}

/// Qué quiere elegir el frontend. Cada campo es una bandera `--pick-*` de
/// `bookos-explorer`.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Eleccion {
    modo: ModoEleccion,
    #[serde(default)]
    multiple: bool,
    #[serde(default)]
    patrones: Vec<String>,
    nombre_filtro: Option<String>,
    titulo: Option<String>,
    nombre: Option<String>,
    inicio: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum ModoEleccion {
    Open,
    Save,
    Folder,
}

/// Selector de archivos del sistema: `bookos-explorer` en modo portal
/// (AI-DESIGN-SYSTEM §9), nunca el diálogo de GTK. `None` es que el usuario
/// canceló. Sin el explorador instalado devuelve el error `sin-explorador` y
/// el frontend cae al diálogo de Tauri.
#[tauri::command]
async fn elegir_ruta(eleccion: Eleccion) -> Result<Option<Vec<String>>, String> {
    let salida = std::env::temp_dir().join(format!(
        "{}-pick-{}-{}.txt",
        env!("CARGO_PKG_NAME"),
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    let mut orden = std::process::Command::new("bookos-explorer");
    orden.arg("--bookos-portal").arg(&salida).arg("--pick-mode").arg(match eleccion.modo {
        ModoEleccion::Open => "open",
        ModoEleccion::Save => "save",
        ModoEleccion::Folder => "folder",
    });
    if eleccion.multiple {
        orden.arg("--pick-multiple");
    }
    for patron in &eleccion.patrones {
        orden.arg("--pick-pattern").arg(patron);
    }
    for (bandera, valor) in [
        ("--pick-filter-name", &eleccion.nombre_filtro),
        ("--pick-title", &eleccion.titulo),
        ("--pick-name", &eleccion.nombre),
        ("--pick-start", &eleccion.inicio),
    ] {
        if let Some(valor) = valor {
            orden.arg(bandera).arg(valor);
        }
    }
    let mut hijo = match orden.spawn() {
        Ok(hijo) => hijo,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err("sin-explorador".into()),
        Err(e) => return Err(e.to_string()),
    };
    // Se espera a que el explorador salga y solo entonces se lee: escribe el
    // fichero justo antes de `exit`, y leerlo en cuanto aparece (lo que hace
    // el Viewer) puede pillarlo vacío y tomarlo por una cancelación. Es lo
    // mismo que hace el portal del compositor.
    tauri::async_runtime::spawn_blocking(move || {
        let fin = hijo.wait();
        let texto = std::fs::read_to_string(&salida);
        // Sin fichero es que se canceló: no hay nada que borrar.
        let _ = std::fs::remove_file(&salida);
        fin.map_err(|e| e.to_string())?;
        let rutas: Vec<String> = texto.unwrap_or_default().lines().map(str::to_owned).collect();
        Ok((!rutas.is_empty()).then_some(rutas))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bookos_language() -> String {
    let locale = std::env::var("LANG").unwrap_or_else(|_| "en".into());
    let Some(home) = std::env::var_os("HOME") else {
        return if locale.to_lowercase().starts_with("es") { "es" } else { "en" }.into();
    };
    let path = std::path::PathBuf::from(home).join(".config/bookos/settings.json");
    let language = std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str::<serde_json::Value>(&json).ok())
        .and_then(|settings| settings.get("AppLanguage").and_then(|value| value.as_str()).map(str::to_owned));
    match language.as_deref() {
        Some("es") => "es".into(),
        Some("en") => "en".into(),
        _ if locale.to_lowercase().starts_with("es") => "es".into(),
        _ => "en".into(),
    }
}

fn main() {
    tauri::Builder::default()
        .on_page_load(desactivar_zoom_por_pellizco)
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            elegir_ruta,
            bookos_palette_css,
            load_state,
            save_state,
            notify_alarm,
            play_sound,
            stop_sound,
            list_system_sounds,
            list_user_sounds,
            upload_sound,
            delete_user_sound,
            bookos_language,
            detect_system_theme
            ,bookos_activity::bookos_activity_publish
            ,bookos_activity::bookos_activity_close
        ])
        .setup(|app| {
            use tauri::Manager;
            bookos_activity::listen(app.handle().clone(), "com.bookos.clock");
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running app");
}

// ── Color dinámico ───────────────────────────────────────────────────────
// La paleta la genera BookOS Settings desde el fondo de pantalla y la deja en
// ~/.config/bookos/palette.css. Aquí solo se lee: quien tiñe es la hoja, que
// el cliente bookos-palette.js inyecta al final de <head>.
#[tauri::command]
fn bookos_palette_css() -> String {
    std::env::var("HOME").ok()
        .map(|h| std::path::Path::new(&h).join(".config/bookos/palette.css"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}
