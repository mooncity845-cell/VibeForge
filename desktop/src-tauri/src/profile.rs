//! Studio identity or explicit, scoped Roblox browser authorization.
use crate::engine::Result;
use base64::prelude::{Engine, BASE64_URL_SAFE_NO_PAD};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use tiny_http::{Method, Response, Server};
use url::Url;
use uuid::Uuid;

const REDIRECT: &str = "http://localhost:49175/oauth/callback";
const AUTH: &str = "https://apis.roblox.com/oauth/v1/authorize";
const TOKEN: &str = "https://apis.roblox.com/oauth/v1/token";
const INFO: &str = "https://apis.roblox.com/oauth/v1/userinfo";
static ATTEMPT: AtomicU64 = AtomicU64::new(0);

pub fn configured() -> Option<&'static str> {
    option_env!("ROBLOX_CLIENT_ID")
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}
pub fn cancel() {
    crate::cloud::logout();
    ATTEMPT.fetch_add(1, Ordering::SeqCst);
}
pub fn begin() -> u64 {
    ATTEMPT.fetch_add(1, Ordering::SeqCst) + 1
}
fn current(n: u64) -> Result<()> {
    if n == ATTEMPT.load(Ordering::SeqCst) {
        Ok(())
    } else {
        Err("Association annulée.".into())
    }
}
fn receive(server: &Server, n: u64, start: Instant) -> Result<tiny_http::Request> {
    while start.elapsed() < Duration::from_secs(120) {
        current(n)?;
        if let Some(req) = server
            .recv_timeout(Duration::from_millis(150))
            .map_err(|_| "Réception impossible.")?
        {
            return Ok(req);
        }
    }
    Err("Délai dépassé. Relance la connexion.".into())
}
pub fn fetch(request: RequestBuilder) -> Result<Value> {
    let mut res = request
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|_| "Roblox ne répond pas ou a refusé la demande.")?;
    let mut bytes = Vec::new();
    (&mut res)
        .take(131073)
        .read_to_end(&mut bytes)
        .map_err(|_| "Lecture du profil impossible.")?;
    if bytes.len() > 131072 {
        return Err("Réponse trop longue.".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "Réponse Roblox invalide.".into())
}
fn picture(s: &str) -> Option<String> {
    let u = Url::parse(s).ok()?;
    (u.scheme() == "https"
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.host_str()?.ends_with(".rbxcdn.com"))
    .then(|| u.to_string())
}
fn identity(v: &Value, id: u64, from: &str) -> Result<Value> {
    let username = v["preferred_username"]
        .as_str()
        .or_else(|| v["name"].as_str())
        .filter(|s| !s.is_empty())
        .ok_or("Pseudo introuvable.")?;
    if id == 0 {
        return Err("Compte Roblox non connecté.".into());
    }
    let display = v["displayName"]
        .as_str()
        .or_else(|| v["nickname"].as_str())
        .unwrap_or(username);
    Ok(
        json!({"id":id.to_string(),"username":username,"display":display,"avatar":v["picture"].as_str().and_then(picture),"source":from}),
    )
}
fn thumbnail(client: &Client, id: u64) -> Option<String> {
    let data=fetch(client.get(format!("https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds={id}&size=150x150&format=Png&isCircular=false"))).ok()?;
    let item = &data["data"][0];
    if item["targetId"] != id || item["state"] != "Completed" {
        return None;
    }
    picture(item["imageUrl"].as_str()?)
}
fn studio_link(n: u64) -> Result<u64> {
    let (ticket, proof) = crate::sync::profile_keys()?;
    let local = Server::http(("127.0.0.1", 49174))
        .map_err(|_| "Le port local 49174 est occupé. Réessaie dans un instant.")?;
    let start = Instant::now();
    loop {
        let req = receive(&local, n, start)?;
        if req.method() != &Method::Post
            || req.headers().iter().any(|h| h.field.equiv("Origin"))
            || !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("X-VibeForge-Profile") && h.value.as_str() == ticket)
        {
            let _ = req.respond(Response::empty(403));
            continue;
        }
        if req.url() == "/ready" {
            let _ = req.respond(Response::from_string(proof.clone()));
            continue;
        }
        if let Some(id) = req
            .url()
            .strip_prefix("/profile/")
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|id| *id > 0)
        {
            let _ = req.respond(Response::from_string(proof));
            return Ok(id);
        }
        let _ = req.respond(Response::empty(400));
    }
}
fn pkce(s: &str) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(s.as_bytes()))
}
fn authorization(id: &str, state: &str, verifier: &str, scopes: &str) -> Url {
    let mut u = Url::parse(AUTH).unwrap();
    u.query_pairs_mut().extend_pairs([
        ("client_id", id),
        ("response_type", "code"),
        ("redirect_uri", REDIRECT),
        ("scope", scopes),
        ("state", state),
        ("code_challenge", &pkce(verifier)),
        ("code_challenge_method", "S256"),
    ]);
    u
}
#[cfg(windows)]
fn browse(url: Url) -> Result<()> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let text: Vec<u16> = url.as_str().encode_utf16().chain([0]).collect();
    // Only the fixed Roblox HTTPS authorization endpoint is ever opened.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            text.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Impossible d’ouvrir le navigateur Windows.".into())
    } else {
        Ok(())
    }
}
#[cfg(not(windows))]
fn browse(_: Url) -> Result<()> {
    Err("Windows requis.".into())
}
fn callback(path: &str, state: &str) -> Option<Result<String>> {
    let query = path.strip_prefix("/oauth/callback?")?;
    let params: Vec<_> = url::form_urlencoded::parse(query.as_bytes()).collect();
    let single = |key: &str| {
        let mut v = params.iter().filter(|(k, _)| k == key);
        let x = v.next()?.1.to_string();
        (v.next().is_none() && !x.is_empty()).then_some(x)
    };
    if single("state").as_deref() != Some(state) {
        return None;
    }
    if params.iter().any(|(k, _)| k == "error") {
        return Some(Err("Autorisation Roblox refusée.".into()));
    }
    Some(single("code").ok_or("Code Roblox absent.".into()))
}
fn oauth(client: &Client, n: u64, client_id: &str, read: bool, upload: bool) -> Result<Value> {
    let id = configured().unwrap_or(client_id.trim());
    if id.is_empty() || id.len() > 40 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Identifiant client public Roblox requis.".into());
    }
    let mut scopes = "openid profile".to_string();
    if read {
        scopes.push_str(" universe:read")
    }
    if read || upload {
        scopes.push_str(" asset:read")
    }
    if upload {
        scopes.push_str(" asset:write")
    }
    let local =
        Server::http(("127.0.0.1", 49175)).map_err(|_| "Le port de retour Roblox est occupé.")?;
    let state = Uuid::new_v4().simple().to_string();
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    browse(authorization(id, &state, &verifier, &scopes))?;
    let start = Instant::now();
    let code = loop {
        let req = receive(&local, n, start)?;
        if req.method() == &Method::Get
            && req
                .headers()
                .iter()
                .any(|h| h.field.equiv("Host") && h.value.as_str() == "localhost:49175")
        {
            if let Some(code) = callback(req.url(), &state) {
                let _ = req.respond(
                    Response::from_string(
                        "Retourne dans VibeForge pour voir le résultat de la connexion.",
                    )
                    .with_header(
                        tiny_http::Header::from_bytes("Cache-Control", "no-store").unwrap(),
                    ),
                );
                break code?;
            }
        }
        let _ = req.respond(Response::empty(400));
    };
    drop(local);
    current(n)?;
    let tokens = fetch(client.post(TOKEN).form(&[
        ("client_id", id),
        ("redirect_uri", REDIRECT),
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("code_verifier", &verifier),
    ]))?;
    let access = tokens["access_token"]
        .as_str()
        .ok_or("Autorisation invalide.")?;
    let info = fetch(client.get(INFO).bearer_auth(access))?;
    let uid = info["sub"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or("Identifiant Roblox manquant.")?;
    let mut user = identity(&info, uid, "web")?;
    let granted = tokens["scope"].as_str().unwrap_or(&scopes);
    let has = |k: &str| granted.split_whitespace().any(|s| s == k);
    let read = read && has("universe:read") && has("asset:read");
    let upload = upload && has("asset:write");
    let seconds = tokens["expires_in"].as_u64().unwrap_or(900).min(86400);
    user["read"] = json!(read);
    user["upload"] = json!(upload);
    user["lifetime"] = json!(seconds);
    current(n)?;
    crate::cloud::grant(access, seconds, &user, read, upload);
    Ok(user)
}
pub fn link(web: bool, n: u64, client_id: String, read: bool, upload: bool) -> Result<Value> {
    current(n)?;
    crate::cloud::logout();
    let client = Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(9))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Connexion HTTPS indisponible.")?;
    let mut profile = if web {
        oauth(&client, n, &client_id, read, upload)?
    } else {
        let id = studio_link(n)?;
        current(n)?;
        let data = fetch(client.get(format!("https://users.roblox.com/v1/users/{id}")))?;
        if data["id"] != id {
            return Err("Identifiant Roblox inattendu.".into());
        }
        identity(&data, id, "studio")?
    };
    if profile["avatar"].is_null() {
        let id = profile["id"]
            .as_str()
            .and_then(|x| x.parse().ok())
            .ok_or("Profil invalide.")?;
        profile["avatar"] = json!(thumbnail(&client, id))
    }
    current(n)?;
    Ok(profile)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_login_is_profile_only() {
        let v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(pkce(v), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let u = authorization("123", "test", v, "openid profile");
        assert!(u.as_str().contains("scope=openid+profile"));
        assert!(!u.as_str().contains(v));
        assert!(callback("/oauth/callback?code=one&state=bad", "ok").is_none());
        assert!(callback("/oauth/callback?code=one&state=ok&state=bad", "ok").is_none());
        assert!(callback("/oauth/callback?error=denied&state=ok", "ok")
            .unwrap()
            .is_err());
        assert_eq!(
            callback("/oauth/callback?code=one&state=ok", "ok")
                .unwrap()
                .unwrap(),
            "one"
        );
    }
    #[test]
    fn only_public_data_and_roblox_images() {
        let profile=identity(&json!({"preferred_username":"Tester","nickname":"Test","secret":"test","picture":"https://tr.rbxcdn.com/x"}),42,"web").unwrap();
        assert_eq!(profile["display"], "Test");
        assert!(profile.get("secret").is_none());
        assert!(profile["avatar"].is_string());
        assert!(identity(&json!({"name":"tester"}), 0, "studio").is_err());
        for url in [
            "https://tr.rbxcdn.com.invalid/x",
            "http://tr.rbxcdn.com/x",
            "https://tr.rbxcdn.com@evil.com/",
        ] {
            assert!(picture(url).is_none())
        }
    }
}
