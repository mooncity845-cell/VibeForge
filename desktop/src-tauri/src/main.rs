#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cloud;
mod engine;
mod expertise;
mod history;
mod lab;
mod mcp;
mod profile;
mod setup;
mod sync;
mod terminal;
mod updates;
mod voice;

use engine::Result as VfResult;
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{Emitter, Manager};
type UpdateState = Arc<updates::Updater>;
type SyncState = Arc<sync::Bridge>;
#[tauri::command]
fn starter_kit(project: String) -> VfResult<usize> {
    setup::starter(&project)
}
#[tauri::command]
fn companion(state: tauri::State<SyncState>, enable: bool) -> VfResult<String> {
    let auto = state.status()["autonomous"] == true;
    let active = state.pause_for_update()?;
    let result = sync::companion(enable);
    if active {
        state.toggle(true)?;
        state.autonomy(auto)?;
    }
    result
}
#[tauri::command]
fn stop_studio_terminal() {
    setup::stop_native();
}
#[tauri::command]
fn plugin() -> VfResult<String> {
    sync::install()
}
#[tauri::command]
fn trust_window(state: tauri::State<SyncState>, id: String) -> VfResult<()> {
    state.trust_window(&id)
}
#[tauri::command]
fn autonomy(state: tauri::State<SyncState>, enabled: bool) -> VfResult<Value> {
    state.autonomy(enabled)?;
    Ok(state.status())
}
#[tauri::command]
fn server(
    state: tauri::State<SyncState>,
    enabled: bool,
    autonomous: Option<bool>,
) -> VfResult<Value> {
    state.toggle(enabled)?;
    if enabled {
        state.autonomy(autonomous == Some(true))?;
    }
    Ok(state.status())
}
#[tauri::command]
fn select_scene(state: tauri::State<SyncState>, window_id: String) -> VfResult<Value> {
    state.choose(&window_id)
}
#[tauri::command]
fn status(state: tauri::State<SyncState>) -> Value {
    state.status()
}
#[tauri::command]
fn assets(project: String) -> VfResult<Vec<engine::Asset>> {
    engine::assets(&project)
}
#[tauri::command]
async fn studio_open() -> Option<bool> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
            System::Diagnostics::ToolHelp::*,
        };
        // Only return a boolean. No process names or paths leave this function.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return None;
            }
            let mut entry = PROCESSENTRY32W::default();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut next = Process32FirstW(snap, &mut entry);
            let mut found = false;
            while next != 0 {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|v| *v == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if name.eq_ignore_ascii_case("RobloxStudioBeta.exe")
                    || name.eq_ignore_ascii_case("RobloxStudio.exe")
                {
                    found = true;
                    break;
                }
                next = Process32NextW(snap, &mut entry);
            }
            CloseHandle(snap);
            Some(found)
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}
#[tauri::command]
async fn read_asset(project: String, id: String) -> VfResult<tauri::ipc::Response> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::asset_bytes(&project, &id).map(tauri::ipc::Response::new)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn folder(project: String) -> VfResult<()> {
    let root = engine::project(&project)?;
    let path = if root.join(".vibeforge").join("assets").exists() {
        engine::asset_dir(&project)?
    } else {
        root
    };
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
async fn studio(
    state: tauri::State<'_, SyncState>,
    project: String,
    action: String,
    options: Value,
) -> VfResult<Value> {
    let bridge = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if action == "local_result" {
            bridge.local_result(options)
        } else if action == "studio_output" {
            bridge.local_output(&options["session"])
        } else if action == "review" {
            bridge.review(&project, options.get("checks").cloned())
        } else if action == "insert_asset" {
            let (name, payload) =
                mcp::insert_data(&project, options["id"].as_str().ok_or("ID requis")?)?;
            bridge.send(name, payload)
        } else if matches!(
            action.as_str(),
            "sync_script" | "inspect_scene" | "audit_scene" | "create_road" | "create_building"
        ) {
            bridge.send(&action, options)
        } else {
            Err("Action non autorisée".into())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn smoke_done(app: tauri::AppHandle, ready: bool) {
    if std::env::args().nth(1).as_deref() == Some("--smoke") {
        app.exit(if ready { 0 } else { 2 })
    }
}
#[tauri::command]
async fn check_updates(
    app: tauri::AppHandle,
    state: tauri::State<'_, UpdateState>,
) -> VfResult<Value> {
    let service = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.check(|v| {
            let _ = app.emit("vf-update-progress", v);
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn apply_update(app: tauri::AppHandle, version: String) -> VfResult<()> {
    #[cfg(windows)]
    {
        if app.state::<terminal::Sessions>().active() {
            return Err("Ferme les terminaux ouverts avant de redémarrer.".into());
        }
        let bridge = app.state::<SyncState>();
        let autonomous = bridge.status()["autonomous"] == true;
        let was_running = bridge.pause_for_update()?;
        if let Err(e) = app.state::<UpdateState>().launch(&version) {
            if was_running {
                bridge.toggle(true)?;
                bridge.autonomy(autonomous)?;
            }
            return Err(e);
        }
        app.exit(0);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (app, version);
        Err("Mise à jour réservée à Windows.".into())
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("--mcp") {
        if let Some(path) = args.get(2) {
            if engine::project(path).is_ok() {
                mcp::serve(path);
                return;
            }
        }
        std::process::exit(2)
    }
    #[cfg(windows)]
    if args.get(1).map(String::as_str) == Some("--test-pty") {
        if terminal::smoke().is_err() {
            std::process::exit(3)
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("--verify-update") {
        let dir = std::env::current_dir().unwrap();
        if let Err(e) = updates::validate_package(&dir) {
            eprintln!("{e}");
            std::process::exit(5)
        }
        println!("Sigstore and installer verified");
        return;
    }
    let smoke = args.get(1).map(String::as_str) == Some("--smoke");
    tauri::Builder::default()
        .manage(Arc::new(updates::Updater::default()))
        .manage(terminal::Sessions::default())
        .manage(Arc::new(sync::Bridge::default()))
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            if !smoke {
                updates::cleanup()
            }
            if smoke {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    handle.exit(4);
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_updates,
            apply_update,
            terminal::detect,
            terminal::launch,
            terminal::input,
            terminal::kill,
            terminal::resize,
            terminal::configure,
            versions,
            voice_input,
            plugin,
            companion,
            autonomy,
            trust_window,
            stop_studio_terminal,
            starter_kit,
            server,
            select_scene,
            status,
            studio_open,
            studio_install,
            link_profile,
            cancel_profile,
            answer_request,
            test_studio_mcp,
            create_project,
            check_project,
            assets,
            read_asset,
            folder,
            studio,
            smoke_done,
            runtime
        ])
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::Destroyed = e {
                w.state::<terminal::Sessions>().close();
                let _ = w.state::<SyncState>().toggle(false);
            }
        })
        .run(tauri::generate_context!())
        .expect("Démarrage de VibeForge");
}
#[tauri::command]
fn runtime() -> Value {
    json!({"webLogin":profile::configured().is_some(),"smoke":std::env::args().nth(1).as_deref()==Some("--smoke"),"version":env!("CARGO_PKG_VERSION")})
}

#[tauri::command]
async fn studio_install() -> Value {
    let mut info = setup::info();
    info["terminalOnly"] = json!(sync::terminal_only());
    info
}
#[tauri::command]
async fn test_studio_mcp() -> VfResult<usize> {
    tauri::async_runtime::spawn_blocking(setup::probe)
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn create_project(parent: String, name: String) -> VfResult<String> {
    setup::create(&parent, &name)
}
#[tauri::command]
async fn check_project(project: String) -> VfResult<()> {
    engine::project(&project).map(|_| ())
}

#[tauri::command]
async fn link_profile(web: bool, client_id: String, read: bool, upload: bool) -> VfResult<Value> {
    let n = profile::begin();
    tauri::async_runtime::spawn_blocking(move || profile::link(web, n, client_id, read, upload))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn cancel_profile() {
    profile::cancel()
}

#[tauri::command]
fn answer_request(state: tauri::State<SyncState>, id: String, allow: bool) -> VfResult<()> {
    state.answer(&id, allow)
}

#[tauri::command]
async fn versions(project: String, opts: Value) -> VfResult<Value> {
    tauri::async_runtime::spawn_blocking(move || history::run(&project, opts))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn voice_input(action: String, lang: String, pcm: String) -> VfResult<Value> {
    tauri::async_runtime::spawn_blocking(move || voice::run(&action, &lang, &pcm))
        .await
        .map_err(|e| e.to_string())?
}
