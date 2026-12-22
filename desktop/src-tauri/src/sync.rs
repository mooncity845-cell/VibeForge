use crate::engine::Result;
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    fs,
    io::{Read, Write},
    net::TcpStream,
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Response, Server};
use uuid::Uuid;
const PORT: u16 = 49173;
fn key() -> String {
    Uuid::new_v4().simple().to_string()
}
fn config() -> Result<PathBuf> {
    let dir = dirs::data_local_dir()
        .ok_or("Profil introuvable")?
        .join("VibeForge2");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}
fn credentials() -> Result<Vec<String>> {
    let file = config()?.join("sync.keys");
    if !file.exists() {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .map_err(|e| e.to_string())?;
        write!(f, "{}\n{}\n{}", key(), key(), key()).map_err(|e| e.to_string())?;
    }
    let keys = fs::read_to_string(file)
        .map_err(|e| e.to_string())?
        .lines()
        .map(String::from)
        .collect::<Vec<_>>();
    if keys.len() != 3
        || keys
            .iter()
            .any(|k| k.len() != 32 || !k.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        return Err("Clés de synchronisation invalides".into());
    }
    Ok(keys)
}
pub fn profile_keys() -> Result<(String, String)> {
    use sha2::{Digest, Sha256};
    let keys = credentials()?;
    let derive = |s: &str| {
        Sha256::digest(format!("VibeForge/profile/v1/{s}").as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    Ok((derive(&keys[0]), derive(&keys[1])))
}
// Use separate discovery credentials. Do not send the plugin key or scene name
// to a process that happens to be listening while VibeForge is closed.
fn discovery(secret: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(format!("VibeForge/discovery/v1/{secret}"))
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn terminal_only() -> bool {
    config().is_ok_and(|p| p.join("terminal-only").is_file())
}
pub fn companion(enable: bool) -> Result<String> {
    let marker = config()?.join("terminal-only");
    if enable {
        if marker.exists() {
            fs::remove_file(&marker).map_err(|e| e.to_string())?;
        }
        return install();
    }
    let file = dirs::data_local_dir()
        .ok_or("Profil introuvable")?
        .join("Roblox/Plugins/VibeForgeSyncV2.rbxmx");
    if file.exists() {
        let old = fs::read_to_string(&file).map_err(|e| e.to_string())?;
        if !old.contains("-- VibeForge Sync 2 managed plugin") {
            return Err("Le plugin local personnalisé a été conservé.".into());
        }
        fs::copy(&file, config()?.join("previous-plugin.bak")).map_err(|e| e.to_string())?;
        fs::remove_file(file).map_err(|_| "Ferme Studio avant de désactiver le plugin.")?;
    }
    fs::write(marker, "1").map_err(|e| e.to_string())?;
    Ok("Terminal seul".into())
}
pub fn plugin_installed() -> bool {
    dirs::data_local_dir().is_some_and(|p| {
        let path=p.join("Roblox/Plugins/VibeForgeSyncV2.rbxmx");
        path.symlink_metadata().is_ok_and(|m|m.is_file() && m.len()<2_000_000)
            && fs::read_to_string(path).is_ok_and(|s|s.contains("-- VibeForge Sync 2 managed plugin") && !s.contains("__VF_CLIENT__"))
    })
}
pub fn install() -> Result<String> {
    if terminal_only() {
        return Ok("Terminal seul".into());
    }
    let (ticket, proof) = profile_keys()?;
    let keys = credentials()?;
    let dir = dirs::data_local_dir()
        .ok_or("Profil introuvable")?
        .join("Roblox")
        .join("Plugins");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join("VibeForgeSyncV2.rbxmx");
    let contents = include_str!("../../studio/Sync.rbxmx")
        .replace("__VF_PROFILE__", &ticket)
        .replace("__VF_PROFILE_PROOF__", &proof)
        .replace("__VF_PROBE__", &discovery(&keys[0]))
        .replace("__VF_PROBE_REPLY__", &discovery(&keys[1]))
        .replace("__VF_CLIENT__", &keys[0])
        .replace("__VF_SERVER__", &keys[1]);
    if target.exists() {
        let old = fs::read_to_string(&target).map_err(|e| e.to_string())?;
        if old == contents {
            return Ok("Installé".into());
        }
        if !old.contains("-- VibeForge Sync 2 managed plugin") {
            return Err("Fichier local non géré, conservé par précaution.".into());
        }
        fs::copy(&target, config()?.join("previous-plugin.bak")).map_err(|e| e.to_string())?;
    }
    let tmp = dir.join(format!(".vibeforge-{}.tmp", Uuid::new_v4()));
    if let Err(e) = fs::write(&tmp, contents).and_then(|_| fs::rename(&tmp, &target)) {
        let _ = fs::remove_file(tmp);
        return Err(format!("Plugin conservé. Ferme Studio puis réessaie. {e}"));
    }
    Ok("Installé · relance Studio".into())
}
struct Job {
    data: Value,
    reply: mpsc::Sender<Result<Value>>,
    time: Instant,
}
struct Window {
    name: String,
    first: Instant,
    last: Instant,
}
const TIMEOUT: Duration = Duration::from_secs(5);
#[derive(Default)]
struct State {
    windows: std::collections::BTreeMap<String, Window>,
    selected: String,

    local_job: Option<(Value, mpsc::Sender<Value>)>,
    reviews: std::collections::BTreeMap<std::path::PathBuf, Value>,
    pending: Option<Pending>,
    autonomous: bool,
    grants: Vec<String>,
    project: Option<PathBuf>,
    live: String,
    executing: usize,
    trusted: Option<(String, u64)>,
    auto_count: u64,
    stopped: bool,
    epoch: u64,
    seen: Option<Instant>,
    id: String,
    studio: String,
    writes: bool,
    protocol: u64,
    pins: u64,
    jobs: VecDeque<Job>,
    busy: Option<Job>,
}
// This preference is set by the desktop UI, never by an MCP request.
// Studio window IDs are independent of the VibeForge plugin session.
fn native_window(details: &Value) -> Option<&str> {
    if details["action"] != "native"
        || !matches!(
            details["title"].as_str()?,
            "search_game_tree"
                | "inspect_instance"
                | "script_read"
                | "script_search"
                | "script_grep"
                | "get_studio_state"
                | "start_stop_play"
                | "get_console_output"
                | "screen_capture"
                | "character_navigation"
                | "user_keyboard_input"
                | "user_mouse_input"
                | "search_asset"
                | "wait_job_finished"
                | "insert_asset"
                | "playtest"
        )
    {
        return None;
    }
    let id = details["args"]["studio_id"].as_str()?;
    (!id.trim().is_empty()
        && id.len() <= 256
        && !id.chars().any(char::is_control)
        && details["target"] == id)
        .then_some(id)
}
impl State {
    // Only the desktop can set this mutually exclusive preference.
    fn studio_all(&self) -> bool {
        self.autonomous && !self.stopped && self.grants.len()==1 && self.grants[0]=="studio_all"
    }
    fn selected_action(&self, d:&Value)->bool {
        if self.studio_all() {
            return match d["action"].as_str(){
                Some("studio")=>true, // exact write whitelist is enforced by permitted and enqueue
                Some("native")=>matches!(d["title"].as_str(),Some("studio_output"|"list_roblox_studios")) || native_window(d).is_some(),
                _=>false,
            }
        }
        if d["title"]=="playtest" && !self.grants.iter().any(|g|g=="logs") { return false; }
        let group = match (d["action"].as_str(),d["title"].as_str()) {
            (Some("studio"),Some("create_parts"|"create_animation"|"create_vfx"|"create_ui"|"create_sound"|"create_road"|"create_building"))=>"build",
            (Some("studio"),Some("create_script"|"sync_script"))=>"scripts",
            (Some("studio"),Some("edit_selection"))=>"selection",
            (Some("native"),Some("studio_output"|"get_console_output"))=>"logs",
            (Some("native"),Some("list_roblox_studios"|"get_studio_state"|"start_stop_play"|"character_navigation"|"user_keyboard_input"|"user_mouse_input"|"playtest"|"screen_capture"))=>"tests",
            _=>return false,
        };
        self.grants.iter().any(|g|g==group)
    }
    fn permitted(&self, d: &Value) -> bool {
        if !self.autonomous || self.stopped || !self.selected_action(d) {
            return false;
        }
        match (d["action"].as_str(), d["title"].as_str()) {
            (
                Some("studio"),
                Some(
                    "create_parts" | "create_animation" | "create_vfx" | "create_ui"
                    | "create_sound" | "create_script" | "sync_script" | "edit_selection"
                    | "create_road" | "create_building" | "link_assets" | "place_import",
                ),
            ) => self.connected() && self.writes && d["target"] == self.studio,
            (Some("native"), Some("studio_output")) => {
                self.connected() && d["target"] == self.studio
            }
            (Some("native"), Some("list_roblox_studios")) => true,
            (Some("native"), _) => native_window(d).is_some_and(|id| {
                if self.studio_all() {
                    return self.project.is_some()
                        && (!d["outputScene"].is_string() || (self.connected() && d["outputScene"]==self.studio));
                }
                self.trusted.as_ref().is_some_and(|(target, generation)| {
                    id == target
                        && *generation == crate::setup::terminal_generation()
                        && (!d["outputScene"].is_string()
                            || (self.connected() && d["outputScene"] == self.studio))
                })
            }),
            _ => false,
        }
    }
    fn set_autonomy(&mut self, enable: bool) {
        if !enable || self.autonomous != enable {
            self.trusted = None;
            if self.autonomous && !enable {
                self.jobs.clear();
                self.epoch = self.epoch.wrapping_add(1);
            }
        }
        self.autonomous = enable;
    }
    fn connected(&self) -> bool {
        self.seen.is_some_and(|t| t.elapsed() < TIMEOUT)
    }
    fn status(&self) -> Value {
        let windows = self
            .windows
            .iter()
            .filter(|(_, w)| w.last.elapsed() < TIMEOUT)
            .map(|(id, w)| json!({"id":id,"name":w.name,"selected":id==&self.selected}))
            .collect::<Vec<_>>();
        json!({"studioAll":self.studio_all(),"grants":self.grants,"trustedWindow":self.trusted.as_ref().filter(|(_,g)|*g==crate::setup::terminal_generation()).map(|(id,_)|id),
             "liveSync":if self.connected() && self.writes && !self.live.is_empty(){self.live.as_str()}else{"off"},
             "autonomous":self.autonomous,"autoCount":self.auto_count,"running":true,"connected":self.connected(),"writes":self.writes&&self.connected(),"studio":self.studio,"session":self.id,"windows":windows,"protocol":if self.connected(){self.protocol}else{0},"pinned":if self.connected(){self.pins}else{0}})
    }
    fn clear(&mut self) {
        self.live.clear();
        self.trusted = None;
        self.epoch = self.epoch.wrapping_add(1);
        self.jobs.clear();
        self.busy = None;
        self.seen = None;
        self.writes = false;
        self.id.clear();
        self.studio.clear();
        self.selected.clear();
        if self.pending.as_ref().is_some_and(|p| {
            p.details["action"] == "studio"
                || p.details["title"] == "studio_output"
                || p.details["outputScene"].is_string()
        }) {
            self.pending = None;
        }
    }
    fn select(&mut self, window: &str) -> Result<()> {
        if self.stopped
            || !self
                .windows
                .get(window)
                .is_some_and(|w| w.last.elapsed() < TIMEOUT)
        {
            return Err("Cette scène a été fermée.".into());
        }
        if self.selected == window {
            return Ok(());
        }
        if self.connected()
            && (self.busy.is_some() || !self.jobs.is_empty() || self.pending.is_some())
        {
            return Err("Termine la demande en cours avant de changer de scène.".into());
        }
        self.clear();
        self.selected = window.into();
        Ok(())
    }
    fn leave(&mut self, data: Value) -> Result<Value> {
        let id = data["window"].as_str().ok_or("Fenêtre absente")?;
        if self.selected == id {
            if data["id"] != self.id {
                return Err("Session expirée".into());
            }
            self.clear();
        }
        self.windows.remove(id);
        Ok(json!({}))
    }
    fn poll(&mut self, mut data: Value) -> Result<Value> {
        if self.stopped {
            return Err("Serveur arrêté".into());
        }
        let Some(window) = data.get("window").cloned() else {
            // Previous plugin revisions only initiate a manual connection.
            if !self.selected.is_empty() && self.connected() {
                return Err("Une scène est déjà connectée".into());
            }
            return self.dispatch(data);
        };
        let id = window
            .as_str()
            .filter(|s| Uuid::parse_str(s).is_ok())
            .ok_or("Fenêtre invalide")?;
        let label = data["studio"]
            .as_str()
            .unwrap_or("Studio")
            .chars()
            .filter(|c| !c.is_control())
            .take(100)
            .collect::<String>();
        self.windows.retain(|_, w| w.last.elapsed() < TIMEOUT);
        if !self.selected.is_empty() && !self.windows.contains_key(&self.selected) {
            self.clear()
        }
        if self.windows.len() >= 16 && !self.windows.contains_key(id) {
            return Err("Trop de scènes ouvertes".into());
        }
        let now = Instant::now();
        let entry = self
            .windows
            .entry(id.to_string())
            .or_insert_with(|| Window {
                name: label.clone(),
                first: now,
                last: now,
            });
        entry.name = label.clone();
        entry.last = now;
        let settled = entry.first.elapsed() >= Duration::from_millis(850);
        if self.selected.is_empty() && !self.connected() && self.windows.len() == 1 && settled {
            self.select(id)?;
        }
        if self.selected != id {
            return Ok(json!({"waiting":true,"multiple":self.windows.len()>1 || self.connected()}));
        }
        // Never carry permissions, diagnostics or pending jobs across a new link.
        let fresh = !self.connected() || self.id != data["id"] || self.studio != label;
        if fresh {
            self.clear();
            self.selected = id.to_string();
            self.id = key();
            self.seen = Some(now);
            // From v5 the plugin explicitly reports Edit mode on every heartbeat.
            // Legacy sessions still require their own per-window write switch.
            if data["protocol"].as_u64().unwrap_or(0)<5 { data["writes"] = json!(false); }
        }
        data["id"] = json!(self.id);
        data["studio"] = json!(label);
        let mut reply = self.dispatch(data)?;
        reply["session"] = json!(self.id);
        reply["studioAll"]=json!(self.studio_all());
        reply["autonomous"]=json!(self.autonomous);
        reply["liveSync"] = if self.writes && !self.live.is_empty() {json!(self.live)} else {json!("off")};
        Ok(reply)
    }
    fn dispatch(&mut self, data: Value) -> Result<Value> {
        let id = data["id"]
            .as_str()
            .filter(|x| !x.is_empty() && x.len() < 100)
            .ok_or("Session invalide")?;
        if self.connected() && self.id != id {
            return Err("Un autre Studio est connecté".into());
        }
        if !self.connected() {
            self.clear()
        }
        self.id = id.into();
        self.seen = Some(Instant::now());
        if self.studio != data["studio"].as_str().unwrap_or("Studio")
            || (self.writes && data["writes"] != true)
        {
            self.epoch = self.epoch.wrapping_add(1);
            self.jobs.clear();
            if self
                .pending
                .as_ref()
                .is_some_and(|p| p.details["action"] == "studio")
            {
                self.pending = None
            }
        }
        self.studio = data["studio"]
            .as_str()
            .unwrap_or("Studio")
            .chars()
            .take(100)
            .collect();
        self.writes = data["writes"] == true;
        if !self.writes {self.live.clear();}
        self.protocol = data["protocol"].as_u64().unwrap_or_default();
        self.pins = data["pins"].as_u64().unwrap_or_default().min(24);
        if self
            .busy
            .as_ref()
            .is_some_and(|j| j.time.elapsed().as_secs() >= 15)
        {
            self.busy = None
        }
        if self.busy.is_none() {
            while let Some(j) = self.jobs.pop_front() {
                if j.time.elapsed().as_secs() >= 14 {
                    continue;
                }
                if !self.writes && !read_only(j.data["action"].as_str().unwrap_or("")) {
                    let _ = j.reply.send(Err("Édition indisponible".into()));
                    continue;
                }
                let data = j.data.clone();
                self.busy = Some(j);
                return Ok(json!({"job":data}));
            }
        }
        Ok(json!({}))
    }
    fn finish(&mut self, data: Value) -> Result<Value> {
        if data["studioId"] != self.id
            || !self
                .busy
                .as_ref()
                .is_some_and(|j| j.data["id"] == data["id"])
        {
            return Err("Résultat hors session".into());
        }
        let j = self.busy.take().unwrap();
        let _ = j.reply.send(if data["ok"] == true {
            Ok(data["result"].clone())
        } else {
            Err(data["error"].as_str().unwrap_or("Erreur Studio").into())
        });
        Ok(json!({"ok":true}))
    }
}
fn read_only(action: &str) -> bool {
    matches!(
        action,
        "inspect_scene"
            | "audit_scene"
            | "studio_quality"
            | "survey_scene"
            | "studio_status"
            | "studio_output"
            | "scene_context"
            | "search_scene"
            | "inspect_objects"
            | "preview_selection"
    )
}
struct Pending {
    id: String,
    details: Value,
    answer: mpsc::Sender<bool>,
    start: Instant,
}
fn approve(state: &Mutex<State>, mut details: Value) -> Result<()> {
    let (answer, rx) = mpsc::channel();
    let id = key();
    {
        let mut st = state.lock().unwrap();
        if st.stopped {
            return Err("Serveur arrêté.".into());
        }
        if st.pending.is_some() {
            return Err("Une confirmation est déjà en attente dans VibeForge.".into());
        }
        if st.permitted(&details) {
            st.auto_count = st.auto_count.saturating_add(1);
            return Ok(());
        }
        if st.autonomous && st.selected_action(&details) && native_window(&details).is_some() {
            details["remember"] = json!(true);
            details["generation"] = json!(crate::setup::terminal_generation());
        }
        st.pending = Some(Pending {
            id: id.clone(),
            details,
            answer,
            start: Instant::now(),
        });
    }
    let accepted = rx.recv_timeout(Duration::from_secs(90));
    let mut st = state.lock().unwrap();
    if st.pending.as_ref().is_some_and(|p| p.id == id) {
        st.pending = None
    }
    if st.stopped || accepted != Ok(true) {
        return Err("Demande refusée ou expirée.".into());
    }
    Ok(())
}
fn decide(state: &Mutex<State>, id: &str, allow: bool) -> Result<()> {
    resolve(state, id, allow, false)
}
fn resolve(state: &Mutex<State>, id: &str, allow: bool, remember: bool) -> Result<()> {
    let mut st = state.lock().unwrap();
    if !st
        .pending
        .as_ref()
        .is_some_and(|p| p.id == id && p.start.elapsed() < Duration::from_secs(90))
    {
        return Err("Demande expirée.".into());
    }
    let pending = st.pending.take().unwrap();
    let trusted = if remember && allow && st.autonomous && pending.details["remember"] == true {
        let target = native_window(&pending.details).ok_or("Scène invalide")?;
        let generation = crate::setup::terminal_generation();
        if pending.details["generation"] != generation {
            return Err("Le terminal a changé.".into());
        }
        Some((target.to_owned(), generation))
    } else {
        None
    };
    pending
        .answer
        .send(allow)
        .map_err(|_| "Demande expirée.".to_string())?;
    if trusted.is_some() {
        st.trusted = trusted;
    }
    Ok(())
}
// Bind a console grant to one plugin connection, independently of native Studio IDs.
fn output_target(state: &Mutex<State>, session: &Value) -> Result<(u64, String)> {
    let st = state.lock().unwrap();
    if !st.connected() || session != &json!(st.id) {
        return Err("Session VibeForge différente ou déconnectée. Relis studio_status.".into());
    }
    Ok((st.epoch, st.studio.clone()))
}
fn confirmed(state: &Mutex<State>, name: &str, mut args: Value) -> Result<Value> {
    if name=="survey_scene" || (name=="create_parts" && ["origin","key","yaw"].iter().any(|k| args.get(*k).is_some())) {
        let st=state.lock().unwrap();
        if !st.connected() || st.protocol<5 {return Err("Enregistre ta scène et relance Studio pour charger le plugin actualisé.".into())}
    }
    if matches!(name,"place_import"|"link_assets"|"studio_quality"){
        let st=state.lock().unwrap();
        if !st.connected() || st.protocol<4 {return Err("Enregistre la scène et relance Studio pour activer le plugin actualisé.".into())}
        if name!="studio_quality" && args["session"]!=st.id {return Err("La scène a changé. Relis studio_status.".into())}
    }
    if name == "preview_selection" {
        return Err("Aperçu réservé à VibeForge".into());
    }
    if matches!(
        name,
        "scene_context" | "search_scene" | "inspect_objects" | "edit_selection"
    ) {
        let st = state.lock().unwrap();
        if !st.connected() {
            return Err("Ouvre la scène dans Studio.".into());
        }
        if st.protocol < 3 {
            return Err("Relance Studio pour charger le nouveau plugin VibeForge.".into());
        }
    }
    if matches!(name, "check_luau" | "preview_model") {
        let id = key();
        let (tx, rx) = mpsc::channel();
        {
            let mut s = state.lock().unwrap();
            if s.local_job.is_some() || s.stopped {
                return Err("Analyse locale indisponible".into());
            }
            s.local_job = Some((json!({"id":id,"kind":name,"params":args}), tx));
        }
        let reply = rx.recv_timeout(Duration::from_secs(30));
        let mut s = state.lock().unwrap();
        if s.local_job.as_ref().is_some_and(|(v, _)| v["id"] == id) {
            s.local_job = None
        }
        let response = reply.map_err(|_| "Analyse locale expirée")?;
        if let Some(e) = response["error"].as_str() {
            return Err(e.into());
        }
        return Ok(response);
    }
    if name == "review_checklist" {
        let root = crate::engine::project(args["project"].as_str().ok_or("Projet requis")?)?;
        let guard = state.lock().unwrap();
        let r = guard.reviews.get(&root);
        return Ok(
            json!({"checks":r.and_then(|v|v.get("checks")),"previous":r.and_then(|v|v.get("reports"))}),
        );
    }
    if name == "studio_output" {
        let after = args
            .get("after")
            .map_or(Some(0), Value::as_u64)
            .ok_or("Curseur invalide")?;
        let (epoch, target) = output_target(state, &args["session"])?;
        approve(
            state,
            json!({"action":"native","title":"studio_output","target":target,"args":{"after":after}}),
        )?;
        return enqueue(state, name, json!({"after":after}), Some(epoch));
    }
    if name == "studio_native" {
        let tool = args["tool"].as_str().ok_or("Outil absent")?;
        let hook = if tool == "playtest" {
            args["arguments"]
                .get("outputSession")
                .map(|id| output_target(state, id))
                .transpose()?
        } else {
            None
        };
        if tool != "discover" {
            let target = args["arguments"]["studio_id"]
                .as_str()
                .unwrap_or("Studio local");
            approve(
                state,
                json!({"action":"native","title":tool,"target":target,"args":args["arguments"],"outputScene":hook.as_ref().map(|(_,s)|s)}),
            )?;
        }
        if tool == "playtest" {
            let path = crate::engine::project(args["project"].as_str().ok_or("Projet requis")?)?;
            let baseline = if let Some((epoch, _)) = hook {
                let v = enqueue(state, "studio_output", json!({"mark":true}), Some(epoch))?;
                Some((
                    epoch,
                    v["cursor"]
                        .as_u64()
                        .ok_or("Actualise le plugin VibeForge")?,
                ))
            } else {
                None
            };
            let mut result = crate::setup::native(Some(args));
            if let (Ok(r), Some((epoch, after))) = (&mut result, baseline) {
                let events = enqueue(state, "studio_output", json!({"after":after}), Some(epoch));
                crate::lab::merge_output(r, events);
            }
            let mut st = state.lock().unwrap();
            let board = st.reviews.entry(path).or_insert(json!({}));
            let report = match &result {
                Ok(r) => r["structuredContent"].clone(),
                Err(e) => json!({"verdict":"INCONCLUSIVE","error":e}),
            };
            let reports = board
                .as_object_mut()
                .unwrap()
                .entry("reports")
                .or_insert(json!([]))
                .as_array_mut()
                .unwrap();
            reports.insert(0, report);
            reports.truncate(3);
            board["images"] = json!(result
                .as_ref()
                .ok()
                .and_then(|v| v["content"].as_array())
                .map(|a| a.iter().skip(1).collect::<Vec<_>>())
                .unwrap_or_default());
            return result;
        }
        return crate::setup::native(Some(args));
    }
    if matches!(name, "roblox_read" | "roblox_upload") {
        return crate::cloud::run(name, &args, |details| approve(state, details));
    }
    if !read_only(name) {
        let (id, scene, epoch, direct) = {
            let st = state.lock().unwrap();
            if !st.connected() || !st.writes {
                return Err("Ouvre ta scène en mode édition. Si l’ancien plugin est encore chargé, relance Studio.".into());
            }
            (st.id.clone(), st.studio.clone(), st.epoch, st.studio_all() && st.protocol>=5)
        };
        if (name=="sync_script" || (name=="create_script" && args.get("session").is_some())) && args["session"]!=id {return Err("La scène a changé.".into())}
        if matches!(name,"edit_selection"|"link_assets") {
            if !args.is_object() {return Err("Objet attendu".into())}
            if name=="link_assets" && args.get("targetId").is_some() && !direct {
                return Err("Épingle la cible dans Studio ou active le mode complet.".into())
            }
            // Never accept the permission bit supplied by an agent.
            args["_direct"]=json!(direct);
        }
        // In full mode the plugin prepares and rechecks the exact same handles in one undo recording.
        if name=="edit_selection" && args["session"]!=id {return Err("Relis la scène actuelle.".into())}
        let (display, payload) = if name == "edit_selection" && !direct {
            let preview = enqueue(state, "preview_selection", args, Some(epoch))?;
            let token = preview["token"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("Aperçu expiré")?;
            if !preview["changes"]
                .as_array()
                .is_some_and(|v| (1..=24).contains(&v.len()))
            {
                return Err("Aperçu incomplet".into());
            }
            (
                json!({"changes":preview["changes"]}),
                json!({"token":token}),
            )
        } else {
            (args.clone(), args)
        };
        approve(
            state,
            json!({"action":"studio","title":name,"target":scene,"args":display}),
        )?;
        let st = state.lock().unwrap();
        if st.id != id || st.studio != scene || st.epoch != epoch {
            return Err("La scène a changé.".into());
        }
        drop(st);
        return enqueue(state, name, payload, Some(epoch));
    }
    enqueue(state, name, args, None)
}

fn enqueue(state: &Mutex<State>, name: &str, args: Value, epoch: Option<u64>) -> Result<Value> {
    let (tx, rx) = mpsc::channel();
    {
        let mut st = state.lock().unwrap();
        if st.stopped || epoch.is_some_and(|v| v != st.epoch) {
            return Err("Session terminée.".into());
        }
        if name == "studio_status" {
            return Ok(st.status());
        }
        if !st.connected() {
            return Err("Connecte le plugin dans Studio".into());
        }
        if !read_only(name) && !st.writes {
            return Err("Reviens en mode édition dans Studio".into());
        }
        if !matches!(
            name,
            "create_parts"
                | "create_animation"
                | "create_vfx"
                | "create_ui"
                | "create_sound"
                | "place_import"
                | "link_assets"
                | "studio_quality"
                | "survey_scene"
                | "create_script"
                | "sync_script"
                | "scene_context"
                | "search_scene"
                | "inspect_objects"
                | "preview_selection"
                | "edit_selection"
                | "inspect_scene"
                | "audit_scene"
                | "studio_output"
                | "create_road"
                | "create_building"
        ) {
            return Err("Outil inconnu".into());
        }
        if st.jobs.len() >= 8 {
            return Err("Studio occupé".into());
        }
        st.jobs.push_back(Job {
            time: Instant::now(),
            reply: tx,
            data: json!({"id":key(),"action":name,"args":args}),
        });
    }
    rx.recv_timeout(Duration::from_secs(15))
        .map_err(|_| "Pas de confirmation. Vérifie la scène avant de réessayer.".to_string())?
}
struct Running {
    stop: Arc<std::sync::atomic::AtomicBool>,
    worker: thread::JoinHandle<()>,
    state: Arc<Mutex<State>>,
}
#[derive(Default)]
pub struct Bridge(Mutex<Option<Running>>);
impl Bridge {
    pub fn local_result(&self, response: Value) -> Result<Value> {
        let guard = self.0.lock().unwrap();
        let mut st = guard
            .as_ref()
            .ok_or("Serveur arrêté")?
            .state
            .lock()
            .unwrap();
        if st
            .local_job
            .as_ref()
            .is_some_and(|(v, _)| v["id"] == response["id"])
        {
            let (_, tx) = st.local_job.take().unwrap();
            let _ = tx.send(response["result"].clone());
            return Ok(json!({}));
        }
        Err("Analyse expirée".into())
    }
    pub fn review(&self, project: &str, checks: Option<Value>) -> Result<Value> {
        let path = crate::engine::project(project)?;
        let guard = self.0.lock().unwrap();
        let mut st = guard
            .as_ref()
            .ok_or("Active le serveur pour consulter les tests.")?
            .state
            .lock()
            .unwrap();
        let board = st.reviews.entry(path).or_insert(json!({}));
        if let Some(items) = checks {
            if !items.as_array().is_some_and(|a| {
                a.len() <= 40
                    && a.iter().all(|i| {
                        i["text"].as_str().is_some_and(|s| s.chars().count() <= 240)
                            && i["done"].is_boolean()
                            && i.to_string().len() < 2000
                    })
            }) {
                return Err("40 critères de 240 caractères au maximum".into());
            }
            board["checks"] = items;
        }
        Ok(board.clone())
    }
    pub fn workspace(&self, project: &str, session: &str, live: &str) -> Result<()> {
        let path=if project.is_empty(){None}else{Some(crate::engine::project(project)?)};
        let guard=self.0.lock().unwrap();
        let Some(r)=guard.as_ref() else {return Ok(())};
        let mut st=r.state.lock().unwrap();
        if path!=st.project {
            if st.executing!=0 || st.pending.is_some() || st.busy.is_some() || !st.jobs.is_empty(){
                return Err("Termine la demande Studio avant de changer de projet.".into());
            }
            st.project=path;
            st.trusted=None;
            st.epoch=st.epoch.wrapping_add(1);
        }
        st.live=if st.connected() && st.writes && st.id==session && st.project.is_some()
            && matches!(live,"watching"|"synced"|"error") {live.to_owned()}else{String::new()};
        Ok(())
    }
    pub fn autonomy(&self, enabled: bool, grants: Vec<String>) -> Result<()> {
        let guard = self.0.lock().unwrap();
        let Some(r) = guard.as_ref() else {
            return Ok(());
        };
        let mut st = r.state.lock().unwrap();
        if enabled && st.pending.is_some() {
            return Err("Réponds d’abord à la demande en cours.".into());
        }
        let allowed = ["build","scripts","selection","logs","tests"];
        let full = enabled && grants.len()==1 && grants[0]=="studio_all";
        if !full && (grants.iter().any(|k|!allowed.contains(&k.as_str())) || (enabled && grants.is_empty())){
            return Err("Sélectionne les actions autorisées.".into())
        }
        if st.grants!=grants {st.set_autonomy(false);}
        st.grants=if enabled {grants}else{vec![]};
        st.set_autonomy(enabled);
        Ok(())
    }
    pub fn trust_window(&self, id: &str) -> Result<()> {
        let guard = self.0.lock().unwrap();
        let r = guard.as_ref().ok_or("Serveur arrêté.")?;
        resolve(&r.state, id, true, true)
    }
    pub fn answer(&self, id: &str, allow: bool) -> Result<()> {
        let guard = self.0.lock().unwrap();
        let r = guard.as_ref().ok_or("Serveur arrêté.")?;
        decide(&r.state, id, allow)
    }
    pub fn status(&self) -> Value {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map(|r| {
                let st = r.state.lock().unwrap();
                let mut value = st.status();
                value["terminal"] = crate::setup::terminal_status();
                if let Some((job, _)) = &st.local_job {
                    value["analysis"] = job.clone()
                }
                if let Some(p) = &st.pending {
                    value["pending"] = json!({"id":p.id,"details":p.details})
                }
                value
            })
            .unwrap_or_else(|| json!({"running":false,"connected":false,"writes":false}))
    }
    pub fn choose(&self, window: &str) -> Result<Value> {
        let guard = self.0.lock().unwrap();
        let mut st = guard
            .as_ref()
            .ok_or("Connexion suspendue")?
            .state
            .lock()
            .unwrap();
        st.select(window)?;
        Ok(st.status())
    }
    pub fn toggle(&self, on: bool) -> Result<()> {
        self.change(on, false).map(|_| ())
    }
    pub fn pause_for_update(&self) -> Result<bool> {
        self.change(false, true)
    }
    fn change(&self, on: bool, if_idle: bool) -> Result<bool> {
        use std::sync::atomic::{AtomicBool, Ordering};
        let mut current = self.0.lock().unwrap();
        if !on {
            if let Some(r) = current.as_ref() {
                {
                    let mut st = r.state.lock().unwrap();
                    if if_idle
                        && (st.busy.is_some()
                            || !st.jobs.is_empty()
                            || st.local_job.is_some()
                            || st.pending.is_some())
                    {
                        return Err("Termine la demande Studio avant de redémarrer.".into());
                    }
                    if if_idle && crate::setup::terminal_status()["busy"] == true {
                        return Err("Attends la fin de la commande Studio.".into());
                    }
                    crate::setup::pause_native(true);
                    r.stop.store(true, Ordering::Release);
                    st.clear();
                    st.stopped = true;
                    st.local_job = None;
                    st.pending = None;
                }
                let _ = current.take().unwrap().worker.join();
                return Ok(true);
            }
            crate::setup::pause_native(true);
            return Ok(false);
        }
        if current.is_some() {
            return Ok(true);
        }
        let direct = terminal_only();
        let keys = Arc::new(credentials()?);
        let probe = discovery(&keys[0]);
        let proof = discovery(&keys[1]);
        let server = Server::http(("127.0.0.1", PORT))
            .map_err(|e| format!("Port {PORT} indisponible : {e}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(State::default()));
        let flag = stop.clone();
        let shared = state.clone();
        let worker = thread::spawn(move || {
            while !flag.load(Ordering::Acquire) {
                let Ok(Some(mut req)) = server.recv_timeout(Duration::from_millis(150)) else {
                    continue;
                };
                let probing = req.url() == "/ready";
                let plugin = matches!(req.url(), "/ready" | "/poll" | "/result" | "/leave");
                let expected = if probing {
                    &probe
                } else if plugin {
                    &keys[0]
                } else {
                    &keys[2]
                };
                if (direct && plugin)
                    || req.method() != &Method::Post
                    || (!plugin && req.url() != "/tool")
                    || req.headers().iter().any(|h| h.field.equiv("Origin"))
                    || !req
                        .headers()
                        .iter()
                        .any(|h| h.field.equiv("X-VibeForge-Token") && h.value.as_str() == expected)
                    || req.body_length().unwrap_or(1_000_000) > 512000
                {
                    let _ = req.respond(Response::empty(403));
                    continue;
                }
                if probing {
                    let _ = req.respond(Response::from_string(proof.clone()));
                    continue;
                }
                let st = shared.clone();
                let keys = keys.clone();
                let off = flag.clone();
                thread::spawn(move || {
                    let mut buf = Vec::new();
                    let _ = req.as_reader().take(512001).read_to_end(&mut buf);
                    if off.load(Ordering::Acquire) {
                        return;
                    }
                    let result = serde_json::from_slice::<Value>(&buf)
                        .map_err(|e| e.to_string())
                        .and_then(|v| match req.url() {
                            "/poll" => st.lock().unwrap().poll(v),
                            "/leave" => st.lock().unwrap().leave(v),
                            "/result" => st.lock().unwrap().finish(v),
                            "/tool" if v["name"] == "sync_script" => {
                                Err("Réservé au suivi du projet".into())
                            }
                            _ => scoped(&st,&v),
                        });
                    let mut response = match result {
                        Ok(data) => json!({"result":data}),
                        Err(e) => json!({"error":e}),
                    };
                    if plugin {
                        response["proof"] = json!(keys[1]);
                    }
                    let _ = req.respond(Response::from_string(response.to_string()).with_header(
                        Header::from_bytes("Content-Type", "application/json").unwrap(),
                    ));
                });
            }
        });
        crate::setup::pause_native(false);
        *current = Some(Running {
            stop,
            worker,
            state,
        });
        Ok(true)
    }
    pub fn local_output(&self, session: &Value) -> Result<Value> {
        let state = self
            .0
            .lock()
            .unwrap()
            .as_ref()
            .ok_or("Serveur désactivé")?
            .state
            .clone();
        let (epoch, _) = output_target(&state, session)?;
        enqueue(&state, "studio_output", json!({"after":0}), Some(epoch))
    }
    pub fn send(&self, name: &str, args: Value) -> Result<Value> {
        let state = self
            .0
            .lock()
            .unwrap()
            .as_ref()
            .ok_or("Serveur désactivé")?
            .state
            .clone();
        confirmed(&state, name, args)
    }
}
// Resolve the real file inside the active project. The raw sync_script route remains private.
fn apply_script(state:&Mutex<State>, root:&str, args:&Value)->Result<Value>{
    {
        let st=state.lock().unwrap();
        if !st.connected() || !st.writes || args["session"]!=st.id {return Err("Relis studio_status avant la synchronisation.".into())}
    }
    let path=args["path"].as_str().filter(|s| !s.is_empty() && s.len()<=512).ok_or("Chemin Luau requis")?;
    let session=args["session"].as_str().filter(|s|!s.is_empty()).ok_or("Session Studio requise")?;
    let source=crate::history::script_source(root,path)?;
    let check=confirmed(state,"check_luau",json!({"project":root,"source":source,"forSync":true}))?;
    if check["compiled"]!=true {return Err(check["diagnostic"].as_str().unwrap_or("Compilation Luau refusée").into())}
    let project_key=check["projectKey"].as_str().filter(|k|!k.is_empty()).ok_or("Identifiant de synchronisation absent")?;
    let label=std::path::Path::new(root).file_name().map(|p|p.to_string_lossy());
    let mut receipt=confirmed(state,"sync_script",json!({"session":session,"projectKey":project_key,"projectName":label,"source":source,"path":path}))?;
    if !receipt["path"].is_string(){return Err("Studio n’a pas confirmé le chemin du script.".into())}
    receipt["compiled"]=json!(true);
    receipt["playtested"]=json!(false);
    Ok(receipt)
}
fn scoped(state:&Mutex<State>, v:&Value) -> Result<Value>{
    let name=v["name"].as_str().ok_or("Commande absente")?;
    let path=crate::engine::project(v["workspace"].as_str().ok_or("Projet requis")?)?;
    {
        let mut st=state.lock().unwrap();
        if st.project.as_ref()!=Some(&path) {
            if name=="studio_status" {
                return Ok(json!({"running":true,"projectActive":false,"connected":false,"writes":false,"note":"Open this project in VibeForge before using Studio."}))
            }
            return Err("Projet inactif. Ouvre son onglet dans VibeForge.".into())
        }
        if name=="studio_status" {
            let mut view=st.status();
            view["projectActive"]=json!(true);
            view["terminal"]=crate::setup::terminal_status();
            if !st.connected() {
                view["session"]=Value::Null;
                view["studio"]=Value::Null;
            }
            return Ok(view)
        }
        st.executing+=1;
    }
    let result=if name=="apply_script" {
        apply_script(state,v["workspace"].as_str().unwrap(),&v["arguments"])
    } else {confirmed(state,name,v["arguments"].clone())};
    state.lock().unwrap().executing-=1;
    result
}
pub fn remote_for(root:&str, name: &str, args: Value) -> Result<Value> {
    let keys = credentials()?;
    let body = json!({"workspace":root,"name":name,"arguments":args}).to_string();
    let mut stream = TcpStream::connect_timeout(&std::net::SocketAddr::from(([127,0,0,1],PORT)),Duration::from_millis(450)).map_err(|_| "Active le serveur dans VibeForge")?;
    stream
        .set_read_timeout(Some(if name=="studio_status" {Duration::from_millis(650)} else {Duration::from_secs(195)}))
        .map_err(|e| e.to_string())?;
    write!(stream,"POST /tool HTTP/1.0\r\nHost: 127.0.0.1:{PORT}\r\nX-VibeForge-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{}",keys[2],body.len(),body).map_err(|e|e.to_string())?;
    let mut data = String::new();
    stream
        .take(16 * 1024 * 1024)
        .read_to_string(&mut data)
        .map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(
        data.split_once("\r\n\r\n")
            .ok_or("Réponse locale invalide")?
            .1,
    )
    .map_err(|e| e.to_string())?;
    if let Some(e) = v["error"].as_str() {
        return Err(e.into());
    }
    Ok(v["result"].clone())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_mode_respects_local_write_grants_and_cloud_boundary() {
        let mut st = State::default();
        let create = json!({"action":"studio","title":"create_parts","target":"Île"});
        st.dispatch(json!({"studio":"Île","id":"a","writes":true}))
            .unwrap();
        assert!(!st.permitted(&create));
        st.set_autonomy(true);
        assert!(!st.permitted(&create));
        st.grants=vec!["build".into(),"tests".into()];
        assert!(!st.permitted(&json!({"action":"studio","title":"create_script","target":"Île"})));
        assert!(st.permitted(&create));
        for action in ["place_import", "link_assets"] {
            assert!(!st.permitted(&json!({"action":"studio","title":action,"target":"Île"})));
        }
        for action in ["upload", "read", "other"] {
            assert!(!st.permitted(&json!({"action":action,"title":"create_parts","target":"Île"})));
        }
        assert!(!st.permitted(&json!({"action":"studio","title":"create_script","target":"Autre"})));
        st.dispatch(json!({"studio":"Île","id":"a","writes":false}))
            .unwrap();
        assert!(!st.permitted(&create));
        assert!(st.permitted(&json!({"action":"native","title":"list_roblox_studios"})));
        st.set_autonomy(false);
        assert!(!st.permitted(&json!({"action":"native","title":"list_roblox_studios"})));
    }

    #[test]
    fn native_trust_is_explicit_scoped_and_revocable() {
        let state = Arc::new(Mutex::new(State::default()));
        state.lock().unwrap().grants=vec!["tests".into()];
        state.lock().unwrap().set_autonomy(true);
        let request =
            json!({"action":"native","title":"playtest","target":"A","args":{"studio_id":"A"}});
        assert!(!state.lock().unwrap().selected_action(&request));
        state.lock().unwrap().grants.push("logs".into());
        for remember in [false, true] {
            let copy = state.clone();
            let req = request.clone();
            let work = thread::spawn(move || approve(&copy, req));
            let start = Instant::now();
            let id = loop {
                if let Some(p) = state.lock().unwrap().pending.as_ref() {
                    assert_eq!(p.details["remember"], true);
                    break p.id.clone();
                }
                assert!(start.elapsed() < Duration::from_secs(3));
                thread::sleep(Duration::from_millis(5))
            };
            resolve(&state, &id, true, remember).unwrap();
            work.join().unwrap().unwrap();
            assert_eq!(state.lock().unwrap().permitted(&request), remember);
        }
        approve(&state, request.clone()).unwrap();
        let mut st = state.lock().unwrap();
        assert_eq!(st.auto_count, 1);
        assert!(!st.permitted(
            &json!({"action":"native","title":"playtest","target":"B","args":{"studio_id":"B"}})
        ));
        for title in ["generate_mesh", "generate_avatar", "unknown"] {
            assert!(!st.permitted(
                &json!({"action":"native","title":title,"target":"A","args":{"studio_id":"A"}})
            ))
        }
        st.set_autonomy(false);
        st.set_autonomy(true);
        assert!(!st.permitted(&request));
        st.trusted = Some(("A".into(), crate::setup::terminal_generation()));
        st.clear();
        assert!(!st.permitted(&request));
    }
    #[test]
    fn auto_connect_never_reuses_permissions() {
        let mut st = State::default();
        let a = key();
        let mut msg = json!({"window":a,"studio":"Hangar","id":"","writes":true});
        assert_eq!(st.poll(msg.clone()).unwrap()["waiting"], true);
        st.windows.get_mut(&a).unwrap().first = Instant::now() - Duration::from_secs(2);
        let link = st.poll(msg.clone()).unwrap()["session"].clone();
        assert!(link.is_string() && st.connected() && !st.writes);
        msg["id"] = link.clone();
        st.poll(msg.clone()).unwrap();
        assert!(st.writes);
        msg["studio"] = json!("Autre");
        let next = st.poll(msg.clone()).unwrap()["session"].clone();
        assert_ne!(next, link);
        assert!(!st.writes);
        assert!(st.leave(msg.clone()).is_err());
        msg["id"] = next;
        st.poll(msg.clone()).unwrap();
        assert!(st.writes);
        st.seen = Some(Instant::now() - Duration::from_secs(7));
        let refreshed = st.poll(msg.clone()).unwrap();
        assert_ne!(refreshed["session"], msg["id"]);
        assert!(!st.writes);
        msg["id"] = refreshed["session"].clone();
        st.leave(msg).unwrap();
        assert!(!st.connected() && st.windows.is_empty());
    }
    #[test]
    fn two_windows_are_selected_explicitly() {
        let mut st = State::default();
        let a = key();
        let b = key();
        let mut first = json!({"window":a,"studio":"Scene","id":"","writes":true});
        let second = json!({"window":b,"studio":"Scene","id":"","writes":true});
        st.poll(first.clone()).unwrap();
        st.poll(second.clone()).unwrap();
        for w in st.windows.values_mut() {
            w.first = Instant::now() - Duration::from_secs(2)
        }
        assert_eq!(st.poll(first.clone()).unwrap()["multiple"], true);
        assert!(!st.connected());
        assert!(st.select("unknown").is_err());
        st.select(&a).unwrap();
        first["id"] = st.poll(first.clone()).unwrap()["session"].clone();
        st.poll(first.clone()).unwrap();
        assert!(st.writes);
        assert_eq!(st.poll(second.clone()).unwrap()["waiting"], true);
        let epoch = st.epoch;
        st.select(&b).unwrap();
        assert!(!st.connected() && !st.writes && st.epoch > epoch);
        assert_eq!(st.poll(first).unwrap()["waiting"], true);
        assert!(st.poll(second).unwrap()["session"].is_string());
        assert!(st.connected() && !st.writes);
        st.windows.get_mut(&a).unwrap().last = Instant::now() - Duration::from_secs(7);
        assert!(st.select(&a).is_err());
    }
    #[test]
    fn output_requires_consent_and_the_same_session() {
        let st = Arc::new(Mutex::new(State::default()));
        let poll = json!({"id":"one","studio":"scene","writes":false});
        st.lock().unwrap().poll(poll.clone()).unwrap();
        assert!(confirmed(&st, "studio_output", json!({"session":"two"})).is_err());
        for allow in [false, true] {
            let share = st.clone();
            let result = thread::spawn(move || {
                confirmed(&share, "studio_output", json!({"session":"one","after":3}))
            });
            let id = (0..200)
                .find_map(|_| {
                    thread::sleep(Duration::from_millis(5));
                    st.lock().unwrap().pending.as_ref().map(|p| p.id.clone())
                })
                .unwrap();
            assert!(st.lock().unwrap().jobs.is_empty());
            decide(&st, &id, allow).unwrap();
            if !allow {
                assert!(result.join().unwrap().is_err());
                continue;
            }
            let job = (0..200)
                .find_map(|_| {
                    thread::sleep(Duration::from_millis(5));
                    st.lock()
                        .unwrap()
                        .poll(poll.clone())
                        .unwrap()
                        .get("job")
                        .cloned()
                })
                .unwrap();
            assert_eq!(job["action"], "studio_output");
            assert_eq!(job["args"]["after"], 3);
            st.lock()
                .unwrap()
                .finish(json!({"studioId":"one","id":job["id"],"ok":true,"result":{"cursor":4}}))
                .unwrap();
            assert_eq!(result.join().unwrap().unwrap()["cursor"], 4);
        }
    }
    #[test]
    fn pinned_edit_needs_real_preview_and_user_consent() {
        let st = Arc::new(Mutex::new(State::default()));
        st.lock()
            .unwrap()
            .poll(json!({"id":"a","writes":true}))
            .unwrap();
        assert!(confirmed(&st, "scene_context", json!({})).is_err());
        let poll = json!({"id":"a","writes":true,"protocol":3,"pins":1});
        st.lock().unwrap().poll(poll.clone()).unwrap();
        assert_eq!(st.lock().unwrap().status()["pinned"], 1);
        assert!(confirmed(&st, "preview_selection", json!({})).is_err());
        assert!(confirmed(&st, "edit_selection", json!({"session":"b"})).is_err());
        let next_job = || {
            for _ in 0..200 {
                let j = st.lock().unwrap().poll(poll.clone()).unwrap();
                if j["job"].is_object() {
                    return j["job"].clone();
                }
                thread::sleep(Duration::from_millis(5));
            }
            panic!("job attendu")
        };
        for allow in [false, true] {
            let other = st.clone();
            let waiter = thread::spawn(move || {
                confirmed(
                    &other,
                    "edit_selection",
                    json!({"session":"a","focus":1,"changes":[{"id":"a/1","yaw":30}]}),
                )
            });
            let preview = next_job();
            assert_eq!(preview["action"], "preview_selection");
            assert!(st.lock().unwrap().pending.is_none());
            let changes = json!([{"id":"a/1","path":"Workspace.Door","yaw":30}]);
            st.lock().unwrap().finish(json!({"studioId":"a","id":preview["id"],"ok":true,"result":{"token":"ticket","changes":changes}})).unwrap();
            let request = (0..200)
                .find_map(|_| {
                    if let Some(p) = &st.lock().unwrap().pending {
                        assert_eq!(p.details["args"], json!({"changes":changes}));
                        return Some(p.id.clone());
                    }
                    thread::sleep(Duration::from_millis(5));
                    None
                })
                .unwrap();
            assert!(st.lock().unwrap().jobs.is_empty());
            decide(&st, &request, allow).unwrap();
            if !allow {
                assert!(waiter.join().unwrap().is_err());
                assert!(st.lock().unwrap().jobs.is_empty());
                continue;
            }
            let job = next_job();
            assert_eq!(job["action"], "edit_selection");
            assert_eq!(job["args"], json!({"token":"ticket"}));
            st.lock()
                .unwrap()
                .finish(json!({"studioId":"a","id":job["id"],"ok":true,"result":"done"}))
                .unwrap();
            assert_eq!(waiter.join().unwrap().unwrap(), "done");
        }
    }

    #[test]
    fn gated_writes_and_matching_ack() {
        let st = Arc::new(Mutex::new(State::default()));
        let poll = json!({"id":"a","writes":true});
        assert!(confirmed(&st, "create_ui", json!({})).is_err());
        st.lock()
            .unwrap()
            .poll(json!({"id":"a","writes":false}))
            .unwrap();
        assert!(confirmed(&st, "create_ui", json!({})).is_err());
        st.lock().unwrap().poll(poll.clone()).unwrap();
        assert!(st.lock().unwrap().poll(json!({"id":"b"})).is_err());
        let share = st.clone();
        let rejected = thread::spawn(move || confirmed(&share, "create_ui", json!({})));
        let wait_id = || {
            for _ in 0..100 {
                if let Some(p) = &st.lock().unwrap().pending {
                    return p.id.clone();
                }
                thread::sleep(Duration::from_millis(10));
            }
            panic!("confirmation manquante")
        };
        let request = wait_id();
        assert!(st.lock().unwrap().jobs.is_empty());
        assert!(decide(&st, "wrong", true).is_err());
        decide(&st, &request, false).unwrap();
        assert!(rejected.join().unwrap().is_err());
        assert!(decide(&st, &request, true).is_err());
        let share = st.clone();
        let waiter = thread::spawn(move || confirmed(&share, "create_ui", json!({})));
        let request = wait_id();
        decide(&st, &request, true).unwrap();
        for _ in 0..100 {
            if !st.lock().unwrap().jobs.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let j = st.lock().unwrap().poll(poll).unwrap();
        assert_eq!(j["job"]["action"], "create_ui");
        st.lock()
            .unwrap()
            .finish(json!({"studioId":"a","id":j["job"]["id"],"ok":true,"result":42}))
            .unwrap();
        assert_eq!(waiter.join().unwrap().unwrap(), 42);
    }
}

#[test]
fn inactive_workspaces_are_isolated_and_timeouts_clear_live_sync() {
    let dir=std::env::temp_dir();
    let state=Mutex::new(State::default());
    let request=json!({"name":"studio_status","workspace":dir});
    {
        let mut st=state.lock().unwrap();
        st.dispatch(json!({"studio":"Private","id":"abc","writes":true})).unwrap();
        st.live="synced".into();
    }
    let denied=scoped(&state,&request).unwrap();
    assert_eq!(denied["connected"],false);
    assert!(!denied.to_string().contains("Private"));
    assert!(scoped(&state,&json!({"name":"create_parts","workspace":dir})).is_err());
    state.lock().unwrap().project=Some(fs::canonicalize(dir).unwrap());
    assert_eq!(scoped(&state,&request).unwrap()["liveSync"],"synced");
    state.lock().unwrap().seen=Some(Instant::now()-TIMEOUT);
    let expired=scoped(&state,&request).unwrap();
    assert_eq!(expired["liveSync"],"off");
    assert_eq!(expired["writes"],false);
    assert!(expired["studio"].is_null());
}

#[test]
fn edit_mode_and_full_authority_are_independent() {
    let mut st=State::default();
    let window=key();
    let mut hello=json!({"window":window,"id":"","protocol":5,"studio":"Map","writes":true,"studioAll":true});
    assert_eq!(st.poll(hello.clone()).unwrap()["waiting"],true);
    st.windows.get_mut(&window).unwrap().first=Instant::now()-Duration::from_secs(2);
    let handshake=st.poll(hello.clone()).unwrap();
    assert!(st.writes && st.connected());
    assert_eq!(handshake["studioAll"],false);
    hello["id"]=handshake["session"].clone();
    let action=|name:&str|json!({"action":"studio","title":name,"target":"Map"});
    assert!(!st.permitted(&action("create_parts")));
    st.project=Some(std::env::temp_dir());
    st.grants=vec!["studio_all".into()];
    st.set_autonomy(true);
    assert_eq!(st.poll(hello.clone()).unwrap()["studioAll"],true);
    for title in ["create_parts","create_animation","create_ui","create_script","create_building",
        "create_road","create_vfx","create_sound","sync_script","edit_selection","link_assets","place_import"]{
        assert!(st.permitted(&action(title)),"{title}");
    }
    assert!(!st.permitted(&action("unknown")));
    assert!(!st.permitted(&json!({"action":"studio","title":"create_parts","target":"Other"})));
    for title in ["playtest","screen_capture","character_navigation","get_console_output","search_game_tree","insert_asset"] {
        assert!(st.permitted(&json!({"action":"native","title":title,"target":"A","args":{"studio_id":"A"}})));
    }
    for action in ["upload","read","publish"] {
        assert!(!st.permitted(&json!({"action":action,"title":"create_parts","target":"Map"})));
    }
    assert!(!st.permitted(&json!({"action":"native","title":"generate_mesh","target":"A","args":{"studio_id":"A"}})));
    hello["writes"]=json!(false);
    st.poll(hello.clone()).unwrap();
    assert!(!st.permitted(&action("create_parts")));
    hello["writes"]=json!(true);
    st.seen=Some(Instant::now()-Duration::from_secs(7));
    let next=st.poll(hello.clone()).unwrap();
    assert_ne!(next["session"],hello["id"]);
    assert!(st.writes && st.permitted(&action("create_parts")));
    st.set_autonomy(false);
    assert!(st.writes && !st.permitted(&action("create_parts")));
}

#[test]
fn full_mode_compiles_the_requested_project_revision_before_sync() {
    let dir=std::env::temp_dir().join(format!("vf-script-{}",key()));
    fs::create_dir_all(dir.join("src")).unwrap();
    let rel="src/Gate.server.luau";
    let source="print(123)";
    fs::write(dir.join(rel),source).unwrap();
    let root=dir.to_str().unwrap();
    assert!(crate::history::script_source(root,"../bad.lua").is_err());
    assert!(crate::history::script_source(root,"src/token.luau").is_err());
    let state=Arc::new(Mutex::new(State::default()));
    let poll=json!({"id":"one","studio":"Map","protocol":5,"writes":true});
    {
        let mut st=state.lock().unwrap();
        st.project=Some(crate::engine::project(root).unwrap());
        st.grants=vec!["studio_all".into()];
        st.set_autonomy(true);
        st.poll(poll.clone()).unwrap();
    }
    for compiled in [false,true] {
        let copy=state.clone();
        let request=json!({"name":"apply_script","workspace":root,"arguments":{"path":rel,"session":"one","source":"ignored"}});
        let worker=thread::spawn(move ||scoped(&copy,&request));
        let (analysis,tx)=(0..400).find_map(|_|{
            thread::sleep(Duration::from_millis(5));
            state.lock().unwrap().local_job.take()
        }).expect("compile required");
        assert_eq!(analysis["params"]["source"],source);
        tx.send(json!({"compiled":compiled,"projectKey":"k","diagnostic":"syntax"})).unwrap();
        if !compiled {
            assert!(worker.join().unwrap().is_err());
            assert!(state.lock().unwrap().jobs.is_empty());
            continue
        }
        let job=(0..400).find_map(|_|{
            thread::sleep(Duration::from_millis(5));
            state.lock().unwrap().poll(poll.clone()).unwrap().get("job").cloned()
        }).expect("Studio did not receive script");
        assert_eq!(job["action"],"sync_script");
        assert_eq!(job["args"]["source"],source);
        assert!(state.lock().unwrap().pending.is_none());
        state.lock().unwrap().finish(json!({"studioId":"one","id":job["id"],"ok":true,"result":{"path":"ServerScriptService.VibeForge.src.Gate"}})).unwrap();
        let receipt=worker.join().unwrap().unwrap();
        assert_eq!(receipt["compiled"],true);
        assert_eq!(receipt["playtested"],false);
    }
    fs::remove_dir_all(dir).unwrap();
}
