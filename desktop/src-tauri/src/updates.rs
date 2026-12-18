//! Public v2 channel. Only a signed manifest can authorize a Windows installer.
//! No URLs, commands or filesystem paths are accepted from the webview or release notes.
use crate::engine::Result;
use reqwest::{blocking::Client, redirect::Policy};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sigstore_verify::{
    trust_root::{TrustedRoot, SIGSTORE_PRODUCTION_TRUSTED_ROOT},
    types::Bundle,
    VerificationPolicy,
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
const REPO: &str = "mooncity845-cell/VibeForge";
const IDENTITY: &str =
    "https://github.com/mooncity845-cell/VibeForge/.github/workflows/v2.yml@refs/heads/v2";
const ISSUER: &str = "https://token.actions.githubusercontent.com";
const PREFIX: &str = "2.0.0-alpha.";
const CAP: u64 = 32 * 1024 * 1024;
const MANIFEST: &str = "update.json";
const PROOF: &str = "update.sigstore.json";
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Manifest {
    channel: String,
    version: String,
    bytes: u64,
    sha256: String,
    commit: String,
}
#[derive(Default)]
pub struct Updater(Mutex<Option<Manifest>>);

fn version(s: &str) -> Option<u32> {
    let n = s.strip_prefix(PREFIX)?;
    let value = n.parse::<u32>().ok()?;
    (value.to_string() == n && value > 0).then_some(value)
}
fn hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn installer(v: &str) -> String {
    format!("VibeForge_{v}_x64-setup.exe")
}
fn manifest(data: &[u8], expected: &str) -> Result<Manifest> {
    let m: Manifest =
        serde_json::from_slice(data).map_err(|_| "Descriptif de mise à jour illisible.")?;
    if m.channel != "v2-windows-x64"
        || version(expected).is_none()
        || m.version != expected
        || !hex(&m.sha256, 64)
        || !hex(&m.commit, 40)
        || !(1..=CAP).contains(&m.bytes)
    {
        return Err("Version ou plateforme incorrecte.".into());
    }
    Ok(m)
}
fn signed(data: &[u8], proof: &[u8], expected: &str) -> Result<Manifest> {
    let invalid = "Signature Sigstore invalide. Installation bloquée.";
    let bundle =
        Bundle::from_json(std::str::from_utf8(proof).map_err(|_| invalid)?).map_err(|_| invalid)?;
    let root = TrustedRoot::from_json(SIGSTORE_PRODUCTION_TRUSTED_ROOT).map_err(|_| invalid)?;
    let policy = VerificationPolicy::new(IDENTITY, ISSUER);
    let result = sigstore_verify::verify(data, &bundle, &policy, &root)
        .map_err(|e| format!("{invalid} {e}"))?;
    if !result.certificate_verified()
        || !result.identity_policy_checked()
        || !result.tlog_verified()
        || !result.sct_verified()
    {
        return Err(invalid.into());
    }
    manifest(data, expected)
}
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn verify_bytes(m: &Manifest, bytes: &[u8]) -> Result<()> {
    if bytes.len() as u64 != m.bytes || !bytes.starts_with(b"MZ") || digest(bytes) != m.sha256 {
        return Err("Fichier incomplet ou modifié. Installation bloquée.".into());
    }
    Ok(())
}
fn local(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let info = path.symlink_metadata().map_err(|_| "Fichier absent.")?;
    if !info.is_file() || info.len() > limit {
        return Err("Fichier de mise à jour non conforme.".into());
    }
    collect(
        fs::File::open(path).map_err(|_| "Lecture impossible.")?,
        limit,
        |_| {},
    )
}
pub fn validate_package(dir: &Path) -> Result<()> {
    let v = env!("CARGO_PKG_VERSION");
    let m = signed(
        &local(&dir.join(MANIFEST), 16384)?,
        &local(&dir.join(PROOF), 262144)?,
        v,
    )?;
    verify_bytes(&m, &local(&dir.join(installer(v)), m.bytes)?)
}
fn collect(mut source: impl Read, limit: u64, mut progress: impl FnMut(u64)) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut buf = [0u8; 32768];
    loop {
        let n = source
            .read(&mut buf)
            .map_err(|_| "Téléchargement interrompu.")?;
        if n == 0 {
            break;
        }
        if bytes.len() as u64 + n as u64 > limit {
            return Err("Téléchargement trop volumineux.".into());
        }
        bytes.extend_from_slice(&buf[..n]);
        progress(bytes.len() as u64);
    }
    Ok(bytes)
}
fn allowed(url: &url::Url) -> bool {
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "api.github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}
fn client() -> Result<Client> {
    Client::builder()
        .user_agent("VibeForge-Windows-Updater")
        .https_only(true)
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(90))
        .redirect(Policy::custom(|a| {
            if a.previous().len() < 5 && allowed(a.url()) {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()
        .map_err(|_| "Connexion sécurisée indisponible.".into())
}
fn fetch(c: &Client, url: &str, limit: u64, progress: impl FnMut(u64)) -> Result<Vec<u8>> {
    let response = c
        .get(url)
        .send()
        .map_err(|_| "GitHub inaccessible. Réessaie plus tard.")?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub indisponible ({}).",
            response.status().as_u16()
        ));
    }
    if response.content_length().is_some_and(|s| s > limit) {
        return Err("Taille de téléchargement incorrecte.".into());
    }
    collect(response, limit, progress)
}
fn releases(entries: &Value) -> Result<Vec<Value>> {
    let mut out = vec![];
    for r in entries.as_array().ok_or("Canal GitHub illisible.")? {
        if r["draft"] != false {
            continue;
        }
        let Some(v) = r["tag_name"]
            .as_str()
            .and_then(|s| s.strip_prefix("vf-win-"))
        else {
            continue;
        };
        let Some(build) = version(v) else { continue };
        let Some(assets) = r["assets"].as_array() else {
            continue;
        };
        if ![MANIFEST, PROOF, &installer(v)].iter().all(|name| {
            assets
                .iter()
                .any(|a| a["name"] == *name && a["state"] == "uploaded")
        }) {
            continue;
        }
        let note = r["body"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(700)
            .collect::<String>();
        out.push(json!({"build":build,"version":v,"notes":note,"date":r["published_at"].as_str().unwrap_or("")}));
    }
    out.sort_by_key(|r| std::cmp::Reverse(r["build"].as_u64().unwrap()));
    out.truncate(8);
    Ok(out)
}
fn cache() -> Result<PathBuf> {
    let root = dirs::data_local_dir()
        .ok_or("Profil introuvable.")?
        .join("VibeForge2")
        .join("updates");
    fs::create_dir_all(&root).map_err(|_| "Impossible de créer le dossier de mise à jour.")?;
    Ok(root)
}
fn lock_cache(path: &Path) -> Result<fs::File> {
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(1);
    }
    opts.open(path)
        .map_err(|_| "Mise à jour indisponible. Relance la vérification.".into())
}
fn stage(dir: &Path, m: &Manifest, bytes: &[u8]) -> Result<()> {
    verify_bytes(m, bytes)?;
    let tmp = dir.join(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, dir.join("package.bin"))
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|_| "Écriture impossible. Vérifie l’espace libre.".into())
}
impl Updater {
    pub fn check(&self, mut notify: impl FnMut(Value)) -> Result<Value> {
        let mut guard = self.0.try_lock().map_err(|_| "Vérification en cours.")?;
        let current = version(env!("CARGO_PKG_VERSION")).ok_or("Canal de test indisponible.")?;
        let c = client()?;
        let data = fetch(
            &c,
            &format!("https://api.github.com/repos/{REPO}/releases?per_page=30"),
            2_000_000,
            |_| {},
        )?;
        let history =
            releases(&serde_json::from_slice(&data).map_err(|_| "Réponse GitHub invalide.")?)?;
        let Some(latest) = history
            .first()
            .filter(|v| v["build"].as_u64().unwrap() > current as u64)
        else {
            *guard = None;
            return Ok(json!({"history":history,"ready":false}));
        };
        let v = latest["version"].as_str().unwrap();
        let base = format!("https://github.com/{REPO}/releases/download/vf-win-{v}");
        let data = fetch(&c, &format!("{base}/{MANIFEST}"), 16384, |_| {})?;
        let proof = fetch(&c, &format!("{base}/{PROOF}"), 262144, |_| {})?;
        let m = signed(&data, &proof, v)?;
        let dir = cache()?;
        if !local(&dir.join("package.bin"), m.bytes).is_ok_and(|b| verify_bytes(&m, &b).is_ok()) {
            let mut percent = 0;
            notify(json!({"version":v,"percent":0}));
            let bytes = fetch(&c, &format!("{base}/{}", installer(v)), m.bytes, |n| {
                let p = 100 * n / m.bytes;
                if p > percent {
                    percent = p;
                    notify(json!({"version":v,"percent":p}))
                }
            })?;
            stage(&dir, &m, &bytes)?;
        }
        let info = json!({"history":history,"ready":true,"version":v,"bytes":m.bytes});
        *guard = Some(m);
        Ok(info)
    }
    #[cfg(windows)]
    pub fn launch(&self, requested: &str) -> Result<()> {
        let mut guard = self.0.try_lock().map_err(|_| "Vérification en cours.")?;
        let m = guard
            .as_ref()
            .filter(|m| {
                m.version == requested && version(&m.version) > version(env!("CARGO_PKG_VERSION"))
            })
            .ok_or("Aucune version plus récente vérifiée.")?;
        let dir = cache()?;
        let path = dir.join("package.bin");
        let lock = lock_cache(&path)?;
        let bytes = collect(lock, m.bytes, |_| {})?;
        verify_bytes(m, &bytes)?;
        // Never execute in Downloads or a project directory. Keep a read lock through spawn.
        let work = dir.join(format!("apply-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&work).map_err(|_| "Impossible de préparer la mise à jour.")?;
        let setup = work.join("setup.exe");
        let result = (|| -> Result<()> {
            let mut f = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&setup)
                .map_err(|_| "Installation impossible.")?;
            f.write_all(&bytes).map_err(|_| "Écriture impossible.")?;
            drop(f);
            let mut hold = lock_cache(&setup)?;
            verify_bytes(m, &collect(&mut hold, m.bytes, |_| {})?)?;
            std::process::Command::new(&setup)
                .current_dir(&work)
                .args(["/P", "/UPDATE", "/R"])
                .spawn()
                .map_err(|_| "Windows a refusé le lancement de la mise à jour.")?;
            drop(hold);
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(setup);
            let _ = fs::remove_dir(work);
        } else {
            let _ = fs::remove_file(path);
            *guard = None;
        }
        result
    }
}
// Remove only our old installer copies. Never walk into user directories.
pub fn cleanup() {
    let Some(dir) = dirs::data_local_dir().map(|p| p.join("VibeForge2").join("updates")) else {
        return;
    };
    let Ok(files) = dir.read_dir() else { return };
    for entry in files.flatten() {
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|s| s.strip_prefix("apply-")) else {
            continue;
        };
        if uuid::Uuid::parse_str(id).is_err() || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let p = entry.path();
        let _ = fs::remove_file(p.join("setup.exe"));
        let _ = fs::remove_dir(p);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn entry(n: u32) -> Value {
        let v = format!("{PREFIX}{n}");
        json!({"tag_name":format!("vf-win-{v}"),"draft":false,"body":"Note","assets":([MANIFEST,PROOF,&installer(&v)].map(|name|json!({"state":"uploaded","name":name})))})
    }
    #[test]
    fn selects_complete_newest_before_display() {
        let mut draft = entry(20);
        draft["draft"] = json!(true);
        let mut partial = entry(21);
        partial["assets"][0]["state"] = json!("new");
        let list = releases(&json!([entry(9),draft,partial,entry(12),{"tag_name":"v3"}])).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["build"], 12);
        assert_eq!(version("2.0.0-alpha.07"), None);
        assert_eq!(version("2.0.0-alpha.7/abc"), None);
    }
    #[test]
    fn signature_digest_and_cache_fail_closed() {
        let v = "2.0.0-alpha.8";
        let bytes = b"MZtest";
        let data=serde_json::to_vec(&json!({"channel":"v2-windows-x64","version":v,"bytes":6,"sha256":digest(bytes),"commit":"a".repeat(40)})).unwrap();
        assert!(signed(&data, b"{}", v).is_err());
        assert!(manifest(&data, "2.0.0-alpha.9").is_err());
        let m = manifest(&data, v).unwrap();
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        stage(&dir, &m, bytes).unwrap();
        assert!(stage(&dir, &m, b"MZfail").is_err());
        assert_eq!(local(&dir.join("package.bin"), 6).unwrap(), bytes);
        assert!(collect(bytes.as_slice(), 5, |_| {}).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn github_redirects_are_restricted() {
        for (u, good) in [
            ("https://release-assets.githubusercontent.com/abc", true),
            ("https://github.com.attacker.test", false),
            ("http://github.com", false),
            ("https://github.com:123", false),
        ] {
            assert_eq!(allowed(&url::Url::parse(u).unwrap()), good)
        }
    }
}
