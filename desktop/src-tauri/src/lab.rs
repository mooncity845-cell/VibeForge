//! Bounded Studio scenarios. All calls use the same StudioMCP connection and target.
use crate::engine::Result;
use serde_json::{json, Value};

const STEPS: &[&str] = &[
    "get_studio_state",
    "search_game_tree",
    "inspect_instance",
    "get_console_output",
    "screen_capture",
    "character_navigation",
    "user_keyboard_input",
    "user_mouse_input",
];
fn suspicious(line: &str) -> bool {
    let s = line.to_lowercase();
    [
        "script error",
        "stack begin",
        "attempt to ",
        "infinite yield possible",
        "error:",
        "[error]",
        "is not a valid member",
        "syntax error",
        "stack overflow",
        "invalid argument",
        "messageerror",
        "stack traceback",
        "attempt to call",
        "runtime error",
    ]
    .iter()
    .any(|needle| s.contains(needle))
}
pub fn scenario(
    plan: &Value,
    available: &[&Value],
    mut send: impl FnMut(&str, Value) -> Result<Value>,
) -> Result<Value> {
    let id = plan["studio_id"]
        .as_str()
        .filter(|v| !v.trim().is_empty())
        .ok_or("Choisis un studio_id explicite")?;
    let mut steps = plan["steps"]
        .as_array()
        .filter(|v| (1..=12).contains(&v.len()))
        .ok_or("De 1 à 12 étapes")?
        .clone();
    let mut console = plan.get("console").cloned().unwrap_or(json!({}));
    if !console.is_object() {
        return Err("Paramètres de console invalides".into());
    }
    console["studio_id"] = json!(id);
    steps.push(json!({"tool":"get_console_output","arguments":console}));
    if let Some(camera) = plan.get("camera") {
        steps.push(json!({"tool":"screen_capture","arguments":camera}))
    }
    // Validate the entire sequence before the first input event.
    let mut captures = 0;
    for step in &steps {
        let tool = step["tool"].as_str().unwrap_or("");
        if !STEPS.contains(&tool) || !available.iter().any(|t| t["name"] == tool) {
            return Err(format!("Étape indisponible ou interdite · {tool}"));
        }
        if tool == "screen_capture" {
            captures += 1;
        }
        if captures > 3
            || step.get("arguments").is_some_and(|p| !p.is_object())
            || step
                .get("waitMs")
                .is_some_and(|n| !matches!(n.as_u64(), Some(0..=2500)))
            || step["arguments"].get("studio_id").is_some_and(|v| v != id)
        {
            return Err("Étape invalide, cible différente ou plus de trois captures".into());
        }
        for k in ["expect", "reject"] {
            if step.get(k).is_some_and(|x| {
                !x.as_str()
                    .is_some_and(|v| !v.trim().is_empty() && v.len() <= 500)
            }) {
                return Err("Assertion invalide".into());
            }
        }
    }
    let mut records = vec![];
    let mut images = vec![];
    let mut passed = 0;
    let (mut failed, mut uncertain) = (false, false);
    for step in steps {
        let tool = step["tool"].as_str().unwrap();
        let input = matches!(
            tool,
            "character_navigation" | "user_keyboard_input" | "user_mouse_input"
        );
        if input && (failed || uncertain) {
            records.push(json!({"tool":tool,"status":"skipped"}));
            continue;
        }
        let mut args = step.get("arguments").cloned().unwrap_or(json!({}));
        args["studio_id"] = json!(id);
        std::thread::sleep(std::time::Duration::from_millis(
            step["waitMs"].as_u64().unwrap_or(0),
        ));
        let out = match send(tool, args) {
            Ok(r) => r,
            Err(e) => {
                uncertain = true;
                records.push(json!({"tool":tool,"status":"interrupted","reason":e}));
                break;
            }
        };
        let mut evidence = String::new();
        let before = images.len();
        if let Some(blocks) = out["content"].as_array() {
            for b in blocks {
                match b["type"].as_str() {
                    Some("text") => {
                        evidence.push_str(b["text"].as_str().unwrap_or(""));
                        evidence.push('\n')
                    }
                    Some("image")
                        if tool == "screen_capture"
                            && images.len() < 3
                            && b["data"].as_str().is_some_and(|s| !s.is_empty()) =>
                    {
                        images.push(b.clone())
                    }
                    _ => (),
                }
            }
        }
        if evidence.trim().is_empty() && out["structuredContent"].is_object() {
            evidence = out["structuredContent"].to_string()
        }
        let wanted = step["expect"].as_str();
        let forbidden = step["reject"].as_str();
        let warnings: Vec<_> = evidence
            .lines()
            .filter(|line| tool == "get_console_output" && suspicious(line))
            .take(8)
            .map(|s| s.chars().take(400).collect::<String>())
            .collect();
        let status = if out["isError"] == true
            || (tool == "screen_capture" && images.len() == before)
            || (evidence.trim().is_empty() && tool != "screen_capture")
        {
            uncertain = true;
            "unverified"
        } else if !warnings.is_empty()
            || wanted.is_some_and(|s| !evidence.contains(s))
            || forbidden.is_some_and(|s| evidence.contains(s))
        {
            failed = true;
            "failed"
        } else if wanted.is_some() && !input && tool != "screen_capture" {
            passed += 1;
            "passed"
        } else {
            "observed"
        };
        records.push(json!({"tool":tool,"status":status,"expect":wanted,"reject":forbidden,"diagnostics":warnings,"excerpt":evidence.chars().take(1800).collect::<String>(),"truncated":evidence.chars().count()>1800}));
    }
    let verdict = if failed {
        "FAIL"
    } else if uncertain || passed == 0 {
        "INCONCLUSIVE"
    } else {
        "PASS"
    };
    let report = json!({"studio_id":id,"verdict":verdict,"positiveChecks":passed,"steps":records,"images":images.len(),"scope":"Literal assertions only. Check screenshots visually. Console may include older events."});
    images.insert(0, json!({"type":"text","text":report.to_string()}));
    Ok(json!({"content":images,"structuredContent":report,"isError":false}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_scenario_detects_regression_then_verifies_fix() {
        let tree = json!({"name":"search_game_tree"});
        let log = json!({"name":"get_console_output"});
        let capture = json!({"name":"screen_capture"});
        let tools = [&tree, &log, &capture];
        let p = json!({"studio_id":"abc","steps":[{"tool":"search_game_tree","expect":"Runway"}],"camera":{}});
        for (model, console, expected) in [
            ("Hangar", "ready", "FAIL"),
            ("Runway", "attempt to index nil", "FAIL"),
            ("Runway", "", "INCONCLUSIVE"),
            ("Runway", "ready", "PASS"),
        ] {
            let mut calls = 0;
            let answer=scenario(&p,&tools,|tool,a|{
 calls+=1;assert_eq!(a["studio_id"],"abc");
 if tool=="screen_capture"{return Ok(json!({"content":[{"type":"image","data":"AA==","mimeType":"image/png"}]}))}
 Ok(json!({"content":[{"type":"text","text":if tool=="get_console_output"{console}else{model}}]}))
 }).unwrap();
            assert_eq!(calls, 3);
            assert_eq!(answer["structuredContent"]["verdict"], expected);
            assert_eq!(answer["content"][1]["type"], "image");
        }
        for step in [
            json!({"tool":"execute_luau"}),
            json!({"tool":"get_console_output","arguments":{"studio_id":"foreign"}}),
        ] {
            assert!(scenario(
                &json!({"studio_id":"abc","steps":[step]}),
                &tools,
                |_, _| panic!()
            )
            .is_err())
        }
    }
}
