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
fn list_timezones() -> Vec<String> {
    chrono_tz::TZ_VARIANTS.iter().map(|t| t.name().to_string()).collect()
}

#[tauri::command]
fn tz_offset_minutes(tz: String) -> i32 {
    use chrono::{Offset, Utc};
    use std::str::FromStr;
    if let Ok(t) = chrono_tz::Tz::from_str(&tz) {
        let now = Utc::now().with_timezone(&t);
        return now.offset().fix().local_minus_utc() / 60;
    }
    0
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

fn kill_audio_processes() {
    let _ = Command::new("pkill").args(["-f","canberra-gtk-play"]).status();
    let _ = Command::new("pkill").args(["-f","paplay"]).status();
    let _ = Command::new("pkill").args(["-f","ffplay"]).status();
}

#[tauri::command]
fn play_sound(sound: Option<String>, respect_mute: Option<bool>) {
    if respect_mute.unwrap_or(false) && is_default_sink_muted() { return; }
    // Always kill any previous playback before starting new one
    kill_audio_processes();
    let path = sound.unwrap_or_else(|| "alarm-clock-elapsed".to_string());
    if path.starts_with('/') {
        let _ = Command::new("paplay").arg(&path).spawn()
            .or_else(|_| Command::new("ffplay").args(["-nodisp","-autoexit","-loglevel","quiet", &path]).spawn());
    } else {
        let canberra = Command::new("canberra-gtk-play").args(["-i", &path]).spawn();
        if canberra.is_err() {
            let p = format!("/usr/share/sounds/freedesktop/stereo/{}.oga", path);
            let _ = Command::new("paplay").arg(&p).spawn();
        }
    }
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

#[tauri::command]
fn detect_system_theme() -> String {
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            bookos_palette_css,
            load_state,
            save_state,
            list_timezones,
            tz_offset_minutes,
            notify_alarm,
            play_sound,
            stop_sound,
            list_system_sounds,
            list_user_sounds,
            upload_sound,
            delete_user_sound,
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
