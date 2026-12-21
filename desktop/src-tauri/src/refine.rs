//! Bounded generation and measurement. Never register failed attempts as assets.
use super::*;

fn simplify(parts:&mut Value, factor:f32) {
    for p in parts.as_array_mut().into_iter().flatten().filter(|v|v.is_object()) {
        if let Some(sub)=p["subdivide"].as_u64().filter(|v|*v>0) {
            p["subdivide"]=json!(sub-1);
        }
        let default=match s(p,"shape","") {
            "tube"=>16,
            "cylinder"|"sphere"|"loft"|"lathe"|"cone"=>24,
            _=>continue,
        };
        let segments=p["segments"].as_u64().unwrap_or(default);
        p["segments"]=json!(((segments as f32 * factor).floor() as u64).max(6));
    }
}
fn simplify_mesh(a:&mut Value, factor:f32) {
    if let Some(p)=a.get_mut("parts"){simplify(p,factor);}
    for g in a.get_mut("modules").and_then(Value::as_array_mut).into_iter().flatten().filter(|v|v.is_object()) {
        simplify(&mut g["parts"],factor);
    }
}
fn loop_gap(v:&Value)->Result<(f32,f32)> {
    let frames=list(v,"frames",50)?;
    let start=list(&frames[0],"poses",16)?;
    let end=list(frames.last().unwrap(),"poses",16)?;
    let mut angle=0f32;
    let mut distance=0f32;
    for (p,q) in start.iter().zip(end) {
        for k in 0..3 {
            let gap=|field:&str|p[field][k].as_f64().unwrap_or(0.) as f32-q[field][k].as_f64().unwrap_or(0.) as f32;
            angle=angle.max(((gap("rotation")+180.).rem_euclid(360.)-180.).abs());
            distance=distance.max(gap("position").abs());
        }
    }
    Ok((angle,distance))
}

pub fn run(root:&str,args:&Value)->Result<Value>{
    let kind=s(args,"engine","").trim_start_matches("forge_");
    let keys:&[&str]=match kind {
        "3d"=>&["parts","modules"],
        "world"=>&["seed","width","corridors","rainSteps","grove","biome","height","resolution","frequency"],
        "2d"=>&["paths","elements"],
        "animation"=>&["tracks","gait"],
        "vfx"=>&["field","emitters","plume"],
        "music"=>&["harmony","notes"],
        "sfx"=>&["layers"],
        _=>return Err("Moteur inconnu".into()),
    };
    let mut input=args["input"].clone();
    if !input.is_object() || input.get("preset").is_some() || !keys.iter().any(|k|input.get(*k).is_some()){
        return Err(format!("Création libre : fournir {} sans preset",keys.join(" ou ")));
    }
    let limit=whole(args,"maxTriangles",60000,12,60000)?;
    let rate=whole(args,"maxRate",240,1,240)?;
    let mut history=Vec::new();
    let mut report=json!({"engine":kind,"studioApplied":false,"saved":false});
    for pass in 1..=3 {
        let render=match render(kind,input.clone()){
            Ok(r)=>r,
            Err(e)=>{
                // Retry only specific resource or placement failures. Never
                // reinterpret invalid types, unsupported shapes, or bad paths.
                let action=match kind {
                    "3d" if e.starts_with("Plus de 60 000")||e.starts_with("Subdivision trop")=>{
                        simplify_mesh(&mut input,0.5);
                        "reduce tessellation"
                    }
                    "2d" if e.contains("dépasse de l’écran") && input["autoFit"]!=true=>{
                        input["autoFit"]=json!(true);
                        "fit canvas"
                    }
                    "vfx" if e.starts_with("Débit maximal")=>{
                        scale_rate(&mut input,rate)?;
                        "scale emitter rates"
                    }
                    _=>return Err(format!("Passe {pass} · {e}")),
                };
                history.push(json!({"pass":pass,"error":e,"action":action}));
                continue;
            }
        };
        let meta=&render.data;
        let mut metrics=meta["qc"].clone();
        let mut action=None;
        match kind {
            "3d"|"world"=>{
                let count=meta["triangles"].as_u64().ok_or("Triangles absents")? as usize;
                if count>limit {
                    let ratio=limit as f32/count as f32;
                    if kind=="world" {
                        let r=meta["resolution"].as_u64().unwrap_or(80) as usize;
                        let other=count.saturating_sub(2*r*r);
                        let next=(limit.saturating_sub(other) as f32*0.5).sqrt().floor() as usize;
                        input["resolution"]=json!(next.max(if input["district"]==true {40}else{8}));
                        action=Some("reduce terrain grid");
                    } else {
                        simplify_mesh(&mut input,(ratio*0.94).max(0.15));
                        action=Some("reduce tessellation");
                    }
                }
                if let Some(trees)=meta.get("trees"){metrics["trees"]=trees.clone();}
            }
            "2d"=>{
                let notes=list_adjustments(meta);
                if notes.iter().any(|e|e["verifyContrast"]==true) && input.get("autoContrast").is_none() {
                    input["autoContrast"]=json!(true);
                    action=Some("improve gradient contrast");
                }
                if input["autoFit"]!=true && input.get("elements").is_some(){
                    let mut probe=input.clone();
                    probe["autoFit"]=json!(true);
                    let probe=ui(&creative::expand("2d",probe)?)?;
                    if list_adjustments(&probe).iter().any(|x|x.get("fontSize").is_some()) {
                        input["autoFit"]=json!(true);
                        action=Some("fit text");
                    }
                }
                metrics["review"]=json!(notes);
            }
            "animation" if meta["loop"]==true=>{
                let (angle,shift)=loop_gap(meta)?;
                metrics["seamDegrees"]=json!(angle);
                metrics["seamStuds"]=json!(shift);
                if angle>0.1 || shift>0.001 {
                    input["loopBlend"]=json!(0.18);
                    action=Some("blend loop seam");
                }
            }
            "vfx"=>{
                let total:f64=meta["emitters"].as_array().into_iter().flatten().map(|e|e["rate"].as_f64().unwrap_or(0.)).sum();
                metrics["rate"]=json!(total);
                metrics["fieldParticles"]=meta["field"]["count"].clone();
                if total>rate as f64+0.001 {
                    if input.get("plume").is_some(){
                        let mut expanded=creative::expand("vfx",input)?;
                        expanded.as_object_mut().unwrap().remove("plume");
                        input=expanded;
                    }
                    scale_rate(&mut input,rate)?;
                    action=Some("scale emitter rates");
                }
            }
            "sfx"|"music"=>{
                if metrics["silent"]==true {return Err("Signal silencieux. Vérifier les gains et les notes.".into());}
                let peak=metrics["peak"].as_u64().ok_or("Crête absente")?;
                if peak>32112 || (peak<1640 && input.get("volume").is_none() && input["normalize"]!=true) {
                    input["normalize"]=json!(true);
                    input["volume"]=json!(0.85);
                    action=Some("normalize with headroom");
                }
            }
            _=>()
        }
        history.push(json!({"pass":pass,"metrics":metrics,"action":action}));
        if action.is_some(){continue;}
        report["passes"]=json!(history);
        report["bytes"]=json!(render.bytes.len());
        if args["reviewOnly"]!=true {
            let asset=render.save(root,kind)?;
            report["saved"]=json!(true);
            report["id"]=json!(asset.id);
            report["file"]=json!(asset.file);
            report["exports"]=asset.payload["exports"].clone();
        }
        return Ok(report);
    }
    Err(format!("Objectif non atteint après trois passes. Aucun fichier créé. {}",json!(history)))
}
fn list_adjustments(meta:&Value)->&[Value] {
    meta["adjustments"].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn scale_rate(input:&mut Value,limit:usize)->Result<()> {
    let layers=input["emitters"].as_array_mut().ok_or("Émetteurs absents")?;
    if layers.len()>limit {return Err("Budget inférieur au nombre de couches".into());}
    let mut sum=0.;
    for layer in layers.iter() {sum+=n(layer,"rate",35.,1.,100.)?-1.;}
    let ratio=(limit-layers.len()) as f32/sum.max(0.001);
    for layer in layers {
        if !layer.is_object(){return Err("Émetteur invalide".into());}
        let value=n(layer,"rate",35.,1.,100.)?;
        layer["rate"]=json!(1.+((value-1.)*ratio).floor());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_without_files_and_no_silent_fallback(){
        assert!(run("",&json!({"engine":"3d","input":{},"reviewOnly":true})).is_err());
        assert!(run("",&json!({"engine":"3d","input":{"preset":"building"},"reviewOnly":true})).is_err());
        for (engine,input) in [
            ("3d",json!({"parts":[{"shape":"sphere","segments":56}]})),
            ("world",json!({"resolution":80,"rainSteps":8})),
            ("2d",json!({"elements":[{"type":"label","x":0.93,"w":0.31,"text":"abc"}]})),
            ("animation",json!({"loop":true,"duration":1,"tracks":[{"joint":"Head","keys":[{"time":0},{"time":1,"rotation":[32,0,0]}]}]})),
            ("vfx",json!({"emitters":[{"rate":95},{"rate":95},{"rate":95}]})),
            ("sfx",json!({"duration":0.4,"layers":[{"wave":"sine","gain":0.01}]})),
            ("music",json!({"notes":[{"midi":55,"gain":0.01}]}))
        ] {
            let v=run("",&json!({"reviewOnly":true,"engine":engine,"input":input,"maxRate":80,"maxTriangles":700})).unwrap();
            assert_eq!(v["saved"],false);
            assert!(v["passes"].as_array().unwrap().len()>1,"{engine}");
            assert!(v["passes"].as_array().unwrap().last().unwrap()["action"].is_null());
        }
    }
    #[test]
    fn write_once_after_validation(){
        let dir=std::env::temp_dir().join(format!("vf-refine-{}",Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let root=dir.to_str().unwrap();
        let mut request=json!({"engine":"forge_3d","input":{"parts":[{"shape":"cylinder","segments":32}]},"maxTriangles":12});
        assert!(run(root,&request).is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(),0);
        request["maxTriangles"]=json!(64);
        let v=run(root,&request).unwrap();
        assert_eq!(assets(root).unwrap().len(),1);
        assert_eq!(v["saved"],true);
        assert!(v["passes"][1]["metrics"]["triangles"].as_u64().unwrap()<=64);
        fs::remove_dir_all(dir).unwrap();
    }
}
