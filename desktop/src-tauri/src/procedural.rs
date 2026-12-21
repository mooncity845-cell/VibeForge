//! Procedural operators. Coordinates are local to the primitive or reference canvas.
use super::*;

// Coordinate compression gives exact planar boundaries for orthogonal solids.
// Emit only exterior faces. No approximation by a uniform voxel grid.
pub(super) fn boolean_box(m:&mut Mesh, p:&Value, size:V, color:V)->Result<()> {
    let mut planes: [Vec<f32>;3]=std::array::from_fn(|i|vec![-size[i]/2.,size[i]/2.]);
    let mut ops=vec![];
    for op in list(p,"boolean",6)? {
        let mode=s(op,"op","subtract");
        if !matches!(mode,"union"|"subtract"|"intersect") {return Err("Opération booléenne inconnue".into());}
        let center=vector(op,"position",[0.;3],-1000.,1000.)?;
        let extent=triple(&op["size"],0.005,1000.)?;
        for i in 0..3 {
            planes[i].extend([center[i]-extent[i]/2.,center[i]+extent[i]/2.]);
        }
        ops.push((mode,center,extent));
    }
    for axis in &mut planes {
        axis.sort_by(f32::total_cmp);
        axis.dedup_by(|a,b|(*a-*b).abs()<0.00001);
    }
    let [nx,ny,nz]=planes.each_ref().map(|axis|axis.len()-1);
    let stride=[1,nx,nx*ny];
    let dims=[nx,ny,nz];
    let indices=|k:usize| [k%nx,(k/nx)%ny,k/(nx*ny)];
    let filled:Vec<_>=(0..nx*ny*nz).map(|k|{
        let id=indices(k);
        let point:V=std::array::from_fn(|i|(planes[i][id[i]]+planes[i][id[i]+1])*0.5);
        let inside=|pos:V,sz:V| (0..3).all(|i|(point[i]-pos[i]).abs()<sz[i]*0.5);
        let mut solid=inside([0.;3],size);
        for &(mode,center,extent) in &ops {
            let b=inside(center,extent);
            solid=match mode {"union"=>solid||b,"subtract"=>solid&&!b,_=>solid&&b};
        }
        solid
    }).collect();
    for (k,&solid) in filled.iter().enumerate() {
        if !solid {continue;}
        let id=indices(k);
        for axis in 0..3 {
            for side in 0..2 {
                let occluded=if side==0 {id[axis]>0 && filled[k-stride[axis]]}
                    else {id[axis]+1<dims[axis] && filled[k+stride[axis]]};
                if occluded {continue;}
                let corner=|u:usize,v:usize| {
                    let mut n=id;
                    n[axis]+=side;
                    n[(axis+1)%3]+=u;
                    n[(axis+2)%3]+=v;
                    std::array::from_fn(|i|planes[i][n[i]])
                };
                let (a,b,c,d)=(corner(0,0),corner(1,0),corner(1,1),corner(0,1));
                if side==0 {m.quad(a,d,c,b,color)} else {m.quad(a,b,c,d,color)}
            }
        }
    }
    if m.p.is_empty() {return Err("La découpe a supprimé tout le solide".into());}
    Ok(())
}

pub(super) fn smooth(points:Vec<V>, steps:usize)->Result<Vec<V>> {
    if steps==1 || points.len()<2 {return Ok(points);}
    if (points.len()-1)*steps>320 {return Err("Courbe trop dense (320 segments maximum)".into());}
    let mut out=vec![];
    for i in 0..points.len()-1 {
        let a=points[i.saturating_sub(1)];
        let b=points[i];
        let c=points[i+1];
        let d=points[(i+2).min(points.len()-1)];
        for j in 0..steps {
            let t=j as f32/steps as f32;
            out.push(std::array::from_fn(|k|b[k]+0.5*t*((c[k]-a[k])
                +t*(2.*a[k]-5.*b[k]+4.*c[k]-d[k]+t*(3.*(b[k]-c[k])+d[k]-a[k])))));
        }
    }
    out.push(*points.last().unwrap());
    Ok(out)
}

// Rain, downhill flux, entrainment, deposition, evaporation. Read from the
// previous step throughout a pass so the result doesn't depend on scan order.
pub(super) fn runoff(ground:&mut [f32],stride:usize,steps:usize) {
    if steps==0 {return;}
    let n=ground.len();
    let mut water=vec![0f32;n];
    let mut sediment=water.clone();
    let mut next=water.clone();
    let mut carried=water.clone();
    let mut change=water.clone();
    for _ in 0..steps {
        for w in &mut water {*w+=0.003;}
        next.fill(0.);
        carried.fill(0.);
        for i in 0..n {
            let mut j=i;
            let col=i%stride;
            for k in [i.saturating_sub(stride),(i+stride).min(n-1),i.saturating_sub(1),(i+1).min(n-1)] {
                if col.abs_diff(k%stride)>1 || (i.abs_diff(k)!=stride && i/stride!=k/stride) {continue;}
                if ground[k]+water[k]<ground[j]+water[j] {j=k;}
            }
            let drop=(ground[i]+water[i]-ground[j]-water[j]).max(0.);
            let flow=(0.45*drop).min(water[i]*0.85);
            let capacity=flow*(drop*12.).min(1.5);
            let delta=((sediment[i]-capacity)*0.45).clamp(-ground[i],1.-ground[i]);
            change[i]=delta;
            let load=sediment[i]-delta;
            let out=load*flow/water[i];
            next[j]+=flow;
            next[i]+=water[i]-flow;
            carried[j]+=out;
            carried[i]+=load-out;
        }
        for i in 0..n {
            ground[i]+=change[i];
            water[i]=next[i]*0.79;
            sediment[i]=carried[i];
        }
    }
    for i in 0..n {ground[i]=(ground[i]+sediment[i]).clamp(0.,1.);}
}

pub(super) fn scatter(a:&Value, seed:u32, positions:impl Iterator<Item=V>, scene:&mut geometry::Scene)->Result<usize>{
    let Some(cfg)=a.get("grove") else {return Ok(0);};
    if !cfg.is_object() || a["district"]==true {return Err("grove exige un terrain sans district".into());}
    let target=whole(cfg,"count",60,1,220)?;
    let gap=n(cfg,"spacing",3.,0.4,50.)?;
    let height=n(cfg,"height",4.,0.5,20.)?;
    let mut state=seed.wrapping_add(91);
    let mut rand=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state as f32/u32::MAX as f32};
    let mut sites:Vec<_>=positions.collect();
    let mut placed:Vec<V>=vec![];
    while !sites.is_empty() && placed.len()<target {
        let index=((rand()*sites.len() as f32) as usize).min(sites.len()-1);
        let [x,y,z]=sites.swap_remove(index);
        if placed.iter().any(|q|(q[0]-x).powi(2)+(q[2]-z).powi(2)<gap*gap){continue;}
        let h=height*(0.68+0.52*rand());
        let shade=0.7+0.5*rand();
        scene.0[3].cube([x,y+h*0.19,z],[h*0.064,h*0.5,h*0.064],[0.2,0.103,0.041]);
        for layer in 0..2 {
            let bottom=y+h*(0.22+0.27*layer as f32);
            let r=h*(0.246-0.058*layer as f32);
            let c=[0.036*shade,shade*(0.18+0.06*layer as f32),0.072*shade];
            let angle=rand()*6.28;
            let pt=|i:usize|{let a=angle+i as f32*std::f32::consts::TAU/6.;[x+r*a.cos(),bottom,z+r*a.sin()]};
            for j in 0..6 {
                scene.0[7].tri(pt(j+1),pt(j),[x,bottom+h*0.54,z],c);
                scene.0[7].tri(pt(j),pt(j+1),[x,bottom,z],c);
            }
        }
        placed.push([x,y,z]);
    }
    Ok(placed.len())
}

// Resolve vector paths to portable round-ended strokes. The centre is the
// anchor, so a nearly vertical stroke may be longer than the canvas width.
pub(super) fn vector_ui(a:&Value)->Result<Value>{
    let w=n(a,"width",1280.,320.,1920.)?;
    let h=n(a,"height",720.,240.,1080.)?;
    let mut ui=if a.get("elements").is_some() {compose::layout(a,w,h)?}
        else {json!({"version":2,"width":w,"height":h,"name":clean_name(a,"Interface"),"elements":[],"preset":"custom","adjustments":[]})};
    ui["referenceAspect"]=json!(w/h);
    let out=ui["elements"].as_array_mut().unwrap();
    for path in list(a,"paths",24)? {
        let color=s(path,"color","#FFFFFF");
        if color.len()!=7 || !color.starts_with('#') || !color[1..].bytes().all(|c|c.is_ascii_hexdigit()) {
            return Err("Tracé : couleur #RRGGBB attendue".into());
        }
        let thickness=n(path,"thickness",3.,1.,40.)?;
        let mut points=vec![];
        for v in list(path,"points",64)? {
            if v.as_array().map(Vec::len)!=Some(2) {return Err("Tracé : [x,y] normalisé requis".into());}
            let pair=triple(&json!([v[0],v[1],0]),0.,1.)?;
            points.push([pair[0]*w,pair[1]*h,0.]);
        }
        if points.len()<2 {return Err("Tracé trop court".into());}
        if path["closed"]==true && points.first()!=points.last(){points.push(points[0]);}
        for pair in smooth(points,whole(path,"curveSteps",1,1,16)?)?.windows(2) {
            let [x,y,_]=pair[0];
            let [dx,dy,_]=sub(pair[1],pair[0]);
            let length=dx.hypot(dy);
            if length<0.001 {continue;}
            if out.len()>=150 {return Err("150 calques et segments maximum".into());}
            if pair.iter().any(|v|v[0]<0. || v[0]>w || v[1]<0. || v[1]>h) {
                return Err("Courbe hors canevas : rapprocher les points du centre".into());
            }
            let name=format!("VFLine{}",out.len()+1);
            if out.iter().any(|e|e["name"]==name) {return Err("Nom de tracé réservé".into());}
            out.push(json!({"type":"stroke","name":name,"color":color,"rotation":dy.atan2(dx).to_degrees(),
                "x":(x+0.5*dx)/w,"y":(y+0.5*dy)/h,"w":(length+thickness)/w,"h":thickness/h,
                "radius":thickness/2.}));
        }
    }
    if !out.iter().any(|e|e["type"]=="stroke"){return Err("Tracé dégénéré".into());}
    Ok(ui)
}

// Semi-implicit spring integrated at <= 1/120 s. Each channel reads from
// the authored frames, independent of the order of the secondary tracks.
pub(super) fn follow(a:&Value,frames:&mut [Value])->Result<()> {
    if a.get("follow").is_none(){return Ok(());}
    let mut used=std::collections::BTreeSet::new();
    let joint=|name:&str|frames[0]["poses"].as_array().unwrap().iter().position(|p|p["name"]==name)
        .filter(|&i|i!=0).ok_or_else(||format!("Articulation inconnue : {name}"));
    let mut channels=vec![];
    for track in list(a,"follow",12)? {
        let driver=joint(s(track,"driver",""))?;
        let target=joint(s(track,"joint",""))?;
        if !used.insert(target){return Err("Suivi en double".into());}
        let weight=n(track,"weight",0.5,-1.,1.)?;
        let freq=n(track,"frequency",3.,0.5,10.)?*std::f32::consts::TAU;
        let damping=n(track,"damping",0.75,0.3,1.)?;
        let source=frames.iter().map(|f|triple(&f["poses"][driver]["rotation"],-100000.,100000.)).collect::<Result<Vec<_>>>()?;
        channels.push((target,weight,freq,damping,source));
    }
    let cycle=a["loop"]==true;
    for (target,weight,freq,damping,source) in channels {
        let mut angle=source[0];
        let mut velocity=[0f32;3];
        let mut offsets=vec![[0.;3];frames.len()];
        for _ in 0..if cycle {4}else{1} {
            offsets[0]=angle;
            for k in 1..frames.len() {
                let t=|i:usize|frames[i]["time"].as_f64().unwrap() as f32;
                let dt=t(k)-t(k-1);
                let steps=(dt*120.).ceil().max(1.) as usize;
                let h=dt/steps as f32;
                for i in 1..=steps {
                    for j in 0..3 {
                        let arc=|v:f32|(v+180.).rem_euclid(360.)-180.;
                        let desired=source[k-1][j]+arc(source[k][j]-source[k-1][j])*i as f32/steps as f32;
                        velocity[j]+=h*(freq*freq*arc(desired-angle[j])-2.*damping*freq*velocity[j]);
                        angle[j]=arc(angle[j]+velocity[j]*h);
                    }
                }
                offsets[k]=angle;
            }
        }
        if cycle {let first=offsets[0]; *offsets.last_mut().unwrap()=first;}
        for (frame,v) in frames.iter_mut().zip(offsets) {
            let pose=&mut frame["poses"][target];
            let base=triple(&pose["rotation"],-100000.,100000.)?;
            let result:V=std::array::from_fn(|j|base[j]+weight*v[j]);
            pose["rotation"]=json!(result);
        }
    }
    Ok(())
}

// First-order image sources for six rectangular room surfaces. The dry
// signal stays at t=0. Reflections are delayed relative to the direct path.
pub(super) fn reflections(a:&Value,l:&mut [f32],r:&mut [f32],sr:u32)->Result<()> {
    let Some(room)=a.get("acoustics") else{return Ok(());};
    let size=triple(&room["size"],1.,150.)?;
    let src=triple(&room["source"],0.,150.)?;
    let ear=triple(&room["listener"],0.,150.)?;
    let absorption=n(room,"absorption",0.35,0.,1.)?;
    let wet=n(room,"wet",0.6,0.,1.)?;
    let norm=|p:V|sub(p,ear).iter().map(|v|v*v).sum::<f32>().sqrt();
    let direct=norm(src);
    let mono:Vec<_>=l.iter().zip(r.iter()).map(|(x,y)|(x+y)*0.5).collect();
    for axis in 0..3 {
        if src[axis]>size[axis] || ear[axis]>size[axis] {return Err("Source ou auditeur hors de la pièce".into());}
        for wall in [0.,size[axis]] {
            let mut mirror=src;
            mirror[axis]=wall*2.-src[axis];
            let distance=norm(mirror);
            let delay=((distance-direct).max(0.)*sr as f32/343.).round() as usize;
            if delay>=l.len(){continue;}
            let gain=wet*(1.-absorption)*(direct+1.)/(distance+1.);
            let pan=((mirror[0]-ear[0])/distance.max(0.001)).clamp(-1.,1.);
            let (right,left)=((pan+1.)*std::f32::consts::FRAC_PI_4).sin_cos();
            let mut filtered=0.;
            for i in delay..l.len() {
                filtered+=(mono[i-delay]-filtered)*(1.-0.85*absorption);
                l[i]+=filtered*gain*left;
                r[i]+=filtered*gain*right;
            }
        }
    }
    Ok(())
}

pub(super) fn field(a:&Value)->Result<Value>{
    let f=&a["field"];
    if !f.is_object(){return Err("field : objet requis".into());}
    let mut result=if a.get("emitters").is_some(){compose::effects(a)?}else{
        json!({"name":clean_name(a,"Particules"),"preset":"custom","position":vector(a,"position",[0.,3.,0.],-5000.,5000.)?})
    };
    result["field"]=json!({
        "count":whole(f,"count",16,1,36)?,
        "color":rgb(f,"color",[1.,0.54,0.12])?,
        "velocity":vector(f,"velocity",[0.,8.,0.],-60.,60.)?,
        "jitter":n(f,"jitter",4.,0.,24.)?,
        "gravity":n(f,"gravity",18.,0.,100.)?,
        "turbulence":n(f,"turbulence",5.,0.,50.)?,
        "bounce":n(f,"bounce",0.48,0.,0.95)?,
        "life":n(f,"life",2.,0.2,5.)?,
        "radius":n(f,"radius",0.06,0.02,0.5)?,
        "pulse":n(f,"pulse",0.,0.,4.)?,
        "seed":whole(f,"seed",7,0,100000)?
    });
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_cut_volume_and_spline_endpoints(){
        let mut m=Mesh::default();
        boolean_box(&mut m,&json!({"boolean":[{"size":[1,1,3]}]}),[2.;3],[1.;3]).unwrap();
        let volume:f32=m.p.chunks_exact(9).map(|p|
            (p[0]*(p[4]*p[8]-p[5]*p[7])+p[1]*(p[5]*p[6]-p[3]*p[8])+p[2]*(p[3]*p[7]-p[4]*p[6]))/6.
        ).sum();
        assert!((volume-6.).abs()<0.0001);
        let path=vec![[0.;3],[1.,2.,3.],[4.;3]];
        let curve=smooth(path.clone(),5).unwrap();
        assert_eq!(curve.len(),11);
        assert_eq!(curve[5],path[1]);
        assert_eq!(curve[10],path[2]);
    }
    #[test]
    fn sediment_conservation_and_tree_exclusion(){
        let mut y=vec![0.2;81];y[40]=0.91;
        let before=y.iter().sum::<f32>();
        runoff(&mut y,9,16);
        assert!(y[40]<0.91 && (before-y.iter().sum::<f32>()).abs()<0.001);
        let a=json!({"rainSteps":12,"grove":{"count":5},"width":20,"depth":20,
            "corridors":[{"points":[[0,0],[1,1]],"width":100,"level":0.55}]});
        let (_,v)=mesh(&a,true).unwrap();
        assert_eq!(v["trees"],0);
        let (_,v)=mesh(&json!({"width":120,"depth":120,"height":3,"water":0,"island":false,
            "grove":{"count":5},"rainSteps":6}),true).unwrap();
        assert_eq!(v["trees"],5);
    }
    #[test]
    fn smooth_strokes_and_secondary_motion(){
        let paths=ui(&json!({"paths":[{"points":[[0.1,0.2],[0.5,0.4],[0.8,0.7]],"curveSteps":4}]})).unwrap();
        assert_eq!(paths["elements"].as_array().unwrap().len(),8);
        let mut input=creative::expand("animation",json!({"gait":{}})).unwrap();
        let raw=animation(&input).unwrap();
        input["follow"]=json!([{"joint":"Head","driver":"UpperTorso","weight":-0.45}]);
        let baked=animation(&input).unwrap();
        assert_ne!(raw["frames"][4]["poses"][3],baked["frames"][4]["poses"][3]);
        assert_eq!(baked["frames"][0]["poses"],baked["frames"][24]["poses"]);
        input["follow"][0]["joint"]=json!("Unknown");
        assert!(animation(&input).is_err());
    }
    #[test]
    fn bounded_fields_and_directional_reflections(){
        assert!(field(&json!({"field":{"count":37}})).is_err());
        let v=field(&json!({"field":{"count":9,"bounce":0.71}})).unwrap();
        assert_eq!(v["field"]["count"],9);
        let mut l=vec![0.;4096];let mut r=l.clone();
        l[0]=1.;r[0]=1.;
        reflections(&json!({"acoustics":{"size":[8,5,7],"source":[1,2,3],"listener":[2,2,3]}}),&mut l,&mut r,22050).unwrap();
        assert_eq!(l[0],1.);
        assert_ne!(l,r);
        assert!(l[1..].iter().any(|x|*x>0.));
    }
    #[test]
    fn seeded_score_reproducible_with_percussion(){
        let song=|seed|creative::expand("music",json!({"seed":seed,"harmony":{"lead":"fm",
            "degrees":[1,4,5,1],"percussion":true,"dynamics":[0.1,0.5,0.9,0.4]}})).unwrap();
        let first=song(12);
        assert_eq!(first,song(12));
        assert_ne!(first,song(13));
        let (_,payload)=wav(&first,true).unwrap();
        assert!(payload["score"].as_array().unwrap().iter().any(|n|n[4]==9));
    }
}
