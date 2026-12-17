//! Open Cloud commands are executed only by the desktop process. Tokens never
//! enter the agent's environment, the project, IPC responses or web storage.
use crate::{
    engine::{self, Result},
    profile::fetch,
};
use reqwest::blocking::{
    multipart::{Form, Part},
    Client,
};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::Read,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant},
};
use uuid::Uuid;
const API: &str = "https://apis.roblox.com";
struct Session {
    key: Uuid,
    access: String,
    user: String,
    label: String,
    expires: Instant,
    read: bool,
    upload: bool,
}
static SESSION: Mutex<Option<Session>> = Mutex::new(None);
pub fn logout() {
    *SESSION.lock().unwrap() = None
}
pub fn grant(token: &str, seconds: u64, profile: &Value, read: bool, upload: bool) {
    *SESSION.lock().unwrap() = Some(Session {
        key: Uuid::new_v4(),
        access: token.to_owned(),
        user: profile["id"].as_str().unwrap_or("").into(),
        label: format!(
            "@{} · {}",
            profile["username"].as_str().unwrap_or(""),
            profile["id"].as_str().unwrap_or("")
        ),
        expires: Instant::now() + Duration::from_secs(seconds.min(86400)),
        read,
        upload,
    })
}
fn session<T>(f: impl FnOnce(&Session) -> Result<T>) -> Result<T> {
    let mut guard = SESSION.lock().unwrap();
    if guard.as_ref().is_some_and(|s| s.expires <= Instant::now()) {
        *guard = None
    }
    f(guard
        .as_ref()
        .ok_or("Connecte ton compte Roblox par navigateur dans VibeForge.")?)
}
fn mesh_budget(bytes: &[u8]) -> Result<()> {
    let bad = "Structure GLB non prise en charge.";
    let length = |i| -> Result<usize> {
        Ok(u32::from_le_bytes(
            bytes
                .get(i..i + 4)
                .ok_or(bad)?
                .try_into()
                .map_err(|_| bad)?,
        ) as usize)
    };
    if length(8)? != bytes.len() || bytes.get(16..20) != Some(b"JSON") {
        return Err(bad.into());
    }
    let doc: Value =
        serde_json::from_slice(bytes.get(20..20 + length(12)?).ok_or(bad)?).map_err(|_| bad)?;
    for m in doc["meshes"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or(bad)?
    {
        let mut triangles = 0;
        for p in m["primitives"]
            .as_array()
            .filter(|v| !v.is_empty())
            .ok_or(bad)?
        {
            let key = p
                .get("indices")
                .unwrap_or(&p["attributes"]["POSITION"])
                .as_u64()
                .ok_or(bad)?;
            let count = doc["accessors"][key as usize]["count"]
                .as_u64()
                .filter(|n| *n >= 3 && *n <= 60_000)
                .ok_or("Vérifie le plafond de 20 000 triangles par maillage.")?;
            triangles += match p["mode"].as_u64().unwrap_or(4) {
                4 if count % 3 == 0 => count / 3,
                5 | 6 => count - 2,
                _ => return Err(bad.into()),
            };
            if triangles > 20000 {
                return Err("Découpe le maillage qui dépasse 20 000 triangles.".into());
            }
        }
    }
    Ok(())
}
fn content(bytes: &[u8]) -> Result<(&'static str, &'static str, &'static str)> {
    if bytes.starts_with(b"glTF\x02\x00\x00\x00") {
        mesh_budget(bytes)?;
        Ok(("Model", "model/gltf-binary", "glb"))
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok(("Image", "image/png", "png"))
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Ok(("Image", "image/jpeg", "jpg"))
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") {
        Ok(("Audio", "audio/wav", "wav"))
    } else {
        Err("Fichier GLB, PNG, JPEG ou WAV requis.".into())
    }
}
fn read_local(root: &str, relative: &str) -> Result<(String, Vec<u8>)> {
    let dir = engine::project(root)?;
    let rel = Path::new(relative);
    if !rel
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
        || relative.contains(':')
    {
        return Err("Chemin relatif au projet requis.".into());
    }
    let path = dir
        .join(rel)
        .canonicalize()
        .map_err(|_| "Fichier absent.")?;
    if !path.starts_with(&dir) || !path.is_file() {
        return Err("Fichier hors projet.".into());
    }
    let mut bytes = Vec::new();
    const MAX: u64 = 20 * 1024 * 1024;
    File::open(&path)
        .map_err(|_| "Fichier illisible.")?
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Lecture impossible.")?;
    if bytes.len() as u64 > MAX {
        return Err("Fichier supérieur à 20 Mo.".into());
    }
    Ok((path.to_string_lossy().to_string(), bytes))
}
fn number(args: &Value) -> Result<u64> {
    args["id"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .filter(|n| *n > 0)
        .ok_or("Identifiant Roblox invalide.".into())
}
pub fn run(action: &str, args: &Value, approve: impl FnOnce(Value) -> Result<()>) -> Result<Value> {
    let upload = action == "roblox_upload";
    let (key, user, label) = session(|s| {
        if (upload && !s.upload) || (!upload && !s.read) {
            return Err("Autorisation non accordée. Vérifie ton profil Roblox.".into());
        }
        Ok((s.key, s.user.clone(), s.label.clone()))
    })?;
    let client = Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(40))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "HTTPS indisponible.")?;
    let (request, summary) = if upload {
        let title = args["name"]
            .as_str()
            .map(str::trim)
            .filter(|s| {
                !s.is_empty() && s.chars().count() <= 50 && !s.chars().any(|c| c.is_control())
            })
            .ok_or("Nom requis, 50 caractères au maximum.")?;
        let (path, bytes) = read_local(
            args["project"].as_str().ok_or("Projet requis.")?,
            args["file"].as_str().ok_or("Fichier requis.")?,
        )?;
        let (kind, mime, ext) = content(&bytes)?;
        let summary = json!({"action":"upload","target":label,"title":title,"path":path,"bytes":bytes.len(),"kind":kind});
        let metadata = json!({"assetType":kind,"displayName":title,"description":"Créé avec VibeForge","creationContext":{"creator":{"userId":user}}});
        // Only these bytes can be sent after approval, even if the file changes.
        let part = Part::bytes(bytes)
            .file_name(format!("creation.{ext}"))
            .mime_str(mime)
            .map_err(|_| "Format refusé.")?;
        (
            client.post(format!("{API}/assets/v1/assets")).multipart(
                Form::new()
                    .text("request", metadata.to_string())
                    .part("fileContent", part),
            ),
            summary,
        )
    } else {
        let (path, title) = match args["kind"].as_str() {
            Some("universe") => (
                format!("/cloud/v2/universes/{}", number(args)?),
                "Expérience",
            ),
            Some("asset") => (format!("/assets/v1/assets/{}", number(args)?), "Création"),
            Some("operation") => {
                let id = args["id"]
                    .as_str()
                    .filter(|s| {
                        !s.is_empty()
                            && s.len() < 120
                            && s.bytes()
                                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                    })
                    .ok_or("Identifiant d’opération invalide.")?;
                (format!("/assets/v1/operations/{id}"), "Suivi de l’import")
            }
            _ => return Err("Type de ressource invalide.".into()),
        };
        (
            client.get(format!("{API}{path}")),
            json!({"action":"read","target":label,"title":title,"path":path}),
        )
    };
    approve(summary)?;
    let access = session(|s| {
        if s.key == key {
            Ok(s.access.clone())
        } else {
            Err("Compte modifié, demande annulée.".into())
        }
    })?;
    let data = fetch(request.bearer_auth(access))?;
    if upload {
        return Ok(
            json!({"submitted":true,"operation":data["path"],"done":data["done"],"response":data["response"],"error":data["error"]}),
        );
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_network_when_denied() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().simple().to_string());
        std::fs::create_dir(&dir).unwrap();
        let root = dir.to_str().unwrap();
        assert!(read_local(root, "../bad").is_err());
        assert!(content(b"not an image").is_err());
        std::fs::write(dir.join("test.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        let args = json!({"project":root,"name":"Test","file":"test.png"});
        let profile = json!({"id":"42","username":"Test"});
        grant("local-test", 60, &profile, true, false);
        assert!(run("roblox_upload", &args, |_| panic!()).is_err());
        grant("local-test", 60, &profile, true, true);
        assert_eq!(
            run("roblox_upload", &args, |preview| {
                assert_eq!(preview["bytes"], 8);
                Err("refus".into())
            })
            .unwrap_err(),
            "refus"
        );
        assert!(
            run("roblox_read", &json!({"kind":"asset","id":"123"}), |_| {
                logout();
                Ok(())
            })
            .is_err()
        );
        std::fs::remove_dir_all(dir).unwrap()
    }
}
#[cfg(test)]
#[test]
fn verify_actual_triangle_budget() {
    let a = json!({"resolution":120,"water":0.24,"seed":89});
    let tmp = std::env::temp_dir().join(Uuid::new_v4().simple().to_string());
    std::fs::create_dir(&tmp).unwrap();
    let p = tmp.to_str().unwrap();
    let asset = engine::generate(p, "world", a).unwrap();
    let bytes = engine::asset_bytes(p, &asset.id).unwrap();
    assert_eq!(asset.payload["triangles"], 28802);
    assert_eq!(asset.payload["meshes"], 2);
    assert!(mesh_budget(&bytes).is_ok());
    assert!(mesh_budget(&bytes[..22]).is_err());
    for count in [60003, 90000] {
        let mut bad = bytes.clone();
        let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let mut doc: Value = serde_json::from_slice(&bad[20..20 + json_len]).unwrap();
        let first = &doc["meshes"][0]["primitives"][0];
        let index = first
            .get("indices")
            .unwrap_or(&first["attributes"]["POSITION"])
            .as_u64()
            .unwrap() as usize;
        doc["accessors"][index]["count"] = json!(count);
        let raw = serde_json::to_vec(&doc).unwrap();
        bad.truncate(20);
        bad.extend(&raw);
        bad[12..16].copy_from_slice(&(raw.len() as u32).to_le_bytes());
        bad[8..12].copy_from_slice(&((20 + raw.len()) as u32).to_le_bytes());
        assert!(mesh_budget(&bad).is_err());
    }
    std::fs::remove_dir_all(tmp).unwrap();
}
