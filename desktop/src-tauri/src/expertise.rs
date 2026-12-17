use crate::{engine::Result, history};
use serde_json::{json, Value};

pub fn packs() -> Value {
    serde_json::from_str(include_str!("experts.json")).unwrap()
}
pub fn consult(name: &str) -> Result<Value> {
    packs()
        .get(name)
        .cloned()
        .ok_or("Spécialité inconnue".into())
}
pub fn protocol(method: &str, p: &Value) -> Result<Value> {
    let data = packs();
    let all = data.as_object().unwrap();
    match method {
        "resources/list" => Ok(
            json!({"resources":all.iter().map(|(k,v)|json!({"name":k,"title":v["title"],"uri":format!("vibeforge://expert/{k}"),"mimeType":"application/json"})).collect::<Vec<_>>()}),
        ),
        "resources/read" => {
            let key = p["uri"]
                .as_str()
                .and_then(|u| u.strip_prefix("vibeforge://expert/"))
                .ok_or("URI inconnue")?;
            Ok(
                json!({"contents":[{"uri":p["uri"],"mimeType":"application/json","text":consult(key)?.to_string()}]}),
            )
        }
        "prompts/list" => Ok(
            json!({"prompts":all.iter().map(|(k,v)|json!({"name":k,"description":v["title"],"arguments":[{"name":"goal","description":"Objectif à réaliser et vérifier","required":true}]})).collect::<Vec<_>>()}),
        ),
        "prompts/get" => {
            let expert = consult(p["name"].as_str().unwrap_or(""))?;
            let goal = p["arguments"]["goal"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or("Objectif requis")?;
            let body=format!("{goal}\nApplique ce guide à la tâche. Utilise review_checklist puis vérifie chaque critère avec une preuve. Toute validation inconnue reste en attente.\n{expert}");
            Ok(json!({"messages":[{"role":"user","content":{"type":"text","text":body}}]}))
        }
        _ => Err("Méthode inconnue".into()),
    }
}

pub fn audit(root: &str) -> Result<Value> {
    let files = history::run(root, json!({"op":"scan"}))?;
    let mut warnings = vec![];
    let mut lines = 0;
    let rules = [
        (
            "OnServerEvent",
            "Vérifier les arguments, droits et limites de fréquence côté serveur.",
        ),
        (
            "SetAsync(",
            "Vérifier la concurrence et traiter les erreurs de sauvegarde.",
        ),
        (
            "PromptProductPurchaseFinished",
            "Ne pas attribuer un produit sur le seul signal client.",
        ),
        (
            "ProcessReceipt",
            "Tester un reçu dupliqué et l’échec du stockage persistant.",
        ),
        (
            "while true do",
            "Vérifier une attente ou une sortie sur chaque chemin.",
        ),
        (
            "RenderStepped",
            "Mesurer le coût par image et déconnecter le signal.",
        ),
        (
            "WaitForChild(",
            "Vérifier le chemin et prévoir un délai maximal.",
        ),
        ("Touched:Connect", "Dédupliquer les contacts multiples."),
        ("loadstring(", "Éviter l’exécution de contenu dynamique."),
    ];
    for (path, src) in files.as_object().unwrap() {
        for (i, line) in src.as_str().unwrap().lines().enumerate() {
            lines += 1;
            let code = line.split("--").next().unwrap();
            for (token, reason) in rules {
                if code.contains(token) && warnings.len() < 150 {
                    warnings.push(json!({"file":path,"line":i+1,"pattern":token,"review":reason}))
                }
            }
        }
    }
    Ok(
        json!({"scripts":files.as_object().unwrap().len(),"lines":lines,"capped":warnings.len()==150,"review":warnings,"scope":"Indices textuels à vérifier, sans exécution ni preuve de sécurité."}),
    )
}
// Fixed pseudo-random stream so balancing experiments are reproducible.
pub fn simulate(a: &Value) -> Result<Value> {
    let read = |k: &str, default: u64, max: u64| -> Result<u64> {
        match a.get(k) {
            None => Ok(default),
            Some(n) => n
                .as_u64()
                .filter(|x| *x <= max)
                .ok_or_else(|| format!("Paramètre invalide · {k}")),
        }
    };
    let win = read("winReward", 25, 1000000)?;
    let loss = read("lossReward", 5, 1000000)?;
    let price = read("price", 150, 1000000000)?;
    let initial = read("initial", 0, 1000000000)?;
    let rounds = read("rounds", 30, 1000)?;
    let sink = read("cost", 0, 1000000)?;
    if price == 0 || rounds == 0 {
        return Err("Prix et nombre de manches positifs requis".into());
    }
    let mut cohorts = vec![];
    for probability in [25, 50, 75] {
        let mut seed = read("seed", 73, u32::MAX as u64)? as u32;
        let mut balances = vec![];
        let mut purchases = vec![];
        let mut blocked = 0;
        for _ in 0..512 {
            let mut cash = initial;
            let mut bought = false;
            for round in 0..=rounds {
                if !bought && cash >= price {
                    purchases.push(round);
                    bought = true;
                    cash -= price;
                }
                if round == rounds {
                    break;
                }
                if cash < sink {
                    blocked += 1;
                    break;
                }
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                cash = cash - sink
                    + if seed >> 24 < probability * 256 / 100 {
                        win
                    } else {
                        loss
                    }
            }
            balances.push(cash);
        }
        balances.sort_unstable();
        purchases.sort_unstable();
        cohorts.push(json!({"winPercent":probability,"purchased":purchases.len(),"blocked":blocked,"medianFirstPurchaseAmongBuyers":purchases.get(purchases.len()/2),"p10":balances[51],"median":balances[256],"p90":balances[460]}))
    }
    Ok(
        json!({"playersPerCohort":512,"rounds":rounds,"assumption":"Simulated only. One purchase as soon as affordable, cost before each round, stop if funds insufficient.","cohorts":cohorts}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_and_blockage() {
        let p = simulate(&json!({"price":50,"winReward":10,"lossReward":10})).unwrap();
        assert_eq!(p["cohorts"][0]["medianFirstPurchaseAmongBuyers"], 5);
        assert_eq!(
            simulate(&json!({"cost":1})).unwrap()["cohorts"][2]["blocked"],
            512
        );
        assert!(simulate(&json!({"rounds":1001})).is_err());
    }
    #[test]
    fn expert_resources() {
        for k in packs().as_object().unwrap().keys() {
            assert!(protocol(
                "resources/read",
                &json!({"uri":format!("vibeforge://expert/{k}")})
            )
            .is_ok());
            assert!(protocol(
                "prompts/get",
                &json!({"name":k,"arguments":{"goal":"test"}})
            )
            .is_ok())
        }
    }
}
