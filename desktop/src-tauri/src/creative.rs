//! Compact controls for agents. Expand to the same validated, editable primitives
//! as hand-authored recipes, before rendering or writing any project files.
use super::*;

pub(super) fn expand(kind: &str, mut a: Value) -> Result<Value> {
    let (param, output) = match kind {
        "2d" => ("layout", "elements"),
        "animation" => ("gait", "tracks"),
        "vfx" => ("plume", "emitters"),
        "music" => ("harmony", "notes"),
        "sfx" if a.get("passBy").is_some() && a.get("layers").is_none() =>
            return Err("passBy requiert des layers".into()),
        _ => return Ok(a),
    };
    let Some(config) = a.get_mut(param) else { return Ok(a); };
    let cfg = config.take();
    if !cfg.is_object() { return Err(format!("{param} : objet attendu")); }
    if a.get(output).is_some() && param != "layout" {
        return Err(format!("Choisir {param} ou {output}"));
    }
    match param {
        "layout" => layout(&mut a,&cfg)?,
        "gait" => gait(&mut a,&cfg)?,
        "plume" => plume(&mut a,&cfg)?,
        _ => harmony(&mut a,&cfg)?,
    }
    Ok(a)
}

// Padding and gutters are measured on the reference canvas. Store relative
// rectangles so the same composition works on ScreenGui and SurfaceGui.
fn layout(a: &mut Value, cfg: &Value) -> Result<()> {
    let w = n(a,"width",1280.,320.,1920.)?;
    let h = n(a,"height",720.,240.,1080.)?;
    let gap = n(cfg,"gap",12.,0.,128.)?;
    let margin = n(cfg,"margin",24.,0.,480.)?;
    let columns = whole(cfg,"columns",1,1,12)?;
    let elements = a["elements"].as_array_mut().ok_or("Calques requis pour layout")?;
    let mut cells = vec![];
    let mut row = 0;
    let mut col = 0;
    for (i,e) in elements.iter().enumerate() {
        if !e.is_object() {return Err("Calque invalide".into());}
        if e["absolute"]==true {continue;}
        let span = whole(e,"span",1,1,columns)?;
        if col+span>columns {row+=1;col=0;}
        cells.push((i,col,row,span));
        col+=span;
    }
    if cells.is_empty() {return Err("Grille vide".into());}
    let cw = (w-2.*margin-gap*(columns-1) as f32)/columns as f32;
    let ch = (h-2.*margin-gap*row as f32)/(row+1) as f32;
    if cw<1. || ch<1. {return Err("Grille trop serrée : réduire gap ou margin".into());}
    for (i,x,y,span) in cells {
        let e = &mut elements[i];
        e["x"]=json!((margin+x as f32*(cw+gap))/w);
        e["y"]=json!((margin+y as f32*(ch+gap))/h);
        e["w"]=json!(((cw+gap)*span as f32-gap)/w);
        e["h"]=json!(ch/h);
    }
    if a.get("autoFit").is_none() {a["autoFit"]=json!(true);}
    Ok(())
}

// In-place gait. Solve a sagittal two-link chain for a planted foot on
// the support half-cycle and a lifted foot on the return half-cycle.
fn gait(a:&mut Value, cfg:&Value)->Result<()> {
    if s(a,"rig","R15")!="R15" {return Err("gait nécessite R15".into());}
    let duration = n(a,"duration",1.,0.5,12.)?;
    let stride = n(cfg,"stride",1.3,0.2,2.)?;
    let lift = n(cfg,"lift",0.32,0.,0.85)?;
    let swing = n(cfg,"swing",24.,0.,75.)?;
    let lean = n(cfg,"lean",6.,-15.,35.)?;
    let thigh=n(cfg,"thigh",1.,0.55,1.6)?;
    let shin=n(cfg,"shin",1.,0.55,1.6)?;
    let reach=(thigh+shin)*0.95;
    if stride*0.5>=reach || (reach*reach-(stride*0.5).powi(2)).sqrt()-lift<=(thigh-shin).abs() {
        return Err("Pas hors de portée : réduire stride ou lift".into());
    }
    let mut tracks = vec![];
    for joint in ["LowerTorso","UpperTorso","Head","LeftUpperLeg","LeftLowerLeg",
        "LeftFoot","RightUpperLeg","RightLowerLeg","RightFoot","LeftUpperArm",
        "RightUpperArm","LeftLowerArm","RightLowerArm"] {
        let mut keys = vec![];
        let right = joint.starts_with("Right");
        for i in 0..=24 {
            let time = duration * (i as f32 / 24.);
            let phase = ((i + if right {12} else {0})%24) as f32 / 24.;
            let angle = phase*std::f32::consts::TAU;
            let (sin,cos) = angle.sin_cos();
            let bounce = 0.065*sin*sin;
            let forward = stride * if phase < 0.5 {0.5-2.*phase} else {-0.5*cos};
            let down = (reach*reach-(stride*0.5).powi(2)).sqrt()+bounce-lift*sin.min(0.).powi(2);
            let bend=((down*down+forward*forward-thigh*thigh-shin*shin)/(2.*thigh*shin)).clamp(-1.,1.).acos();
            let hip=(forward.atan2(down)+(shin*bend.sin()).atan2(thigh+shin*bend.cos())).to_degrees();
            let knee=bend.to_degrees();
            let mut p = [0.;3];
            let rot = match joint {
                "LowerTorso" => {p=[-0.045*sin,bounce-0.04,0.];[0.,5.*cos,2.*sin]},
                "UpperTorso" => [-lean,-10.*cos,-3.*sin],
                "Head" => [lean*0.7,5.*cos,sin],
                j if j.ends_with("UpperLeg") => [hip,0.,0.],
                j if j.ends_with("LowerLeg") => [-knee,0.,0.],
                j if j.ends_with("Foot") => [knee-hip,0.,0.],
                j if j.ends_with("UpperArm") => [-swing*cos,0.,if right {5.} else {-5.}],
                _ => [12.+swing*0.45*(1.-cos),0.,0.],
            };
            keys.push(json!({"time":time,"position":p,"rotation":rot}));
        }
        tracks.push(json!({"joint":joint,"keys":keys}));
    }
    a["tracks"]=json!(tracks);
    a["duration"]=json!(duration);
    a["loop"]=json!(true);
    if a.get("easing").is_none() {a["easing"]=json!("linear");}
    if a.get("markers").is_none() {
        a["markers"]=json!([{"name":"LeftStep","time":0},{"name":"RightStep","time":duration*0.5}]);
        if a["mirror"]==true {
            a["markers"][0]["name"]=json!("RightStep");
            a["markers"][1]["name"]=json!("LeftStep");
        }
    }
    Ok(())
}

// Couple a dense core, billowing outer veil and windborne fine particles.
fn plume(a:&mut Value, cfg:&Value)->Result<()> {
    let wind = vector(cfg,"wind",[1.,0.,0.],-40.,40.)?;
    let tint = rgb(cfg,"tint",[0.89,0.3,0.12])?;
    let scale = n(cfg,"scale",1.,0.25,2.)?;
    let density = n(cfg,"density",0.7,0.1,1.)?;
    let mut layers=vec![];
    for (i,(size,speed,life,rate)) in [(1.2,3.,1.4,48.),(2.4,2.,2.4,26.),(0.13,7.,0.9,42.)].into_iter().enumerate() {
        let fine=i==2;
        let mut curve=vec![];
        for (t,r,alpha) in [(0.,0.22,0.),(0.12,0.54,0.85),(0.52,0.88,0.45),(1.,1.35,0.)] {
            let color=tint.map(|c| c*(1.-0.65*t)+0.4*t);
            curve.push(json!({"time":t,"color":color,"opacity":alpha*if i==1 {0.46}else{1.},
                "size":size*scale*if fine {1.-t}else{r}}));
        }
        let acceleration=std::array::from_fn::<_,3,_>(|k|wind[k]*(0.5+i as f32*0.25)
            +if k==1 && fine {-8.}else{0.});
        layers.push(json!({"preset":if fine {"sparks"}else{"smoke"},"color":tint,
            "rate":(rate*density).round(),"speed":speed*scale,"lifetime":life,
            "speedVariance":0.38,"lifetimeVariance":0.2,"spin":if i==0 {42}else{-30},
            "drag":0.32,"light":if fine {0.7}else{0.08},"spread":if fine {65}else{25},
            "acceleration":acceleration,"curve":curve}));
    }
    a["emitters"]=json!(layers);
    Ok(())
}


// Keep common tones and choose the closest inversion to the previous chord.
// Starts and lengths below are in beats, so the WAV and MIDI share one score.
fn harmony(a:&mut Value, cfg:&Value)->Result<()> {
    let bpm=n(a,"bpm",100.,50.,180.)?;
    let tonic=whole(cfg,"tonic",50,36,60)? as i32;
    let scale = match s(cfg,"mode","minor") {
        "minor"=>[0,2,3,5,7,8,10],
        "major"=>[0,2,4,5,7,9,11],
        "dorian"=>[0,2,3,5,7,9,10],
        _=>return Err("Mode : minor, major ou dorian".into()),
    };
    let bars=list(cfg,"degrees",8)?;
    let duration=bars.len() as f32 * 240./bpm;
    if duration>24. {return Err("Progression > 24 s : retirer des mesures ou augmenter bpm".into());}
    if a.get("duration").is_some() && (n(a,"duration",duration,0.1,24.)?-duration).abs()>0.0001 {
        return Err(format!("Durée imposée par les mesures : {duration} s. Omettre duration."));
    }
    let energy=n(cfg,"energy",0.6,0.,1.)?;
    let dynamics=cfg.get("dynamics").map(|v|v.as_array().filter(|x|x.len()==bars.len())
        .ok_or("dynamics : une intensité par mesure")).transpose()?;
    let lead=s(cfg,"lead","off");
    if !matches!(lead,"off"|"fm"|"bell"|"piano"|"pluck"|"brass"){return Err("Instrument mélodique inconnu".into());}
    let mut state=whole(a,"seed",124,0,100000)? as u32;
    let mut rand=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state as f32/u32::MAX as f32};
    let mut melody=tonic+19;
    let mut previous=[tonic+5,tonic+9,tonic+12,tonic+16];
    let mut notes=vec![];
    for (bar,d) in bars.iter().enumerate() {
        let energy=match dynamics {
            Some(levels)=>levels[bar].as_f64().filter(|x|(0.0..=1.0).contains(x)).ok_or("Intensité de 0 à 1")? as f32,
            None=>energy,
        };
        let degree=d.as_u64().filter(|v|(1..=7).contains(v)).ok_or("Degrés entiers de 1 à 7")? as usize-1;
        let base=bar*4;
        let pitch=|i:usize|tonic+scale[i%7]+12*(i/7) as i32;
        let mut chord=[0;4];
        let mut best=i32::MAX;
        for inv in 0..4 {
            for shift in [-12,0,12] {
                let v:[i32;4]=std::array::from_fn(|i|pitch(degree+((i+inv)%4)*2)+shift+12*((i+inv)/4) as i32);
                if v[0]<tonic || v[3]>tonic+24 {continue;}
                let cost=v.iter().zip(previous).map(|(x,y)|(x-y).abs()).sum::<i32>();
                if cost<best {chord=v;best=cost;}
            }
        }
        previous=chord;
        if lead!="off" {
            // Resolve strong beats on chord tones, connect them with nearby scale notes.
            // Use a separate deterministic stream so timbre changes do not rewrite pitches.
            for beat in 0..4 {
                let target=melody+(rand()*10.-5.).round() as i32;
                let key=(0usize..21).filter(|&i| beat%2==1 || [0,2,4,6].contains(&((i+7-degree)%7)))
                    .map(pitch).filter(|x| *x>=tonic+12 && *x<=tonic+31)
                    .min_by_key(|x|(x-target).abs()+if *x==melody {3}else{0}).unwrap();
                melody=if bar+1==bars.len() && beat==3 {pitch(degree)+12} else {key};
                notes.push(json!({"start":base+beat,"midi":melody,"wave":lead,
                    "gain":0.12+0.19*energy,"attack":0.028,"vibrato":6,
                    "length":0.76+0.18*rand(),"release":0.09,"pan":0.12}));
            }
        }
        if cfg["percussion"]==true {
            for step in 0..8 {
                if energy<0.25 && step%4!=0 || energy<0.65 && step%2==1 {continue;}
                let kick=step%4==0;
                let snare=step%4==2;
                notes.push(json!({"start":base as f32+0.5*step as f32,
                    "midi":if kick{36}else if snare{38}else{42},"wave":if kick{"sine"}else{"noise"},
                    "endFrequency":if kick{35}else{1550},"length":if kick{0.44}else{0.18},
                    "attack":0.002,"decay":if kick{14}else{42},"drum":true,
                    "gain":energy*if kick{0.48}else if snare{0.16}else{0.068}}));
            }
        }
        for (i,key) in chord.iter().enumerate() {
            notes.push(json!({"midi":key,"wave":"piano","start":base as f32+i as f32*0.024,
                "gain":0.21,"length":3.85,"pan":i as f32*0.3-0.45,"release":0.22}));
        }
        notes.push(json!({"midi":pitch(degree)-12,"wave":"sine","start":base,
            "length":3.92,"gain":0.24,"attack":0.06,"decay":0.52,"release":0.24}));
        for (i,idx) in [0,2,1,3,2,1,3,1].into_iter().enumerate() {
            if energy<0.4 && i%2==1 || lead=="bell" {continue;}
            let gain=if i%2==0 {0.24}else{0.14};
            notes.push(json!({"midi":chord[idx]+12,"wave":"bell","gain":gain*energy,
                "start":base as f32+i as f32*0.5,"length":0.48,"decay":4.,
                "pan":if i%2==0 {-0.33}else{0.33}}));
        }
    }
    a["notes"]=json!(notes);
    a["duration"]=json!(duration);
    for key in ["stereo","normalize","exportMidi"] {
        if a.get(key).is_none() {a[key]=json!(true);}
    }
    Ok(())
}

// Fractional delay line for a moving mono source. Changing propagation
// distance shifts pitch continuously, including noise and all partials.
pub(super) fn pass_by(a:&Value,left:&mut [f32],right:&mut [f32],sr:u32)->Result<()> {
    let Some(path)=a.get("passBy") else {return Ok(());};
    if !path.is_object() || a["stereo"]!=true || a["loop"]==true {
        return Err("passBy : objet, stereo=true et sans boucle".into());
    }
    let speed=n(path,"speed",38.,-120.,120.)?;
    let distance=n(path,"distance",6.,1.,100.)?;
    let crossing=n(path,"crossing",0.5,0.05,0.95)?*left.len() as f32;
    let source:Vec<f32>=left.iter().zip(right.iter()).map(|(l,r)|(l+r)*std::f32::consts::FRAC_1_SQRT_2).collect();
    let mut filtered=0.;
    let len=left.len();
    for i in 0..len {
        let x=(i as f32-crossing)*speed/sr as f32;
        let range=distance.hypot(x);
        let sample=i as f32-(range-distance)*sr as f32/343.;
        let v=if sample<0. {0.} else {
            let k=(sample as usize).min(len-1);
            source[k]+sample.fract()*(source[(k+1).min(len-1)]-source[k])
        };
        let gain=distance/range;
        filtered+=(0.16+0.84*gain)*(v-filtered);
        let pan=x/range;
        left[i]=filtered*gain*((1.-pan)*0.5).sqrt();
        right[i]=filtered*gain*((1.+pan)*0.5).sqrt();
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heading_scales_repetitions_and_bounds() {
        let (_,v)=mesh(&json!({"modules":[{"parts":[{"shape":"box","position":[1,0,0],"step":[1,0,0],"count":3}],
            "placements":[{"position":[10,0,0],"yaw":90,"scale":2}]}]}),false).unwrap();
        let p=&v["bounds"][0];
        assert!((p["min"][0].as_f64().unwrap()-9.).abs()<0.0001);
        assert!((p["step"][2].as_f64().unwrap()+2.).abs()<0.0001);
        assert_eq!(v["triangles"],36);
    }
    #[test]
    fn grade_changes_mesh_and_rejects_missing_endpoint() {
        let mut a=json!({"resolution":24,"corridors":[{"points":[[0,0],[1,1]],"widths":[2,9],"levels":[0.2]}]});
        assert!(mesh(&a,true).is_err());
        a["corridors"][0]["levels"]=json!([0.2,0.6]);
        let b=mesh(&a,true).unwrap().0;
        a["corridors"][0]["levels"]=json!([0.2,0.2]);
        assert!(b!=mesh(&a,true).unwrap().0);
    }
    #[test]
    fn responsive_spans_and_foot_contact() {
        let a=expand("2d",json!({"layout":{"columns":2},"elements":[{"type":"frame","span":2},{"type":"label"},{"type":"label"}]})).unwrap();
        let v=ui(&a).unwrap();
        let el=v["elements"].as_array().unwrap();
        assert_eq!(el[1]["y"],el[2]["y"]);
        assert!(el[0]["w"].as_f64()>el[2]["w"].as_f64());
        let seq=animation(&expand("animation",json!({"gait":{},"duration":0.83})).unwrap()).unwrap();
        let frames=seq["frames"].as_array().unwrap();
        assert_eq!(frames.len(),25);
        assert_eq!(frames[0]["poses"],frames[24]["poses"]);
        assert_eq!(frames[12]["markers"][0],"RightStep");
        assert_ne!(frames[0]["poses"],frames[12]["poses"]);
    }
    #[test]
    fn wind_and_movement_are_directional() {
        let fx=compose::effects(&expand("vfx",json!({"plume":{"wind":[6,0,0]}})).unwrap()).unwrap();
        assert_eq!(fx["emitters"][2]["acceleration"][0].as_f64(),Some(6.));
        let mut l=vec![1.;1024]; let mut r=l.clone();
        pass_by(&json!({"stereo":true,"passBy":{}}), &mut l,&mut r,1024).unwrap();
        assert!(l[300]>r[300] && l[800]<r[800]);
        assert!(expand("sfx",json!({"passBy":{}})).is_err());
    }
    #[test]
    fn notes_respect_bar_count_and_duration() {
        let a=expand("music",json!({"harmony":{"degrees":[1,6,3,7]},"bpm":120})).unwrap();
        assert_eq!(a["duration"].as_f64(),Some(8.));
        assert_eq!(a["notes"].as_array().unwrap().len(),52);
        assert!(expand("music",json!({"harmony":{"degrees":[0]}})).is_err());
        assert!(expand("music",json!({"harmony":{"degrees":[1,2,3,4,5,6]},"bpm":50})).is_err());
    }
}
