use crate::{
    engine::{self, Result},
    sync,
};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub fn insert_data(root: &str, id: &str) -> Result<(&'static str, Value)> {
    let data = engine::assets(root)?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or("Asset introuvable")?;
    let name = match data.kind.as_str() {
        "2d" => "create_ui",
        "animation" => "create_animation",
        "vfx" => "create_vfx",
        _ => return Err("Importer ce fichier GLB ou WAV depuis Studio".into()),
    };
    Ok((name, data.payload))
}
fn call(root: &str, method: &str, args: Value) -> Result<Value> {
    if let Some(kind) = method.strip_prefix("forge_") {
        let a = engine::generate(root, kind, args)?;
        return Ok(
            json!({"id":a.id,"name":a.name,"kind":a.kind,"path":format!(".vibeforge/assets/{}",a.file),"bytes":a.bytes,"meshes":a.payload.get("meshes"),"triangles":a.payload.get("triangles"),"materials":a.payload.get("materials")}),
        );
    }
    if method == "list_assets" {
        return Ok(Value::Array(
            engine::assets(root)?
                .into_iter()
                .map(|a| json!({"id":a.id,"name":a.name,"kind":a.kind,"file":a.file}))
                .collect(),
        ));
    }
    if method == "insert_asset" {
        let (name, payload) = insert_data(root, args["id"].as_str().ok_or("ID requis")?)?;
        return sync::remote(name, payload);
    }
    if method == "studio_status" {
        return Ok(sync::remote(method, args)
            .unwrap_or(json!({"running":false,"connected":false,"writes":false})));
    }
    if method == "roblox_upload" {
        if !args.is_object() {
            return Err("Arguments invalides".into());
        }
        let mut args = args;
        args["project"] = json!(root);
        return sync::remote(method, args);
    }
    sync::remote(method, args)
}
pub fn serve(root: &str) {
    let tools: Value = serde_json::from_str(include_str!("tools.json")).unwrap();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(|x| x.ok()) {
        let Ok(m) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(id) = m.get("id") else { continue };
        let p = &m["params"];
        let mut result = json!({"jsonrpc":"2.0","id":id});
        match m["method"].as_str().unwrap_or("") {
            "initialize" => {
                let v = match p["protocolVersion"].as_str() {
                    Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18")) => v,
                    _ => "2025-11-25",
                };
                result["result"] = json!({"protocolVersion":v,"capabilities":{"tools":{}},"serverInfo":{"name":"vibeforge","version":"2.0.0-alpha.5"},"instructions":"Use forge_* directly to create local assets from natural language. For original work prefer custom parts, elements, tracks, emitters, layers or notes over presets. Use metres for GLB geometry. Look at list_assets before reusing outputs. Call studio_status before Studio actions. Use studio_native with discover for actual Studio tool schemas, then list_roblox_studios. Only operate on the selected instance. Verify test results against console and captures. Do not retry denied actions. Use insert_asset for UI, animation and VFX. Use roblox_read by ID and roblox_upload only when asked. Explain the confirmation prompt in VibeForge. Upload returns an operation, not a published game. Never retry a submission automatically. Report the actual result."});
            }
            "ping" => result["result"] = json!({}),
            "tools/list" => result["result"] = json!({"tools":tools}),
            "tools/call" => {
                let name = p["name"].as_str().unwrap_or("");
                let args = p.get("arguments").cloned().unwrap_or(json!({}));
                let value = if tools.as_array().unwrap().iter().any(|t| t["name"] == name) {
                    call(root, name, args)
                } else {
                    Err("Outil inconnu".into())
                };
                if name == "studio_native" {
                    if let Ok(v) = &value {
                        if v["content"].is_array() {
                            result["result"] = v.clone();
                            if writeln!(out, "{result}").and_then(|_| out.flush()).is_err() {
                                break;
                            }
                            continue;
                        }
                    }
                }
                let failed = value.is_err();
                let text = match value {
                    Ok(v) => v.to_string(),
                    Err(e) => e,
                };
                result["result"] =
                    json!({"content":[{"type":"text","text":text}],"isError":failed});
            }
            _ => result["error"] = json!({"code":-32601,"message":"Method not found"}),
        }
        if writeln!(out, "{result}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generate_then_insert() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir(&dir).unwrap();
        let root = dir.to_str().unwrap();
        let a = call(root, "forge_2d", json!({"preset":"menu"})).unwrap();
        let (action, data) = insert_data(root, a["id"].as_str().unwrap()).unwrap();
        assert_eq!(action, "create_ui");
        assert_eq!(data["preset"], "menu");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
