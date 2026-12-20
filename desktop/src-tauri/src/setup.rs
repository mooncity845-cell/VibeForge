//! Local, non-persistent checks. Studio's MCP and the Sync bridge are independent.
use crate::engine::{self, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

pub fn valid_name(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "NUL" | "PRN" | "AUX" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(*prefix)
            .is_some_and(|s| s.chars().count() == 1 && "0123456789¹²³".contains(s))
    });
    !reserved
        && !name.is_empty()
        && name.trim() == name
        && !name.ends_with('.')
        && name.encode_utf16().count() <= 96
        && !name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
}

pub fn create(parent: &str, name: &str) -> Result<String> {
    if !valid_name(name) {
        return Err("Choisis un nom de dossier valide pour Windows.".into());
    }
    let path = Path::new(parent);
    if !path.is_absolute() {
        return Err("Sélectionne un dossier parent.".into());
    }
    let root = engine::project(parent)?;
    fs::create_dir(root.join(name)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "Ce dossier existe déjà. Utilise « Ouvrir un dossier ».".to_string()
        } else {
            e.to_string()
        }
    })?;
    Ok(path.join(name).to_string_lossy().into_owned())
}

pub fn starter(project: &str) -> Result<usize> {
    let dir = engine::project(project)?.join("ForgeKit");
    let files = [
        (
            "Interface.luau",
            include_str!("../../studio/kit/Interface.luau"),
        ),
        (
            "Visits.server.luau",
            include_str!("../../studio/kit/Visits.server.luau"),
        ),
        (
            "Welcome.client.luau",
            include_str!("../../studio/kit/Welcome.client.luau"),
        ),
    ];
    // Reserve a new directory exclusively, including against existing links.
    fs::create_dir(&dir).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "ForgeKit existe déjà. Aucun fichier remplacé.".to_string()
        } else {
            format!("Création de ForgeKit impossible. {e}")
        }
    })?;
    let mut created = Vec::new();
    for (name, src) in files {
        let path = dir.join(name);
        let write = fs::File::create_new(&path).and_then(|mut file| {
            created.push(path);
            file.write_all(src.as_bytes())
        });
        if let Err(e) = write {
            for p in created {
                let _ = fs::remove_file(p);
            }
            let _ = fs::remove_dir(&dir);
            return Err(format!("Écriture de ForgeKit impossible. {e}"));
        }
    }
    Ok(created.len())
}

// Never run a shell, project script or PATH lookup. The official mcp.bat
// is only a preference among independently verified install locations.
#[derive(Default)]
struct Installation {
    studio: bool,
    helper: Option<PathBuf>,
}

fn regular(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        } // Reparse points, including junctions.
    }
    meta.file_type().is_file() || meta.file_type().is_dir()
}

fn scan(roots: &[PathBuf]) -> Installation {
    let mut result = Installation::default();
    let mut candidates = Vec::new();
    let mut hints = Vec::new();
    for root in roots {
        let Ok(root) = root.canonicalize() else {
            continue;
        };
        for name in ["Roblox Studio", "Roblox"] {
            let folder = root.join(name);
            if !regular(&folder) || !folder.is_dir() {
                continue;
            }
            let bat = folder.join("mcp.bat");
            if regular(&bat) && bat.is_file() {
                if let Ok(file) = fs::File::open(&bat) {
                    let mut text = String::new();
                    if file.take(16384).read_to_string(&mut text).is_ok() {
                        hints.push(text.to_ascii_lowercase());
                    }
                }
            }
            let versions = folder.join("Versions");
            let mut dirs = vec![folder.clone()];
            if regular(&versions) && versions.is_dir() {
                if let Ok(entries) = fs::read_dir(&versions) {
                    dirs.extend(
                        entries
                            .flatten()
                            .filter(|e| e.file_name().to_string_lossy().starts_with("version-"))
                            .map(|e| e.path()),
                    );
                }
            }
            for dir in dirs {
                if !regular(&dir) || !dir.is_dir() {
                    continue;
                }
                let studio = ["RobloxStudioBeta.exe", "RobloxStudio.exe"]
                    .iter()
                    .map(|file| dir.join(file))
                    .any(|path| regular(&path) && path.is_file());
                result.studio |= studio;
                // The modern flat Studio folder can also host the helper separately.
                // Ignore stale version-* folders missing Studio itself.
                if !studio && !(name == "Roblox Studio" && dir == folder) {
                    continue;
                }
                let path = dir.join("StudioMCP.exe");
                if !regular(&path) || !path.is_file() {
                    continue;
                }
                let Ok(path) = path.canonicalize() else {
                    continue;
                };
                if path.parent() != Some(dir.as_path()) {
                    continue;
                }
                let modified = path.metadata().and_then(|m| m.modified()).ok();
                candidates.push((studio, modified, path));
            }
        }
    }
    result.helper = candidates
        .into_iter()
        .max_by_key(|(studio, modified, path)| {
            let text = path.to_string_lossy();
            let lower = text.trim_start_matches(r"\\?\").to_ascii_lowercase();
            let preferred = hints.iter().any(|hint| hint.contains(&lower));
            (preferred, *studio, *modified)
        })
        .map(|(_, _, path)| path);
    result
}

fn installed() -> Installation {
    let mut roots: Vec<_> = dirs::data_local_dir().into_iter().collect();
    if cfg!(windows) {
        for key in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(path) = std::env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
            {
                roots.push(path);
            }
        }
    }
    scan(&roots)
}

pub fn info() -> Value {
    let install = installed();
    json!({"installed":install.studio,"mcp":install.helper.is_some()})
}

fn response(r: &mut impl BufRead, id: u32) -> Result<Value> {
    for _ in 0..64 {
        let mut line = String::new();
        let limit = 14 * 1024 * 1024;
        let size = Read::by_ref(r)
            .take(limit)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if size as u64 >= limit {
            return Err("Réponse Studio trop volumineuse".into());
        }
        if size == 0 {
            break;
        }
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if msg["jsonrpc"] != "2.0" || msg["id"] != id {
            continue;
        }
        return msg
            .get("result")
            .cloned()
            .ok_or_else(|| "Studio MCP a refusé la requête.".into());
    }
    Err("Réponse de Studio MCP absente ou invalide.".into())
}
const NATIVE: &[&str] = &[
    "list_roblox_studios",
    "search_game_tree",
    "inspect_instance",
    "script_read",
    "script_search",
    "script_grep",
    "get_studio_state",
    "start_stop_play",
    "get_console_output",
    "screen_capture",
    "character_navigation",
    "user_keyboard_input",
    "user_mouse_input",
    "search_asset",
    "generate_mesh",
    "generate_material",
    "generate_animation",
    "generate_procedural_model",
    "wait_job_finished",
    "generate_avatar",
    "insert_asset",
];
fn initialize(mut r: &mut impl BufRead, out: &mut impl Write) -> Result<Value> {
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"VibeForge","version":env!("CARGO_PKG_VERSION")}}});
    writeln!(out, "{init}")
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    let result = response(&mut r, 1)?;
    if !result["protocolVersion"].is_string() || !result["capabilities"]["tools"].is_object() {
        return Err("Studio MCP n’annonce aucun outil.".into());
    }
    let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    let list = json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}});
    writeln!(out, "{ready}\n{list}")
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    let tools = response(&mut r, 2)?;
    let count = tools["tools"]
        .as_array()
        .ok_or("Liste MCP manquante")?
        .iter()
        .filter(|t| {
            t["name"].as_str().is_some_and(|s| !s.trim().is_empty()) && t["inputSchema"].is_object()
        })
        .count();
    if count == 0 {
        return Err("Aucun outil annoncé par Studio MCP.".into());
    }
    Ok(tools)
}
fn transact(
    mut r: &mut impl BufRead,
    out: &mut impl Write,
    tools: &Value,
    seq: &mut u32,
    request: Option<Value>,
) -> Result<Value> {
    let Some(args) = request else {
        return Ok(json!(tools["tools"].as_array().unwrap().len()));
    };
    let name = args["tool"].as_str().ok_or("Nom d’outil manquant")?;
    let available: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| NATIVE.contains(&t["name"].as_str().unwrap_or("")))
        .collect();
    if name == "playtest" {
        return crate::lab::scenario(&args["arguments"], &available, |tool, params| {
            *seq += 1;
            let msg = json!({"jsonrpc":"2.0","id":*seq,"method":"tools/call","params":{"name":tool,"arguments":params}});
            writeln!(out, "{msg}")
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
            response(&mut r, *seq)
        });
    }
    if name == "discover" {
        return Ok(json!({"content":[{"type":"text","text":json!(available).to_string()}]}));
    }
    if !available.iter().any(|t| t["name"] == name) {
        return Err("Outil absent ou non autorisé par VibeForge".into());
    }
    let params = args.get("arguments").cloned().unwrap_or(json!({}));
    if !params.is_object()
        || (name != "list_roblox_studios"
            && !params["studio_id"]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty()))
    {
        return Err("Choisis un studio_id explicite".into());
    }
    *seq += 1;
    let msg = json!({"jsonrpc":"2.0","id":*seq,"method":"tools/call","params":{"name":name,"arguments":params}});
    writeln!(out, "{msg}")
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    response(&mut r, *seq)
}
#[cfg(test)]
fn exchange(input: impl Read, mut out: impl Write, request: Option<Value>) -> Result<Value> {
    let mut r = BufReader::new(input);
    let tools = initialize(&mut r, &mut out)?;
    transact(&mut r, &mut out, &tools, &mut 2, request)
}
#[cfg(test)]
fn handshake(input: impl Read, out: impl Write) -> Result<usize> {
    Ok(exchange(input, out, None)?.as_u64().unwrap() as usize)
}
pub fn probe() -> Result<usize> {
    Ok(native(None)?.as_u64().unwrap_or(0) as usize)
}
// A single stdio client owns both pipes. Serialize calls, never replay a
// mutation after a broken connection. Stopping Studio interrupts a pending read.
use std::sync::{mpsc, Mutex};
type Task = (Option<Value>, mpsc::Sender<Result<Value>>);
struct Terminal {
    child: std::process::Child,
    tx: mpsc::SyncSender<Task>,
    worker: std::thread::JoinHandle<()>,
    count: usize,
    since: std::time::Instant,
}
static TERMINAL_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn terminal_generation() -> u64 {
    TERMINAL_GENERATION.load(std::sync::atomic::Ordering::Acquire)
}
impl Drop for Terminal {
    fn drop(&mut self) {
        TERMINAL_GENERATION.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
static TERMINAL: Mutex<Option<Terminal>> = Mutex::new(None);
static SERIAL: Mutex<()> = Mutex::new(());
static PAUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn start() -> Result<Terminal> {
    let path = installed()
        .helper
        .ok_or("Studio MCP introuvable. La liaison par plugin reste disponible.")?;
    let dir = path.parent().ok_or("Dossier Studio MCP inaccessible")?;
    let mut cmd = Command::new(&path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let input = child.stdout.take().unwrap();
    let mut out = child.stdin.take().unwrap();
    let (tx, rx) = mpsc::sync_channel::<Task>(1);
    let worker = std::thread::Builder::new()
        .name("studio-stdio".into())
        .spawn(move || {
            let mut r = BufReader::new(input);
            let Ok((first, reply)) = rx.recv() else {
                return;
            };
            let tools = match initialize(&mut r, &mut out) {
                Ok(tools) => tools,
                Err(e) => {
                    let _ = reply.send(Err(e));
                    return;
                }
            };
            let mut seq = 2;
            for (request, reply) in std::iter::once((first, reply)).chain(rx) {
                let response = transact(&mut r, &mut out, &tools, &mut seq, request);
                let broken = response.is_err();
                if reply.send(response).is_err() || broken {
                    break;
                }
            }
        })
        .map_err(|e| {
            let _ = child.kill();
            let _ = child.wait();
            e.to_string()
        })?;
    Ok(Terminal {
        child,
        worker,
        tx,
        count: 0,
        since: std::time::Instant::now(),
    })
}
pub fn pause_native(paused: bool) {
    let mut slot = TERMINAL.lock().unwrap();
    PAUSED.store(paused, std::sync::atomic::Ordering::Release);
    if paused {
        slot.take();
    }
}
pub fn stop_native() {
    TERMINAL.lock().unwrap().take();
}
fn prune(slot: &mut Option<Terminal>) {
    if slot
        .as_mut()
        .is_some_and(|t| t.worker.is_finished() || !matches!(t.child.try_wait(), Ok(None)))
    {
        slot.take();
    }
}
pub fn terminal_status() -> Value {
    let mut slot = TERMINAL.lock().unwrap();
    prune(&mut slot);
    match slot.as_ref() {
        Some(t) => {
            json!({"active":true,"tools":t.count,"uptime":t.since.elapsed().as_secs(),"busy":SERIAL.try_lock().is_err()})
        }
        None => json!({"active":false}),
    }
}
pub fn native(request: Option<Value>) -> Result<Value> {
    let _call = SERIAL
        .try_lock()
        .map_err(|_| "Studio traite déjà une demande.")?;
    let probe = request.is_none();
    let (tx, rx) = mpsc::channel();
    let pid = {
        let mut slot = TERMINAL.lock().unwrap();
        if PAUSED.load(std::sync::atomic::Ordering::Acquire) {
            return Err("Connexion en pause".into());
        }
        prune(&mut slot);
        if slot.is_none() {
            *slot = Some(start()?);
        }
        let t = slot.as_ref().unwrap();
        t.tx.try_send((request, tx))
            .map_err(|_| "Session Studio interrompue.")?;
        t.child.id()
    };
    let result = rx
        .recv_timeout(Duration::from_secs(if probe { 8 } else { 90 }))
        .unwrap_or_else(|_| {
            Err("Studio ne répond pas. Vérifie le serveur MCP dans Assistant.".into())
        });
    let mut slot = TERMINAL.lock().unwrap();
    if let Some(t) = slot.as_mut().filter(|t| t.child.id() == pid) {
        if let Ok(ref value) = result {
            if probe {
                t.count = value.as_u64().unwrap_or(0) as usize
            }
        } else {
            slot.take();
        }
    } else {
        return Err("Session Studio terminée.".into());
    }
    result
}
#[test]
fn one_handshake_for_successive_requests() {
    let stream = [
        json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}}}),
        json!({"tools":[{"name":"list_roblox_studios","inputSchema":{}}]}),
        json!({"content":[{"type":"text","text":"first"}]}),
        json!({"content":[{"type":"text","text":"second"}]}),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, r)| format!("{}\n", json!({"jsonrpc":"2.0","id":i+1,"result":r})))
    .collect::<String>();
    let mut input = BufReader::new(stream.as_bytes());
    let mut out = vec![];
    let tools = initialize(&mut input, &mut out).unwrap();
    let mut seq = 2;
    for label in ["first", "second"] {
        let result = transact(
            &mut input,
            &mut out,
            &tools,
            &mut seq,
            Some(json!({"tool":"list_roblox_studios"})),
        )
        .unwrap();
        assert_eq!(result["content"][0]["text"], label);
    }
    let log = String::from_utf8(out).unwrap();
    assert_eq!(log.matches("tools/list").count(), 1);
    assert_eq!(log.matches("tools/call").count(), 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starter_is_explicit_and_never_replaces_files() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let path = create(&dir.to_string_lossy(), "Test").unwrap();
        assert_eq!(fs::read_dir(&path).unwrap().count(), 0);
        assert_eq!(starter(&path).unwrap(), 3);
        let files = crate::history::run(&path, json!({"op":"scan"})).unwrap();
        assert_eq!(files.as_object().unwrap().len(), 3);
        assert!(files["ForgeKit/Visits.server.luau"]
            .as_str()
            .unwrap()
            .contains("UpdateAsync"));
        let custom = Path::new(&path).join("ForgeKit/Interface.luau");
        fs::write(&custom, "my code").unwrap();
        assert!(starter(&path).is_err());
        assert_eq!(fs::read_to_string(custom).unwrap(), "my code");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn projects_do_not_escape_or_overwrite() {
        for n in ["", "a/b", "..", "aux", "LPT1.txt", "COM²", "C:\\a", "a."] {
            assert!(!valid_name(n))
        }
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let base = dir.to_str().unwrap();
        assert!(create(base, "Îles RP").is_ok());
        assert!(create(base, "Îles RP").is_err());
        assert!(create(base, "../escape").is_err());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn studio_helper_layouts_and_launcher_preference() {
        let dir = std::env::temp_dir().join(format!("Studio test {}", uuid::Uuid::new_v4()));
        let roots = std::slice::from_ref(&dir);
        let versions = dir.join("Roblox/Versions");
        let p = versions.join("version-test");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("StudioMCP.exe"), "").unwrap();
        assert!(scan(roots).helper.is_none());
        fs::write(p.join("RobloxStudioBeta.exe"), "").unwrap();
        let exe = p.join("StudioMCP.exe").canonicalize().unwrap();
        let new = versions.join("version-new");
        fs::create_dir(&new).unwrap();
        fs::write(new.join("RobloxStudio.exe"), "").unwrap();
        assert_eq!(scan(roots).helper.as_ref(), Some(&exe));
        let flat = dir.join("Roblox Studio");
        fs::create_dir(&flat).unwrap();
        fs::write(flat.join("RobloxStudio.exe"), "").unwrap();
        fs::write(flat.join("StudioMCP.exe"), "").unwrap();
        let modern = flat.join("StudioMCP.exe").canonicalize().unwrap();
        let bat = dir.join("Roblox/mcp.bat");
        fs::write(&bat, format!("@echo off\r\n\"{}\" %*", modern.display())).unwrap();
        assert_eq!(scan(roots).helper.as_ref(), Some(&modern));
        fs::write(&bat, format!("\"{}\"", exe.display())).unwrap();
        assert_eq!(scan(roots).helper.as_ref(), Some(&exe));
        fs::remove_file(exe).unwrap();
        assert_eq!(scan(roots).helper.as_ref(), Some(&modern));
        fs::remove_file(modern).unwrap();
        fs::write(dir.join("StudioMCP.exe"), "").unwrap();
        fs::write(bat, format!("\"{}\"", dir.join("StudioMCP.exe").display())).unwrap();
        assert!(scan(roots).studio && scan(roots).helper.is_none());
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn diagnostic_lists_tools_without_calling_them() {
        let init = json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{}}}});
        for (tools, ok) in [
            (json!([]), false),
            (json!([{}]), false),
            (json!([{"name":"read","inputSchema":{}}]), true),
        ] {
            let end = json!({"jsonrpc":"2.0","id":2,"result":{"tools":tools}});
            let data = format!("log\n{init}\n{end}\n");
            let mut out = vec![];
            assert_eq!(handshake(data.as_bytes(), &mut out).is_ok(), ok);
            let log = String::from_utf8(out).unwrap();
            assert!(log.contains("tools/list") && !log.contains("tools/call"))
        }
        assert!(handshake(&b""[..], vec![]).is_err())
    }
}
#[cfg(test)]
#[test]
fn native_proxy_is_scoped() {
    let input=[json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}}}),json!({"tools":[{"name":"execute_luau","inputSchema":{}},{"name":"screen_capture","inputSchema":{}}]}),json!({"content":[{"type":"image","data":"test"}]})].into_iter().enumerate().map(|(i,r)|format!("{}\n",json!({"jsonrpc":"2.0","id":i+1,"result":r}))).collect::<String>();
    let ask = |tool: &str, args: Value| {
        exchange(
            input.as_bytes(),
            Vec::new(),
            Some(json!({"tool":tool,"arguments":args})),
        )
    };
    assert!(!ask("discover", json!({}))
        .unwrap()
        .to_string()
        .contains("execute_luau"));
    assert!(ask("execute_luau", json!({"studio_id":"x"})).is_err());
    assert!(ask("screen_capture", json!({})).is_err());
    assert_eq!(
        ask("screen_capture", json!({"studio_id":"x"})).unwrap()["content"][0]["type"],
        "image"
    );
}

#[test]
fn playtest_stdio_preserves_instance_and_collects_console() {
    let stream=[
 json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}}}),
 json!({"tools":[{"name":"inspect_instance","inputSchema":{}},{"name":"get_console_output","inputSchema":{}}]}),
 json!({"content":[{"type":"text","text":"Porte"}]}),
 json!({"content":[{"type":"text","text":"[error] script failed"}]})
 ].into_iter().enumerate().map(|(i,r)|format!("{}\n",json!({"jsonrpc":"2.0","id":i+1,"result":r}))).collect::<String>();
    let mut out = vec![];
    let r=exchange(stream.as_bytes(),&mut out,Some(json!({"tool":"playtest","arguments":{"studio_id":"selected","steps":[{"tool":"inspect_instance","expect":"Porte"}]}}))).unwrap();
    assert_eq!(r["structuredContent"]["verdict"], "FAIL");
    let log = String::from_utf8(out).unwrap();
    assert_eq!(log.matches("selected").count(), 2);
    assert_eq!(log.matches("get_console_output").count(), 1);
}

pub fn studio_open() -> Option<bool> {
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
