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
pub fn install() -> Result<String> {
    let keys = credentials()?;
    let dir = dirs::data_local_dir()
        .ok_or("Profil introuvable")?
        .join("Roblox")
        .join("Plugins");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join("VibeForgeSyncV2.rbxmx");
    let contents = include_str!("../../studio/Sync.rbxmx")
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
    fs::write(target, contents).map_err(|e| e.to_string())?;
    Ok("Installé · relance Studio".into())
}
struct Job {
    data: Value,
    reply: mpsc::Sender<Result<Value>>,
    time: Instant,
}
#[derive(Default)]
struct State {
    seen: Option<Instant>,
    id: String,
    studio: String,
    writes: bool,
    jobs: VecDeque<Job>,
    busy: Option<Job>,
}
impl State {
    fn connected(&self) -> bool {
        self.seen
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
    }
    fn status(&self) -> Value {
        json!({"running":true,"connected":self.connected(),"writes":self.writes&&self.connected(),"studio":self.studio})
    }
    fn clear(&mut self) {
        self.jobs.clear();
        self.busy = None;
        self.seen = None;
        self.writes = false;
    }
    fn poll(&mut self, data: Value) -> Result<Value> {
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
        self.studio = data["studio"]
            .as_str()
            .unwrap_or("Studio")
            .chars()
            .take(100)
            .collect();
        self.writes = data["writes"] == true;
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
                    let _ = j.reply.send(Err("Lecture seule".into()));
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
    matches!(action, "inspect_scene" | "audit_scene" | "studio_status")
}
fn dispatch(state: &Mutex<State>, name: &str, args: Value) -> Result<Value> {
    let (tx, rx) = mpsc::channel();
    {
        let mut st = state.lock().unwrap();
        if name == "studio_status" {
            return Ok(st.status());
        }
        if !st.connected() {
            return Err("Connecte le plugin dans Studio".into());
        }
        if !read_only(name) && !st.writes {
            return Err("Autorise les modifications dans Studio".into());
        }
        if !matches!(
            name,
            "create_parts"
                | "create_animation"
                | "create_vfx"
                | "create_ui"
                | "create_sound"
                | "create_script"
                | "inspect_scene"
                | "audit_scene"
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
    pub fn status(&self) -> Value {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map(|r| r.state.lock().unwrap().status())
            .unwrap_or_else(|| json!({"running":false,"connected":false,"writes":false}))
    }
    pub fn toggle(&self, on: bool) -> Result<()> {
        use std::sync::atomic::{AtomicBool, Ordering};
        let mut current = self.0.lock().unwrap();
        if !on {
            if let Some(r) = current.take() {
                r.stop.store(true, Ordering::Release);
                r.state.lock().unwrap().clear();
                let _ = r.worker.join();
            }
            return Ok(());
        }
        if current.is_some() {
            return Ok(());
        }
        let keys = Arc::new(credentials()?);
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
                let plugin = matches!(req.url(), "/poll" | "/result");
                let expected = if plugin { &keys[0] } else { &keys[2] };
                if req.method() != &Method::Post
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
                            "/result" => st.lock().unwrap().finish(v),
                            _ => dispatch(
                                &st,
                                v["name"].as_str().unwrap_or(""),
                                v["arguments"].clone(),
                            ),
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
        *current = Some(Running {
            stop,
            worker,
            state,
        });
        Ok(())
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
        dispatch(&state, name, args)
    }
}
pub fn remote(name: &str, args: Value) -> Result<Value> {
    let keys = credentials()?;
    let body = json!({"name":name,"arguments":args}).to_string();
    let mut stream =
        TcpStream::connect(("127.0.0.1", PORT)).map_err(|_| "Active le serveur dans VibeForge")?;
    stream
        .set_read_timeout(Some(Duration::from_secs(18)))
        .map_err(|e| e.to_string())?;
    write!(stream,"POST /tool HTTP/1.0\r\nHost: 127.0.0.1:{PORT}\r\nX-VibeForge-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{}",keys[2],body.len(),body).map_err(|e|e.to_string())?;
    let mut data = String::new();
    stream
        .take(600000)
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
    fn gated_writes_and_matching_ack() {
        let st = Arc::new(Mutex::new(State::default()));
        let poll = json!({"id":"a","writes":true});
        assert!(dispatch(&st, "create_ui", json!({})).is_err());
        st.lock()
            .unwrap()
            .poll(json!({"id":"a","writes":false}))
            .unwrap();
        assert!(dispatch(&st, "create_ui", json!({})).is_err());
        st.lock().unwrap().poll(poll.clone()).unwrap();
        assert!(st.lock().unwrap().poll(json!({"id":"b"})).is_err());
        let share = st.clone();
        let waiter = thread::spawn(move || dispatch(&share, "create_ui", json!({})));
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
