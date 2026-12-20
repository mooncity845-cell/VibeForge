//! Immutable, content-addressed snapshots. A shared vault is an explicit user choice.
use crate::{
    engine::{project, Result},
    setup::valid_name,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::Path,
    time::SystemTime,
};
use uuid::Uuid;
const MAX: u64 = 24 * 1024 * 1024;
const TOTAL: u64 = 256 * 1024 * 1024;
type Files = BTreeMap<String, String>;
#[derive(Serialize, Deserialize)]
struct Revision {
    author: String,
    time: u64,
    files: Files,
}
fn hash(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn allowed(s: &str, script: bool) -> bool {
    let s = s.to_ascii_lowercase();
    let leaf = s.rsplit('/').next().unwrap_or("");
    if s.split('/').any(|p| {
        (!valid_name(p)
            || p.starts_with('.')
            || matches!(
                p,
                "node_modules" | "target" | "build" | "dist" | "vendor" | "packages" | "secrets"
            ))
            && !(p == ".vibeforge"
                && s.starts_with(".vibeforge/assets/")
                && s.matches('/').count() == 2)
    }) {
        return false;
    }
    if ["secret", "credential", "password", "token", "private_key"]
        .iter()
        .any(|k| leaf.contains(k))
    {
        return false;
    }
    if s.ends_with(".lua") || s.ends_with(".luau") {
        return !s.starts_with('.');
    }
    !script
        && ([
            ".ts", ".tsx", ".glb", ".png", ".jpg", ".jpeg", ".wav", ".rbxm", ".rbxmx", ".rbxl",
            ".rbxlx",
        ]
        .iter()
        .any(|e| s.ends_with(e))
            || s.ends_with(".project.json")
            || s.starts_with(".vibeforge/assets/") && s.ends_with(".json"))
}
fn regular(p: &Path) -> Result<fs::Metadata> {
    let m = fs::symlink_metadata(p).map_err(|_| format!("Indisponible · {}", p.display()))?;
    if m.file_type().is_symlink() {
        return Err("Lien symbolique refusé".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 && fs::read_link(p).is_ok() {
            return Err("Jonction refusée".into());
        }
    }
    Ok(m)
}
fn read(p: &Path, max: u64) -> Result<Vec<u8>> {
    let m = regular(p)?;
    if !m.is_file() || m.len() > max {
        return Err(format!("Taille ou type refusé · {}", p.display()));
    }
    let mut buf = Vec::new();
    fs::File::open(p)
        .and_then(|f| f.take(max + 1).read_to_end(&mut buf))
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("Fichier trop grand".into());
    }
    Ok(buf)
}
// Single-file deployment must not read unrelated project scripts.
pub fn script_source(root:&str, relative:&str) -> Result<String> {
    if relative.len()>512 || relative.matches('/').count()>18 || relative.contains('\\')
        || !allowed(relative,true) || !(relative.ends_with(".lua") || relative.ends_with(".luau")) {
        return Err("Indique un chemin relatif .lua ou .luau du projet.".into())
    }
    let base=project(root)?;
    let mut file=base.clone();
    for component in relative.split('/') {
        file.push(component);
        regular(&file)?;
    }
    let file=file.canonicalize().map_err(|e|e.to_string())?;
    if !file.starts_with(&base) {return Err("Script hors du projet".into())}
    let source=String::from_utf8(read(&file,100_000)?).map_err(|_|"UTF-8 requis")?;
    if source.trim().is_empty(){return Err("Script vide".into())}
    Ok(source)
}
fn walk(root: &Path, rel: &str, script: bool, out: &mut Vec<String>) -> Result<()> {
    if rel.matches('/').count() > 18 || out.len() > 4000 {
        return Err("Projet trop grand".into());
    }
    for item in fs::read_dir(root.join(rel)).map_err(|e| e.to_string())? {
        let entry = item.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        let sub = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let Ok(m) = regular(&entry.path()) else {
            if entry.file_type().is_ok_and(|t| t.is_symlink()) {
                continue;
            }
            return Err("Fichier inaccessible".into());
        };
        if m.is_dir() {
            if (!script && matches!(sub.as_str(), ".vibeforge" | ".vibeforge/assets"))
                || (!sub.starts_with('.') && allowed(&format!("{sub}/a.lua"), true))
            {
                walk(root, &sub, script, out)?
            }
        } else if m.is_file() && allowed(&sub, script) {
            out.push(sub);
            if out.len() > 4000 {
                return Err("Plus de 4 000 fichiers".into());
            }
        }
    }
    Ok(())
}
fn store(dir: &Path, key: &str, data: &[u8]) -> Result<()> {
    let path = dir.join(key);
    if path.exists() {
        if read(&path, MAX)? == data {
            return Ok(());
        }
        return Err("Conflit de contenu".into());
    }
    let tmp = dir.join(format!(".{}.tmp", Uuid::new_v4()));
    let result = (|| {
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|e: std::io::Error| e.to_string())
}
fn snapshot(root: &Path, dir: &Path, author: &str) -> Result<Value> {
    let mut files = Files::new();
    let mut total = 0;
    let mut paths = Vec::new();
    walk(root, "", false, &mut paths)?;
    for path in paths {
        let bytes = read(&root.join(&path), MAX)?;
        total += bytes.len() as u64;
        if total > TOTAL {
            return Err("Version supérieure à 256 Mo".into());
        }
        let key = hash(&bytes);
        let blob = dir.join(&key);
        if !blob.exists() || regular(&blob)?.len() != bytes.len() as u64 {
            store(dir, &key, &bytes)?
        }
        files.insert(path, key);
    }
    if files.is_empty() {
        return Ok(json!({"empty":true}));
    }
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let author = author.trim().chars().take(40).collect::<String>();
    let previous = list(dir)?.into_iter().find(|r| r.1.author == author);
    if let Some((id, r)) = previous {
        if r.files == files {
            return Ok(json!({"id":id,"unchanged":true}));
        }
    }
    let v = Revision {
        files,
        time: now,
        author,
    };
    let raw = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
    if raw.len() > 2_000_000 {
        return Err("Index trop long".into());
    }
    let id = hash(&raw);
    store(dir, &format!("{id}.vf"), &raw)?;
    Ok(json!({"id":id,"count":v.files.len(),"bytes":total}))
}
fn valid_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit())
}
fn get(dir: &Path, id: &str) -> Result<Revision> {
    if !valid_id(id) {
        return Err("Identifiant invalide".into());
    }
    let data = read(&dir.join(format!("{id}.vf")), 2_000_000)?;
    if hash(&data) != id {
        return Err("Index altéré".into());
    }
    let rev: Revision = serde_json::from_slice(&data).map_err(|_| "Version invalide")?;
    if rev.files.len() > 4000
        || rev
            .files
            .iter()
            .any(|(path, key)| !valid_id(key) || !allowed(path, false))
    {
        return Err("Chemin de restauration refusé".into());
    }
    Ok(rev)
}
fn list(dir: &Path) -> Result<Vec<(String, Revision)>> {
    let mut revs = Vec::new();
    for ent in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let name = ent.file_name();
        if let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_suffix(".vf"))
            .filter(|id| valid_id(id))
        {
            if let Ok(v) = get(dir, id) {
                revs.push((id.to_string(), v))
            }
        }
    }
    revs.sort_by_key(|r| std::cmp::Reverse(r.1.time));
    Ok(revs)
}
fn restore(dir: &Path, id: &str, parent: &Path) -> Result<Value> {
    let ver = get(dir, id)?;
    materialize(dir, id, parent, ver.files)
}
fn materialize(dir: &Path, id: &str, parent: &Path, files: Files) -> Result<Value> {
    let name = format!(
        "Version-{}-{}",
        &id[..8],
        &Uuid::new_v4().simple().to_string()[..6]
    );
    let dest = parent.join(&name);
    let mut total = 0;
    fs::create_dir(&dest).map_err(|e| e.to_string())?;
    let result = (|| -> Result<()> {
        for (rel, key) in files {
            let bytes = read(&dir.join(&key), MAX)?;
            total += bytes.len() as u64;
            if hash(&bytes) != key || total > TOTAL {
                return Err("Version incomplète ou endommagée".into());
            }
            let target = dest.join(rel);
            fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(target)
                .and_then(|mut f| f.write_all(&bytes))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&dest);
        return Err(e);
    }
    Ok(json!({"name":name}))
}
fn merge(root: &Path, dir: &Path, opts: &Value) -> Result<Value> {
    let pick = |k: &str| get(dir, opts[k].as_str().ok_or("Choisis les trois versions")?);
    let (base, left, right) = (
        pick("base")?.files,
        pick("left")?.files,
        pick("right")?.files,
    );
    let keys: std::collections::BTreeSet<_> =
        base.keys().chain(left.keys()).chain(right.keys()).collect();
    if keys.len() > 4000 {
        return Err("Ensemble de versions trop grand".into());
    }
    let mut files = Files::new();
    let mut conflicts = vec![];
    let mut changes = vec![];
    for path in keys {
        let (b, l, r) = (base.get(path), left.get(path), right.get(path));
        if l == r && b == l {
            if let Some(h) = l {
                files.insert(path.clone(), h.clone());
            }
            continue;
        }
        let chosen = if l == r || r == b {
            l
        } else if l == b {
            r
        } else {
            match opts["choices"].get(path).and_then(|v| v.as_str()) {
                Some("left") => l,
                Some("right") => r,
                _ => {
                    let preview = |h: Option<&String>| -> Result<String> {
                        let Some(key) = h else {
                            return Ok("Supprimé".into());
                        };
                        if conflicts.len() < 20
                            && (path.ends_with(".lua") || path.ends_with(".luau"))
                            && regular(&dir.join(key))?.len() <= 100000
                        {
                            let bytes = read(&dir.join(key), 100000)?;
                            if hash(&bytes) != *key {
                                return Err("Script altéré".into());
                            }
                            let src = String::from_utf8_lossy(&bytes);
                            let mut excerpt = src.chars().take(2400).collect::<String>();
                            if src.len() > excerpt.len() {
                                excerpt.push_str("… [extrait]")
                            }
                            return Ok(excerpt);
                        }
                        Ok(format!("Fichier · {}", &key[..12]))
                    };
                    let pair = json!({"path":path,"left":preview(l)?,"right":preview(r)?});
                    conflicts.push(pair);
                    continue;
                }
            }
        };
        if let Some(h) = chosen {
            files.insert(path.clone(), h.clone());
        }
        let source = if l == r {
            "A + B"
        } else if chosen == l {
            "A"
        } else {
            "B"
        };
        changes.push(format!(
            "{source} · {} {path}",
            if chosen.is_none() {
                "−"
            } else if b.is_none() {
                "+"
            } else {
                "~"
            }
        ));
    }
    if let Some(dest) = opts.get("parent") {
        if !conflicts.is_empty() {
            return Err("Choisis une version pour chaque conflit".into());
        }
        let parent = project(dest.as_str().ok_or("Dossier requis")?)?;
        if parent.starts_with(root) || parent.starts_with(dir) {
            return Err("Choisis un dossier hors du projet et de l’historique".into());
        }
        let id = hash(&serde_json::to_vec(&files).map_err(|e| e.to_string())?);
        return materialize(dir, &id, &parent, files);
    }
    Ok(json!({"changes":changes,"conflicts":conflicts}))
}
fn comments(dir: &Path, id: &str, opts: &Value) -> Result<Value> {
    get(dir, id)?;
    let folder = dir.join(format!("{id}.discussion"));
    if opts["op"] == "comment" {
        let text = opts["text"].as_str().unwrap_or("").trim();
        if text.is_empty() || text.chars().count() > 1200 {
            return Err("Message de 1 à 1 200 caractères requis".into());
        }
        let author = opts["author"]
            .as_str()
            .unwrap_or("Moi")
            .trim()
            .chars()
            .take(40)
            .collect::<String>();
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let data =
            serde_json::to_vec(&json!({"author":author,"text":text,"time":time,"revision":id}))
                .map_err(|e| e.to_string())?;
        if !folder.exists() {
            fs::create_dir(&folder).map_err(|e| e.to_string())?
        }
        regular(&folder)?;
        store(&folder, &hash(&data), &data)?;
    }
    if !folder.exists() {
        return Ok(json!([]));
    }
    regular(&folder)?;
    let mut items = vec![];
    for file in fs::read_dir(folder).map_err(|e| e.to_string())?.flatten() {
        let key = file.file_name().to_string_lossy().to_string();
        if !valid_id(&key) {
            continue;
        }
        let Ok(data) = read(&file.path(), 12000) else {
            continue;
        };
        if hash(&data) != key {
            continue;
        }
        let Ok(value) = serde_json::from_slice::<Value>(&data) else {
            continue;
        };
        if value["revision"] == id
            && value["time"].is_u64()
            && value["text"].is_string()
            && value["author"].is_string()
        {
            items.push(value);
        }
    }
    items.sort_by_key(|v| std::cmp::Reverse(v["time"].as_u64().unwrap()));
    items.truncate(100);
    Ok(json!(items))
}
pub fn run(root: &str, opts: Value) -> Result<Value> {
    let root = project(root)?;
    let op = opts["op"].as_str().unwrap_or("");
    if op == "scan" {
        let mut paths = vec![];
        let mut files = Files::new();
        let mut total = 0;
        walk(&root, "", true, &mut paths)?;
        for rel in paths {
            let src = read(&root.join(&rel), 100_000)?;
            total += src.len();
            if total > 4_000_000 {
                return Err("Plus de 4 Mo de code à synchroniser".into());
            }
            files.insert(rel, String::from_utf8(src).map_err(|_| "UTF-8 requis")?);
        }
        return Ok(json!(files));
    }
    let dir = if let Some(v) = opts["vault"].as_str().filter(|v| !v.is_empty()) {
        project(v)?.join("VibeForge.versions")
    } else {
        dirs::data_local_dir()
            .ok_or("Profil introuvable")?
            .join("VibeForge2")
            .join("versions")
            .join(hash(root.to_string_lossy().as_bytes()))
    };
    if dir.starts_with(&root) || root.starts_with(&dir) {
        return Err("Place l’historique hors du projet".into());
    }
    if !dir.exists() && op == "list" {
        return Ok(json!([]));
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    regular(&dir)?;
    let id = opts["id"].as_str().unwrap_or("");
    match op{
 "comments"|"comment"=>comments(&dir,id,&opts),
 "merge"=>merge(&root,&dir,&opts),
 "save"=>snapshot(&root,&dir,opts["author"].as_str().unwrap_or("Moi")),
 "list"=>Ok(Value::Array(list(&dir)?.iter().take(100).map(|(id,r)|json!({"id":id,"time":r.time,"author":r.author,"count":r.files.len()})).collect())),
 "restore"=>{let parent=project(opts["parent"].as_str().ok_or("Dossier requis")?)?;if parent.starts_with(&root)||parent.starts_with(&dir){return Err("Choisis un dossier hors du projet et de l’historique".into())}restore(&dir,id,&parent)},
 "diff"=>{let v=get(&dir,id)?;let mut files=vec![];walk(&root,"",false,&mut files)?;
 let mut delta=vec![];
 for (file,key) in &v.files{let path=root.join(file);let kind=if !files.contains(file){"+"}else if hash(&read(&path,MAX)?)!=*key{"~"}else{continue};delta.push(format!("{kind} {file}"))}
 for f in files{if !v.files.contains_key(&f){delta.push(format!("- {f}"))}}
 Ok(json!(delta))},
 _=>Err("Commande inconnue".into())
 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_way_with_removal_and_conflict() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let root = p.join("work");
        fs::create_dir_all(&root).unwrap();
        let api = |mut o: Value| {
            o["vault"] = json!(p);
            run(root.to_str().unwrap(), o)
        };
        let save = || api(json!({"op":"save"})).unwrap()["id"].clone();
        let path = root.join("game.lua");
        let obsolete = root.join("old.lua");
        fs::write(&path, "original").unwrap();
        fs::write(&obsolete, "old").unwrap();
        let b = save();
        fs::write(&path, "client").unwrap();
        fs::remove_file(&obsolete).unwrap();
        let l = save();
        fs::write(&path, "server").unwrap();
        fs::write(&obsolete, "old").unwrap();
        fs::write(root.join("new.lua"), "new").unwrap();
        let r = save();
        let mut args = json!({"op":"merge","base":b,"left":l,"right":r});
        assert_eq!(api(args.clone()).unwrap()["conflicts"][0]["left"], "client");
        args["parent"] = json!(p);
        assert!(api(args.clone()).is_err());
        args["choices"] = json!({"game.lua":"left"});
        let copy = p.join(api(args).unwrap()["name"].as_str().unwrap());
        assert_eq!(fs::read_to_string(copy.join("game.lua")).unwrap(), "client");
        assert_eq!(fs::read_to_string(&path).unwrap(), "server");
        assert!(!copy.join("old.lua").exists() && copy.join("new.lua").exists());
        fs::remove_dir_all(p).unwrap()
    }
    #[test]
    fn shared_versions_are_immutable() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let a = p.join("A");
        let b = p.join("B");
        for d in [&a, &b] {
            fs::create_dir_all(d).unwrap()
        }
        let api = |root: &Path, mut o: Value| {
            o["vault"] = json!(p);
            run(root.to_str().unwrap(), o)
        };
        fs::write(a.join("test.luau"), "print(1)").unwrap();
        fs::write(a.join(".env"), "x").unwrap();
        let s = api(&a, json!({"op":"save","author":"Ana"})).unwrap();
        let id = &s["id"];
        assert_eq!(s["count"], 1);
        assert!(api(&a, json!({"op":"comment","id":id,"text":" "})).is_err());
        api(
            &a,
            json!({"op":"comment","id":id,"author":"Ana","text":"Revoir la porte"}),
        )
        .unwrap();
        assert_eq!(
            api(&b, json!({"op":"comments","id":id})).unwrap()[0]["text"],
            "Revoir la porte"
        );
        assert_eq!(
            api(&a, json!({"op":"save","author":"Ana"})).unwrap()["unchanged"],
            true
        );
        fs::write(a.join("test.luau"), "print(2)").unwrap();
        assert_eq!(
            api(&b, json!({"op":"diff","id":id})).unwrap()[0],
            "+ test.luau"
        );
        let dest = api(&b, json!({"op":"restore","id":id,"parent":p})).unwrap();
        assert_eq!(
            fs::read_to_string(p.join(dest["name"].as_str().unwrap()).join("test.luau")).unwrap(),
            "print(1)"
        );
        assert_eq!(fs::read_to_string(a.join("test.luau")).unwrap(), "print(2)");
        assert!(
            !allowed("../x.lua", false)
                && !allowed("c:/x.luau", false)
                && !allowed("secrets.lua", false)
        );
        fs::write(
            p.join("VibeForge.versions").join(hash(b"print(1)")),
            "modified",
        )
        .unwrap();
        assert!(api(&b, json!({"op":"restore","id":id,"parent":p})).is_err());
        fs::remove_dir_all(p).unwrap()
    }
}
