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
const BUILD_GUIDE: &str = "Local forge_* generators and list_assets work independently. When studio_status.connected is true, use survey_scene on protocol 5+ or scene_context and inspect_scene on older connections, then search_scene and inspect_objects as needed. For approved builds use create_parts, insert_asset for UI/animation/VFX and audit_scene. Check writes and studioAll. When studioAll is true use exact IDs directly without asking to pin or confirm. The app handles approvals. Use apply_script to compile and sync a real project file. Never override a refusal. GLB/WAV files need separate import.";
const WITHOUT_NATIVE: &str = "Only the official Studio tools are unavailable. Continue the requested work using VibeForge. Skip native Toolbox, automatic playtest and screenshots. Report what remains untested.";

fn capabilities(mut status: Value, detected: bool) -> Value {
    status["nativeDetected"] = json!(detected);
    status["workflow"] = json!(BUILD_GUIDE);
    if detected && status["connected"] != true {
        status["nativeNote"]=json!("The plugin is offline or disabled. Use studio_native discover, then list_roblox_studios with permission. Check the studio_id and use the supported native tools independently. No automatic transfers or execution.");
    }
    if !detected {
        status["nativeNote"] = json!(WITHOUT_NATIVE);
    }
    status
}

fn no_native(reason: &str) -> Value {
    json!({
        "isError":false,
        "content":[{"type":"text","text":"[]"},{"type":"text","text":format!("{reason}\n{WITHOUT_NATIVE}\n{BUILD_GUIDE}")}],
        "structuredContent":{"available":false,"tools":[],"reason":reason,"workflow":BUILD_GUIDE}
    })
}

fn call(root: &str, method: &str, args: Value) -> Result<Value> {
    match method {
        "link_assets" => {
            let mut data = args;
            if !data.is_object() {return Err("Liaison invalide".into())}
            if data["kind"]=="poster" {
                let (kind,payload)=insert_data(root,data["id"].as_str().ok_or("ID 2D requis")?)?;
                if kind!="create_ui" {return Err("Affiche 2D requise".into())}
                data["poster"]=payload;
            }
            return sync::remote_for(root,method,data)
        }
        "refine_asset" => {
            let mut receipt=engine::refine::run(root,&args)?;
            if args["preview"]==true && receipt["saved"]==true &&
                matches!(receipt["engine"].as_str(),Some("3d"|"world")) {
                let views=sync::remote_for(root,"preview_model",
                    json!({"project":root,"id":receipt["id"],"kind":receipt["engine"]}));
                match views {
                    Ok(mut result) if result["content"].as_array().is_some_and(|v|
                        v.iter().any(|c|c["type"]=="image"))=>{
                        receipt["preview"]=json!("local");
                        result["content"].as_array_mut().unwrap().insert(0,json!({"type":"text","text":receipt.to_string()}));
                        result["structuredContent"]=receipt;
                        return Ok(result)
                    }
                    Ok(_)=>receipt["previewError"]=json!("Aucune vue disponible"),
                    Err(e)=>receipt["previewError"]=json!(e),
                }
            }
            return Ok(receipt)
        }
        "agent_context" => return Ok(crate::context::snapshot(root,args["details"]==true)),
        "engine_registry" => return crate::context::lookup(&args),
        "studio_native" if args["tool"] == "discover" => {
            if crate::setup::info()["mcp"] != true {
                return Ok(no_native("Studio MCP not detected."));
            }
            return Ok(sync::remote_for(root, method, args).unwrap_or_else(|error| no_native(&error)));
        }
        "studio_native" if args["tool"] == "playtest" => {
            return Err("Utilise studio_playtest pour un scénario".into())
        }
        "check_luau" => {
            let source = args["source"]
                .as_str()
                .filter(|s| !s.trim().is_empty() && s.len() <= 100000)
                .ok_or("Source Luau vide ou trop longue")?;
            return sync::remote_for(root, method, json!({"project":root,"source":source}));
        }
        "preview_model" => {
            let asset = engine::assets(root)?
                .into_iter()
                .find(|a| args["id"] == a.id && matches!(a.kind.as_str(), "3d" | "world"))
                .ok_or("Choisis un modèle ou terrain local")?;
            return sync::remote_for(root, 
                method,
                json!({"project":root,"id":asset.id,"kind":asset.kind}),
            );
        }
        "consult_expert" => {
            return crate::expertise::consult(args["specialty"].as_str().unwrap_or(""))
        }
        "simulate_economy" => return crate::expertise::simulate(&args),
        "audit_project" => return crate::expertise::audit(root),
        "review_checklist" => return sync::remote_for(root, method, json!({"project":root})),
        "studio_playtest" => {
            return sync::remote_for(root, 
                "studio_native",
                json!({"tool":"playtest","arguments":args,"project":root}),
            )
        }
        _ => (),
    }
    if method == "produce_scene" {
        return engine::production::run(root, args);
    }
    if let Some(kind) = method.strip_prefix("forge_") {
        let a = engine::generate(root, kind, args)?;
        return Ok(
            json!({"qc":a.payload["qc"],"exports":a.payload["exports"],"id":a.id,"name":a.name,"kind":a.kind,"path":format!(".vibeforge/assets/{}",a.file),"bytes":a.bytes,"meshes":a.payload.get("meshes"),"triangles":a.payload.get("triangles"),"materials":a.payload.get("materials"),"textures":a.payload.get("textures"),"hinges":a.payload.get("hinges"),"adjustments":a.payload.get("adjustments")}),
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
        return sync::remote_for(root, name, payload);
    }
    if method == "studio_status" {
        let status = sync::remote_for(root, method, args)
            .unwrap_or(json!({"running":false,"connected":false,"writes":false}));
        return Ok(capabilities(status, crate::setup::info()["mcp"] == true));
    }
    if method == "roblox_upload" {
        if !args.is_object() {
            return Err("Arguments invalides".into());
        }
        let mut args = args;
        args["project"] = json!(root);
        return sync::remote_for(root, method, args);
    }
    sync::remote_for(root, method, args)
}
pub const RULES: &str = include_str!("roblox-rules.md");
pub fn serve(root: &str) {
    use crate::context;
    use std::sync::{Arc,atomic::{AtomicBool, Ordering}};
    let tools: Value = serde_json::from_str(context::TOOLS).unwrap();
    // Only subscribed clients incur polling. A notification never sends project data.
    let subscribed=Arc::new(AtomicBool::new(false));
    let mut watcher=false;
    let mut last_plan: Option<Value> = None;
    let mut attempts = 0;
    let mut out = std::io::stdout();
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
                result["result"] = json!({"protocolVersion":v,"capabilities":{"tools":{},"resources":{"subscribe":true},"prompts":{}},"serverInfo":{"name":"vibeforge","version":env!("CARGO_PKG_VERSION")},"instructions":context::instructions(root)});
            }
            "resources/list" => {
                let mut listing=crate::expertise::protocol("resources/list",p).unwrap();
                listing["resources"].as_array_mut().unwrap().push(json!({"uri":context::URI,"name":"Agent Context","mimeType":"application/json"}));
                result["result"]=listing;
            }
            "resources/read" if p["uri"]==context::URI=>{
                result["result"]=json!({"contents":[{"uri":context::URI,"mimeType":"application/json","text":context::snapshot(root,true).to_string()}]});
            }
            method @ ("resources/subscribe"|"resources/unsubscribe") if p["uri"]==context::URI=>{
                let enabled=method=="resources/subscribe";
                subscribed.store(enabled,Ordering::Release);
                if enabled && !watcher {
                    watcher=true;
                    let flag=subscribed.clone();
                    let path=root.to_owned();
                    std::thread::spawn(move || {
                        let mut previous=context::live(&path);
                        loop {
                            std::thread::sleep(std::time::Duration::from_secs(1));
                            if !flag.load(Ordering::Acquire) {continue}
                            let current=context::live(&path);
                            if current!=previous && flag.load(Ordering::Acquire) {
                                previous=current;
                                let event=json!({"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":context::URI}});
                                let mut stdout=std::io::stdout().lock();
                                if writeln!(stdout,"{event}").and_then(|_|stdout.flush()).is_err(){break}
                            }
                        }
                    });
                }
                result["result"]=json!({});
            }
            method @ ("resources/read" | "prompts/list" | "prompts/get") => {
                match crate::expertise::protocol(method, p) {
                    Ok(v) => result["result"] = v,
                    Err(e) => result["error"] = json!({"code":-32602,"message":e}),
                }
            }
            "ping" => result["result"] = json!({}),
            "tools/list" => result["result"] = json!({"tools":tools}),
            "tools/call" => {
                let name = p["name"].as_str().unwrap_or("");
                let args = p.get("arguments").cloned().unwrap_or(json!({}));
                let value = if tools.as_array().unwrap().iter().any(|t| t["name"] == name) {
                    if name == "studio_playtest" {
                        if args["replay"] != true {
                            last_plan = Some(args);
                            attempts = 0
                        }
                        match last_plan.clone() {
                            Some(plan) if attempts < 3 => {
                                attempts += 1;
                                let r = call(root, name, plan);
                                if r.is_err() {
                                    last_plan = None
                                }
                                r
                            }
                            _ => {
                                Err("Scénario indisponible ou limite de deux reprises atteinte"
                                    .into())
                            }
                        }
                    } else {
                        call(root, name, args)
                    }
                } else {
                    Err("Outil inconnu".into())
                };
                if matches!(name, "studio_native" | "studio_playtest" | "preview_model" | "refine_asset") {
                    if let Ok(v) = &value {
                        if v["content"].is_array() {
                            result["result"] = v.clone();
                            if writeln!(out.lock(), "{result}").is_err() || out.flush().is_err() {
                                break;
                            }
                            continue;
                        }
                    }
                }
                let structured = value.as_ref().ok().filter(|v|v.is_object() && matches!(name,"agent_context"|"engine_registry"|"produce_scene"|"refine_asset")).cloned();
                let failed = value.is_err();
                let text = match value {
                    Ok(v) => v.to_string(),
                    Err(e) => e,
                };
                result["result"] =
                    json!({"content":[{"type":"text","text":text}],"isError":failed});
                if let Some(data)=structured {result["result"]["structuredContent"]=data;}
            }
            _ => result["error"] = json!({"code":-32601,"message":"Method not found"}),
        }
        if writeln!(out.lock(), "{result}").is_err() || out.flush().is_err() {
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

#[cfg(test)]
#[test]
fn no_native_keeps_the_plugin_and_permissions_separate() {
    let v = capabilities(
        json!({"connected":true,"writes":false,"session":"p"}),
        false,
    );
    assert_eq!(v["connected"], true);
    assert_eq!(v["writes"], false);
    assert_eq!(v["nativeDetected"], false);
    assert_eq!(v["session"], "p");
    let result = no_native("No helper");
    assert_eq!(result["structuredContent"]["available"], false);
    assert_eq!(result["structuredContent"]["tools"], json!([]));
    let msg = result["content"][1]["text"].as_str().unwrap();
    for tool in ["inspect_scene", "forge_*", "create_parts", "audit_scene"] {
        assert!(msg.contains(tool));
    }
}
