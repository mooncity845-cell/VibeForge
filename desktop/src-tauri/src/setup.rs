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

// Do not run shell wrappers, search PATH or look inside a game directory.
fn find_in(versions: &Path) -> Option<PathBuf> {
    let root = versions.canonicalize().ok()?;
    fs::read_dir(&root)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let p = entry.path();
            if !entry.file_type().ok()?.is_dir()
                || !entry.file_name().to_string_lossy().starts_with("version-")
            {
                return None;
            }
            let studio = p.join("RobloxStudioBeta.exe");
            if !studio.is_file() {
                return None;
            }
            Some((studio.metadata().ok()?.modified().ok()?, p))
        })
        .max_by_key(|e| e.0)
        .map(|e| e.1)
}
fn installed() -> Option<PathBuf> {
    find_in(&dirs::data_local_dir()?.join("Roblox").join("Versions"))
}
fn mcp_exe(p: &Path) -> Option<PathBuf> {
    let path = p.join("StudioMCP.exe");
    let file = fs::symlink_metadata(&path).ok()?;
    (file.file_type().is_file() && path.canonicalize().ok()?.parent() == Some(p)).then_some(path)
}
pub fn info() -> Value {
    let dir = installed();
    json!({"installed":dir.is_some(),"mcp":dir.as_deref().and_then(mcp_exe).is_some()})
}

fn response(r: &mut impl BufRead, id: u32) -> Result<Value> {
    for _ in 0..64 {
        let mut line = String::new();
        if r.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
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
fn exchange(input: impl Read, mut out: impl Write, request: Option<Value>) -> Result<Value> {
    let mut r = BufReader::new(input.take(14 * 1024 * 1024));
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
    let Some(args) = request else {
        return Ok(json!(count));
    };
    let name = args["tool"].as_str().ok_or("Nom d’outil manquant")?;
    let available: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| NATIVE.contains(&t["name"].as_str().unwrap_or("")))
        .collect();
    if name == "playtest" {
        let mut seq = 2;
        return crate::lab::scenario(&args["arguments"], &available, |tool, params| {
            seq += 1;
            let msg = json!({"jsonrpc":"2.0","id":seq,"method":"tools/call","params":{"name":tool,"arguments":params}});
            writeln!(out, "{msg}")
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
            response(&mut r, seq)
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
    let msg = json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":name,"arguments":params}});
    writeln!(out, "{msg}")
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    response(&mut r, 3)
}
#[cfg(test)]
fn handshake(input: impl Read, out: impl Write) -> Result<usize> {
    Ok(exchange(input, out, None)?.as_u64().unwrap() as usize)
}
pub fn probe() -> Result<usize> {
    Ok(native(None)?.as_u64().unwrap_or(0) as usize)
}
pub fn native(request: Option<Value>) -> Result<Value> {
    let wait = if request.is_some() { 90 } else { 6 };
    let dir = installed().ok_or("Studio non trouvé")?;
    let path = mcp_exe(&dir).ok_or("StudioMCP.exe non trouvé")?;
    let mut cmd = Command::new(path);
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
    let result = (|| {
        let input = child.stdout.take().ok_or("Sortie indisponible")?;
        let out = child.stdin.take().ok_or("Entrée indisponible")?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(exchange(input, out, request));
            })
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(Duration::from_secs(wait))
            .map_err(|_| "Studio MCP ne répond pas. Vérifie son activation dans Studio.")?
    })();
    let _ = child.kill();
    let _ = child.wait();
    result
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
        let p = dir.join("version-test");
        fs::create_dir(&p).unwrap();
        fs::write(p.join("StudioMCP.exe"), "").unwrap();
        assert!(find_in(&dir).is_none());
        fs::write(p.join("RobloxStudioBeta.exe"), "").unwrap();
        assert!(mcp_exe(&find_in(&dir).unwrap()).is_some());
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
