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

fn valid_name(name: &str) -> bool {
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
fn handshake(input: impl Read, mut out: impl Write) -> Result<usize> {
    let mut r = BufReader::new(input.take(2 * 1024 * 1024));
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
        Err("Aucun outil annoncé par Studio MCP.".into())
    } else {
        Ok(count)
    }
}
pub fn probe() -> Result<usize> {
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
                let _ = tx.send(handshake(input, out));
            })
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(Duration::from_secs(6))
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
