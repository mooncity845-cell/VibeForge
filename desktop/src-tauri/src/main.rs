#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod context;
mod local_ai;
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
fn workspace(state: tauri::State<SyncState>,project:String,session:String,live:String)->VfResult<()> {
    state.workspace(&project,&session,&live)
}
#[tauri::command]
fn project_brief(project:String,text:Option<String>)->VfResult<String>{
    context::brief(&project,text)
}
#[tauri::command]
async fn verify_engines()->VfResult<Value>{
    tauri::async_runtime::spawn_blocking(context::probe).await.map_err(|e|e.to_string())?
}
fn grants(status:&Value)->Vec<String>{
    serde_json::from_value(status["grants"].clone()).unwrap_or_default()
}
#[tauri::command]
fn starter_kit(project: String) -> VfResult<usize> {
    setup::starter(&project)
}
#[tauri::command]
fn companion(state: tauri::State<SyncState>, enable: bool) -> VfResult<String> {
    let previous = state.status();
    let auto = previous["autonomous"] == true;
    let active = state.pause_for_update()?;
    let result = sync::companion(enable);
    if active {
        state.toggle(true)?;
        state.autonomy(auto,grants(&previous))?;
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
fn autonomy(state: tauri::State<SyncState>, enabled: bool, actions:Option<Vec<String>>) -> VfResult<Value> {
    state.autonomy(enabled,actions.unwrap_or_default())?;
    Ok(state.status())
}
#[tauri::command]
fn server(
    state: tauri::State<SyncState>,
    enabled: bool,
    autonomous: Option<bool>,
    actions: Option<Vec<String>>,
) -> VfResult<Value> {
    state.toggle(enabled)?;
    if enabled {
        state.autonomy(autonomous == Some(true),actions.unwrap_or_default())?;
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
    setup::studio_open()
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
        } else if action=="local_draft" {
            let code = options["source"].as_str().filter(|v| !v.trim().is_empty() && v.len()<=20000).ok_or("Brouillon invalide")?;
            let kind = match options["kind"].as_str() {
                Some("LocalScript")=>"LocalScript", Some("Script")=>"Script", _=>return Err("Type de script invalide".into())
            };
            let session = options["session"].as_str().filter(|v| !v.is_empty()).ok_or("Scène absente")?;
            bridge.send("create_script",json!({"session":session,"kind":kind,"name":"Qwen - Brouillon","source":code}))
        } else if action=="quality_windows" {
            bridge.send("studio_native",serde_json::json!({"tool":"list_roblox_studios","arguments":{}}))
        } else if action=="quality_capture" {
            let id=options["studio_id"].as_str().filter(|v|!v.trim().is_empty() && v.len()<=150).ok_or("ID de fenêtre Studio requis")?;
            bridge.send("studio_native",serde_json::json!({"tool":"screen_capture","arguments":{"studio_id":id}}))
        } else if action == "batch_upload" {
            let item = engine::assets(&project)?.into_iter().find(|a| options["id"]==a.id && matches!(a.kind.as_str(),"3d"|"world"|"sfx"|"music")).ok_or("Création introuvable")?;
            if !item.id.bytes().all(|c|c.is_ascii_hexdigit()) || item.file!=format!("{}.{}",item.id,if item.kind=="world" || item.kind=="3d" {"glb"}else{"wav"}) {return Err("Fichier incompatible".into())}
            bridge.send("roblox_upload",serde_json::json!({"project":project,"file":format!(".vibeforge/assets/{}",item.file),"name":item.name.chars().take(50).collect::<String>()}))
        } else if action == "batch_operation" {
            bridge.send("roblox_read",serde_json::json!({"kind":"operation","id":options["id"]}))
        } else if action == "place_import" || action == "studio_quality" {
            bridge.send(&action,options)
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
        let previous=bridge.status();
        let autonomous = previous["autonomous"] == true;
        let was_running = bridge.pause_for_update()?;
        if let Err(e) = app.state::<UpdateState>().launch(&version) {
            if was_running {
                bridge.toggle(true)?;
                bridge.autonomy(autonomous,grants(&previous))?;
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
        .manage(local_ai::State::default())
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
            local_ai::local_prepare, local_ai::local_adapter, local_ai::local_chat, local_ai::local_stop, local_ai::local_status,
            check_updates,
            apply_update,
            workspace, project_brief, verify_engines,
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
            project_image,
            assets,
            read_asset,
            folder,
            studio,
            smoke_done,
            runtime
        ])
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::Destroyed = e {
                w.state::<local_ai::State>().lock().unwrap().stop();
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
    info["pluginInstalled"] = json!(sync::plugin_installed());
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
async fn project_image(project: String) -> VfResult<Option<String>> {
    use base64::prelude::{Engine, BASE64_STANDARD};
    use std::io::Read;
    tauri::async_runtime::spawn_blocking(move || -> VfResult<Option<String>> {
        let root = engine::project(&project)?;
        const LIMIT: u64 = 2 * 1024 * 1024;
        for stem in ["cover","thumbnail","screenshot"] {
            for ext in ["png","jpg","jpeg","webp"] {
                let file = root.join(format!("{stem}.{ext}"));
                let Ok(meta) = file.symlink_metadata() else {continue};
                if !meta.is_file() || meta.len() > LIMIT || !file.canonicalize().is_ok_and(|p| p.starts_with(&root)) {continue}
                let Ok(f) = std::fs::File::open(file) else {continue};
                let mut buf = Vec::new();
                if f.take(LIMIT+1).read_to_end(&mut buf).is_err() || buf.len() > LIMIT as usize {continue}
                let mime = if buf.starts_with(b"\x89PNG\r\n\x1a\n") {"png"}
                    else if buf.starts_with(&[255,216,255]) {"jpeg"}
                    else if buf.starts_with(b"RIFF") && buf.get(8..12)==Some(b"WEBP") {"webp"}
                    else {continue};
                return Ok(Some(format!("data:image/{mime};base64,{}", BASE64_STANDARD.encode(buf))))
            }
        }
        Ok(None)
    }).await.map_err(|e|e.to_string())?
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
