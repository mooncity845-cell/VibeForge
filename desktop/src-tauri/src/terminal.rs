use crate::engine::{self, Result};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    env, fs,
    io::{Read, Write},
    path::PathBuf,
    sync::Mutex,
    thread,
};
use tauri::{Emitter, Manager};

pub struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}
#[derive(Default)]
pub struct Sessions(Mutex<HashMap<String, Session>>);
impl Sessions {
    pub fn active(&self) -> bool {
        !self.0.lock().unwrap().is_empty()
    }
    pub fn close(&self) {
        for (_, mut s) in self.0.lock().unwrap().drain() {
            let _ = s.killer.kill();
        }
    }
}
const NAMES: [&str; 6] = ["codex", "claude", "opencode", "grok", "agy", "powershell"];
fn dirs_for_cli() -> Vec<PathBuf> {
    let mut paths: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    if let Some(home) = dirs::home_dir() {
        for dir in [".local/bin", ".opencode/bin", ".grok/bin", ".claude/bin"] {
            paths.push(home.join(dir))
        }
    }
    if let Some(local) = dirs::data_local_dir() {
        paths.push(local.join("agy/bin"))
    }
    if let Some(roaming) = dirs::data_dir() {
        paths.push(roaming.join("npm"))
    }
    paths
}
fn find_cli(name: &str) -> Option<(PathBuf, Option<PathBuf>)> {
    if !NAMES.contains(&name) {
        return None;
    }
    let dirs = dirs_for_cli();
    let module = match name {
        "codex" => Some("@openai/codex"),
        "claude" => Some("@anthropic-ai/claude-code"),
        "opencode" => Some("opencode-ai"),
        _ => None,
    };
    for d in &dirs {
        let exe = d.join(format!("{name}.exe"));
        if exe.is_file() {
            return Some((exe, None));
        }
        if let Some(m) = module {
            let base = d.join("node_modules").join(m);
            if let Some(meta) = fs::read(base.join("package.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            {
                if let Some(entry) = meta["bin"][name].as_str().or_else(|| meta["bin"].as_str()) {
                    let entry = base.join(entry);
                    if entry.is_file() {
                        if entry.extension().is_some_and(|x| x == "exe") {
                            return Some((entry, None));
                        }
                        if let Some(node) = dirs
                            .iter()
                            .map(|x| x.join("node.exe"))
                            .find(|x| x.is_file())
                        {
                            return Some((node, Some(entry)));
                        }
                    }
                }
            }
        }
    }
    None
}
#[tauri::command]
pub fn detect() -> Value {
    Value::Array(
        NAMES
            .iter()
            .map(|n| json!({"id":n,"installed":find_cli(n).is_some()}))
            .collect(),
    )
}
fn exe() -> Result<String> {
    Ok(env::current_exe()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .to_string())
}
fn q(s: &str) -> String {
    json!(s).to_string()
}
#[tauri::command]
pub fn configure(project: String, agent: String) -> Result<String> {
    let root = engine::project(&project)?;
    let (dir, file, data) = match agent.as_str() {
        "agy" => (
            ".agents",
            "mcp_config.json",
            serde_json::to_string_pretty(
                &json!({"mcpServers":{"vibeforge":{"command":exe()?,"args":["--mcp",project]}}}),
            )
            .unwrap(),
        ),
        "grok" => (
            ".grok",
            "config.toml",
            format!(
                "[mcp_servers.vibeforge]\ncommand = {}\nargs = [\"--mcp\",{}]\n",
                q(&exe()?),
                q(&project)
            ),
        ),
        _ => return Err("Configuration inutile pour ce CLI".into()),
    };
    let folder = root.join(dir);
    if !folder.exists() {
        fs::create_dir(&folder).map_err(|e| e.to_string())?
    }
    if !fs::canonicalize(&folder)
        .map_err(|e| e.to_string())?
        .starts_with(&root)
    {
        return Err("Chemin de configuration hors projet".into());
    }
    let path = folder.join(file);
    if path.exists() {
        if fs::read_to_string(&path).unwrap_or_default() == data {
            return Ok("MCP déjà prêt".into());
        }
        return Err(format!("Configuration existante préservée dans {dir}/{file}. Fusionne la configuration MCP manuellement."));
    }
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    Ok(format!(
        "MCP configuré dans {dir}/{file}. Relance cet agent."
    ))
}
fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.clamp(3, 240),
        cols: cols.clamp(12, 500),
        pixel_width: 0,
        pixel_height: 0,
    }
}
fn err(e: impl ToString) -> String {
    e.to_string()
}
#[tauri::command]
pub fn launch(
    app: tauri::AppHandle,
    sessions: tauri::State<Sessions>,
    project: String,
    agent: String,
    id: String,
    cols: u16,
    rows: u16,
) -> Result<Value> {
    let mut map = sessions.0.lock().unwrap();
    if map.len() >= 4 || map.contains_key(&id) || uuid::Uuid::parse_str(&id).is_err() {
        return Err("Quatre terminaux maximum ou ID invalide".into());
    }
    let (file, script) =
        find_cli(&agent).ok_or("CLI introuvable. Vérifie le PATH puis relance VibeForge.")?;
    engine::project(&project)?;
    let warning = if matches!(agent.as_str(),"agy"|"grok") {
        configure(project.clone(),agent.clone()).err()
    } else {None};
    let mut cmd = CommandBuilder::new(file);
    if let Some(path) = script {
        cmd.arg(path)
    }
    cmd.cwd(&project);
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    let mcp = exe()?;
    let (arguments, environment) = agent_options(&agent,&project,&mcp);
    for arg in arguments {cmd.arg(arg);}
    for (name,value) in environment {cmd.env(name,value);}
    let pair = portable_pty::native_pty_system()
        .openpty(size(cols, rows))
        .map_err(err)?;
    let mut reader = pair.master.try_clone_reader().map_err(err)?;
    let writer = pair.master.take_writer().map_err(err)?;
    let mut child = pair.slave.spawn_command(cmd).map_err(err)?;
    drop(pair.slave);
    map.insert(
        id.clone(),
        Session {
            master: pair.master,
            writer,
            killer: child.clone_killer(),
        },
    );
    drop(map);
    let stream = id.clone();
    let ui = app.clone();
    thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            if ui
                .emit("terminal-output", json!({"id":stream,"data":&buf[..n]}))
                .is_err()
            {
                break;
            }
        }
    });
    thread::spawn(move || {
        let status = child.wait().map(|x| x.exit_code()).ok();
        app.state::<Sessions>().0.lock().unwrap().remove(&id);
        let _ = app.emit("terminal-exit", json!({"id":id,"code":status}));
    });
    Ok(json!({"warning":warning}))
}
#[tauri::command]
pub fn input(sessions: tauri::State<Sessions>, id: String, data: String) -> Result<()> {
    if data.len() > 1024 * 1024 {
        return Err("Collage trop volumineux".into());
    }
    let mut map = sessions.0.lock().unwrap();
    let s = map.get_mut(&id).ok_or("Session terminée")?;
    s.writer
        .write_all(data.as_bytes())
        .and_then(|_| s.writer.flush())
        .map_err(err)
}
#[tauri::command]
pub fn resize(sessions: tauri::State<Sessions>, id: String, cols: u16, rows: u16) -> Result<()> {
    let map = sessions.0.lock().unwrap();
    if let Some(s) = map.get(&id) {
        s.master.resize(size(cols, rows)).map_err(err)?
    }
    Ok(())
}
#[tauri::command]
pub fn kill(sessions: tauri::State<Sessions>, id: String) -> Result<()> {
    if let Some(mut s) = sessions.0.lock().unwrap().remove(&id) {
        let _ = s.killer.kill();
    }
    Ok(())
}
#[cfg(windows)]
pub fn smoke() -> Result<()> {
    let pair = portable_pty::native_pty_system()
        .openpty(size(100, 30))
        .map_err(err)?;
    let mut reader = pair.master.try_clone_reader().map_err(err)?;
    let mut writer = pair.master.take_writer().map_err(err)?;
    // The Windows backend requests the initial cursor position. In the app,
    // xterm.js sends the matching CPR. This independent test has no WebView.
    let handle = thread::spawn(move || {
        let mut out = Vec::new();
        let mut buf = [0u8; 1024];
        let mut answered = false;
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buf[..n]);
            if !answered && out.windows(4).any(|s| s == b"\x1b[6n") {
                answered = true;
                let _ = writer.write_all(b"\x1b[1;1R").and_then(|_| writer.flush());
            }
            if out.len() > 65536 {
                break;
            }
        }
        out
    });
    let mut cmd = CommandBuilder::new("cmd.exe");
    cmd.args(["/d", "/c", "echo", "VF_TERMINAL_OK"]);
    let mut child = pair.slave.spawn_command(cmd).map_err(err)?;
    drop(pair.slave);
    let status = child.wait().map_err(err)?;
    drop(pair.master);
    let output = handle.join().map_err(|_| "Lecture du PTY interrompue")?;
    if !status.success() || !String::from_utf8_lossy(&output).contains("VF_TERMINAL_OK") {
        return Err("ConPTY non fonctionnel".into());
    }
    Ok(())
}

fn agent_options(agent:&str,project:&str,mcp:&str)->(Vec<String>,Vec<(&'static str,String)>) {
    let args = ["--mcp",project];
    let mut env=Vec::new();
    if agent!="powershell" {env.push(("VIBEFORGE_CONTEXT_URI",crate::context::URI.to_owned()));}
    let flags=match agent {
        "codex" => vec![
            "-c".into(),format!("mcp_servers.vibeforge.command={}",q(mcp)),
            "-c".into(),format!("mcp_servers.vibeforge.args={}",json!(args)),
            "-c".into(),"mcp_servers.vibeforge.tool_timeout_sec=210".into(),
        ],
        "claude"=>vec!["--append-system-prompt".into(),crate::context::ROLE.into(),
            "--mcp-config".into(),json!({"mcpServers":{"vibeforge":{"command":mcp,"args":args}}}).to_string()],
        "opencode"=>{
            env.push(("OPENCODE_CONFIG_CONTENT",json!({"mcp":{"servers":{"vibeforge":{"type":"local","command":[mcp,"--mcp",project],"protocol":"legacy","codemode":false}}}}).to_string()));
            vec![]
        }
        "powershell"=>vec!["-NoLogo".into()],
        _=>vec![]
    };
    (flags,env)
}
#[test]
fn cli_arguments_bind_one_root_and_leave_powershell_alone(){
    for name in ["codex","claude","opencode"]{
        let (args,env)=agent_options(name,"C:/Jeux/Île 1","C:/Apps/vibeforge.exe");
        let text=format!("{args:?}{env:?}");
        assert!(text.contains("--mcp") && text.contains("Île 1") && text.contains("vibeforge.exe"));
        assert!(!text.contains("API_KEY"));
    }
    assert!(agent_options("powershell","x","y").1.is_empty());
}
#[test]
fn agent_files_are_isolated_and_never_overwritten(){
    for agent in ["grok","agy"] {
        let path=std::env::temp_dir().join(format!("vf-agent-{}",uuid::Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        let launch=||configure(path.to_string_lossy().to_string(),agent.to_owned());
        launch().unwrap();
        launch().unwrap();
        let file=path.join(if agent=="grok"{".grok/config.toml"}else{".agents/mcp_config.json"});
        assert!(fs::read_to_string(&file).unwrap().contains("--mcp"));
        fs::write(&file,"existing").unwrap();
        assert!(launch().is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(),"existing");
        fs::remove_dir_all(&path).unwrap();
    }
}
