use super::*;
// Local, resumable batches. An agent may inspect the plan, then request one step at a time.
pub fn run(root: &str, a: Value) -> Result<Value> {
    let scene = s(&a, "scene", "");
    let profile = s(&a, "profile", "lite");
    if !matches!(profile, "lite" | "balanced" | "ultra") {
        return Err("Profil inconnu".into());
    }
    let stages = match scene {
        "signal" => "signalTower signalCliff signalPanel signalCrew signalFlare signalPass signalMusic",
        "miami" => "police lobbySign stationGround greeter beacon latch stationTheme",
        "h145" => "h145",
        "coast" => "coast",
        "city" => "coast police walk rain shower",
        "hospital" => "hospital",
        "hud" => "hud",
        "rescue" => "landing h145 walk rain shower rotor score hud",
        "cinematic" => "landing h145 landingPose dust rotor score",
        _ => return Err("Scène inconnue".into()),
    };
    let mut recipes: Value = serde_json::from_str(if scene=="signal" {include_str!("signal.json")} else {include_str!("collection.json")}).map_err(err)?;
    let intensity = n(&a, "intensity", 0.6, 0., 1.)?;
    let tonic = whole(&a, "tonic", 50, 36, 60)?;
    if scene=="signal" {
        recipes["signalMusic"]["harmony"]["tonic"]=json!(tonic);
        recipes["signalMusic"]["harmony"]["energy"]=json!(intensity);
        let density = (0.25+0.75*intensity)*if profile=="lite" {0.5} else {1.};
        recipes["signalFlare"]["plume"]["density"]=json!(density);
    }
    if stages.split_whitespace().any(|id| id=="score") {
    let mut notes = vec![];
    for (bar, base) in [0, 8, 3, 10].into_iter().enumerate() {
        for step in 0..8 {
            let pitch = tonic + base + [0, 7, 12, 15, 19, 15, 12, 7][step];
            notes.push(json!({"midi":pitch,"wave":"piano","start":bar*4,"length":3.92,"gain":0.14,"pan":-0.42}));
            if step % 2 == 0 || intensity > 0.45 {
                notes.push(json!({"midi":pitch+12,"wave":"pluck","start":bar as f32*4.+step as f32*0.5,"length":0.48,"gain":0.19+intensity*0.3,"pan":0.4}));
            }
        }
    }
    recipes["score"] = json!({"name":"Vent du large","bpm":120,"duration":8,"stereo":true,"room":0.28,"loop":true,"normalize":true,"notes":notes,"exportMidi":true});
    }
    let mut plan = vec![];
    let mut files = vec![];
    let step = a
        .get("step")
        .map(|_| whole(&a, "step", 0, 1, stages.split_whitespace().count()))
        .transpose()?;
    for (idx, id) in stages.split_whitespace().enumerate() {
        let kind = match id {
            "signalCliff" | "stationGround" | "landing" | "coast" => "world",
            "signalPanel" | "lobbySign" | "hud" => "2d",
            "signalCrew" | "greeter" | "walk" | "landingPose" => "animation",
            "signalFlare" | "beacon" | "rain" | "dust" => "vfx",
            "signalMusic" | "stationTheme" | "score" => "music",
            "signalPass" | "latch" | "rotor" | "shower" => "sfx",
            _ => "3d",
        };
        let mut input = recipes[id].take();
        if matches!(kind, "3d" | "world") {
            input["export"] = json!(a["export"] == true);
            input["textured"] = json!(profile != "lite");
            if kind == "world" {
                input["resolution"] = json!(match profile {
                    "lite" => 68,
                    "balanced" => 104,
                    _ => 136,
                });
                input["seed"] = json!(whole(&a, "seed", 89, 0, 100000)?);
            }
            if let Some(parts) = input["parts"].as_array_mut() {
                for p in parts {
                    if matches!(s(p, "shape", ""), "sphere" | "loft" | "cylinder") {
                        p["segments"] = json!(match profile {
                            "lite" => 12,
                            "balanced" => 24,
                            _ => 36,
                        });
                    }
                }
            }
        } else if matches!(kind, "music" | "sfx") {
            input["hd"] = json!(profile != "lite")
        }
        if kind == "vfx" && profile == "lite" && input.get("emitters").is_some() {
            for layer in input["emitters"].as_array_mut().unwrap() {
                layer["rate"] = json!((layer["rate"].as_f64().unwrap() * 0.5).max(1.));
            }
        }
        plan.push(json!({"output":input["name"],"step":idx+1,"engine":kind,"recipe":id}));
        if a["execute"] == true && step.is_none_or(|v| v == idx + 1) {
            let start = std::time::Instant::now();
            let asset = generate(root, kind, input)
                .map_err(|e| format!("Étape {} ({id}) : {e}", idx + 1))?;
            files.push(json!({"id":asset.id,"recipe":id,"kind":kind,"file":asset.file,"bytes":asset.bytes,"ms":start.elapsed().as_millis(),"exports":asset.payload["exports"],"checks":asset.payload["qc"]}));
        }
    }
    let layout = if scene=="miami" {
        json!({"front":"−Z • parking → auvent → accueil central","rooms":["hall et attente","bureaux latéraux","escalier et mezzanine","aile de service +Z • archives à gauche et vestiaires à droite"],
        "access":["entrée publique −Z","passage arrière x=3.05 z=7.37 largeur 2.4","sortie de service x=2.1 z=15 largeur 2.48"],
        "signs":["POLICE DEPARTMENT","RECEPTION   →"],"placement":"Unités GLB locales. Aligner le sol avant insertion. Les autres fichiers restent à associer dans Studio."})
    } else if scene=="signal" {
        json!({"front":"−Z • escalier du quai, poste vitré, phare côté −X",
            "placement":"GLB en mètres, origines centrées en XZ. Poser le dessous du quai à y=19.8 m sur le plateau (36 × 0.55) avant de convertir en studs.",
            "access":["Entrée du poste x=4, z=−2.09","Tour extérieure décorative"],
            "links":["Panneau à associer au mur du poste","Marche à affecter à un avatar R15","Survol déjà spatialisé en stéréo"]})
    } else {Value::Null};
    Ok(
        json!({"layout":layout,"scene":scene,"profile":profile,"plan":plan,"files":files,"directory":".vibeforge/assets","studioApplied":false,"note":"Local assets only. Use insert_asset for UI, animation and VFX. Use Library batch placement for GLB and WAV. Link assets explicitly with link_assets. Verify in Studio."}),
    )
}
#[test]
fn plans() {
    for scene in [
        "miami",
        "hospital",
        "h145",
        "coast",
        "rescue",
        "hud",
        "cinematic",
    ] {
        let v = run("", json!({"scene":scene})).unwrap();
        if scene=="miami" { assert_eq!(v["layout"]["signs"][0],"POLICE DEPARTMENT"); assert_eq!(v["plan"].as_array().unwrap().len(),7); }
        assert!(v["files"].as_array().unwrap().is_empty());
        assert!(!v["plan"].as_array().unwrap().is_empty());
    }
}

#[test]
fn generate_production_batches() {
    let path = std::env::temp_dir().join(format!("vf-production-{}", Uuid::new_v4()));
    fs::create_dir(&path).unwrap();
    let root = path.to_str().unwrap();
    assert!(run(root, json!({"scene":"miami","execute":true,"step":8})).is_err());
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    for scene in ["signal","miami","hospital","h145","coast","rescue","hud","cinematic"] {
        let v = run(root, json!({"scene":scene,"profile":if scene == "coast" {"balanced"} else {"ultra"},"execute":true})).unwrap();
        let files = v["files"].as_array().unwrap();
        assert_eq!(files.len(), v["plan"].as_array().unwrap().len());
        assert_eq!(v["studioApplied"], false);
        for f in files {
            let bytes = asset_bytes(root, f["id"].as_str().unwrap()).unwrap();
            assert_eq!(bytes.len() as u64, f["bytes"].as_u64().unwrap());
            assert!(f["checks"].is_object());
        }
    }
    fs::remove_dir_all(path).unwrap();
}
