use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, String>;
fn err(e: impl ToString) -> String {
    e.to_string()
}
fn n(args: &Value, key: &str, default: f32, min: f32, max: f32) -> Result<f32> {
    let x = match args.get(key) {
        None => default,
        Some(v) => v.as_f64().ok_or_else(|| format!("{key}: nombre attendu"))? as f32,
    };
    if !x.is_finite() || x < min || x > max {
        return Err(format!("{key}: hors limites [{min},{max}]"));
    }
    Ok(x)
}
fn s<'a>(args: &'a Value, key: &str, default: &'a str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or(default)
}
fn rgb(a: &Value, key: &str, default: [f32; 3]) -> Result<[f32; 3]> {
    let Some(v) = a.get(key) else {
        return Ok(default);
    };
    let a = v.as_array().ok_or("RGB : tableau requis")?;
    if a.len() != 3 {
        return Err("RGB : 3 valeurs requises".into());
    }
    let mut r = [0.; 3];
    for (i, x) in a.iter().enumerate() {
        r[i] = x.as_f64().ok_or("RGB invalide")? as f32;
        if !r[i].is_finite() || !(0.0..=1.0).contains(&r[i]) {
            return Err("RGB : valeurs 0 à 1".into());
        }
    }
    Ok(r)
}
fn clean_name(a: &Value, default: &str) -> String {
    let name = s(a, "name", default).replace(['\r', '\n', '\t'], " ");
    let name = name.trim();
    if name.is_empty() {
        default.into()
    } else {
        name.chars().take(80).collect()
    }
}
pub fn project(path: &str) -> Result<PathBuf> {
    let root = fs::canonicalize(path).map_err(err)?;
    if !root.is_dir() {
        return Err("Choisir un dossier de projet valide".into());
    }
    Ok(root)
}
pub fn asset_dir(path: &str) -> Result<PathBuf> {
    let root = project(path)?;
    let mut target = root.clone();
    for dir in [".vibeforge", "assets"] {
        target.push(dir);
        if !target.exists() {
            fs::create_dir(&target).map_err(err)?;
        }
        let canonical = fs::canonicalize(&target).map_err(err)?;
        if !canonical.starts_with(&root) {
            return Err("Dossier d'assets hors projet".into());
        }
        target = canonical;
    }
    Ok(target)
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Asset {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub file: String,
    pub bytes: u64,
    pub created: u64,
    pub payload: Value,
}
#[path = "outputs.rs"]
mod outputs;
#[path = "production.rs"]
pub mod production;
fn write_asset(
    root: &Path,
    kind: &str,
    name: String,
    ext: &str,
    bytes: Vec<u8>,
    mut payload: Value,
    extras: outputs::Extras,
) -> Result<Asset> {
    let id = Uuid::new_v4().simple().to_string();
    let file = format!("{id}.{ext}");
    let more: Vec<String> = extras
        .iter()
        .map(|(ext, _)| format!("{id}.{ext}"))
        .collect();
    if !more.is_empty() {
        payload["exports"] = json!(more);
    }
    payload["extraBytes"] = json!(extras.iter().map(|(_, b)| b.len()).sum::<usize>());
    let asset = Asset {
        id: id.clone(),
        kind: kind.into(),
        name,
        file,
        bytes: bytes.len() as u64,
        created: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        payload,
    };
    let metadata = serde_json::to_vec(&asset).map_err(err)?;
    if metadata.len() > 512000 {
        return Err("Métadonnées trop volumineuses".into());
    }
    let mut created = Vec::new();
    let mut store = |name: &str, data: &[u8]| -> Result<()> {
        use std::io::Write;
        let path = root.join(name);
        let mut f = std::fs::File::create_new(&path).map_err(err)?;
        created.push(path);
        f.write_all(data).map_err(err)
    };
    let written = (|| -> Result<()> {
        store(&asset.file, &bytes)?;
        for (name, (_, data)) in more.iter().zip(extras.iter()) {
            store(name, data)?
        }
        store(&format!("{id}.meta.json"), &metadata)
    })();
    if let Err(e) = written {
        for file in created {
            let _ = fs::remove_file(file);
        }
        return Err(e);
    }
    Ok(asset)
}
pub fn assets(path: &str) -> Result<Vec<Asset>> {
    if !project(path)?.join(".vibeforge").join("assets").exists() {
        return Ok(vec![]);
    }
    let dir = asset_dir(path)?;
    let mut out = Vec::new();
    for file in fs::read_dir(dir).map_err(err)?.take(10000).flatten() {
        if !file.file_name().to_string_lossy().ends_with(".meta.json") {
            continue;
        }
        if file.file_type().map(|t| !t.is_file()).unwrap_or(true) {
            continue;
        }
        if file.metadata().map(|x| x.len() > 512000).unwrap_or(true) {
            continue;
        }
        if let Ok(v) = fs::read(file.path()) {
            if let Ok(a) = serde_json::from_slice::<Asset>(&v) {
                out.push(a);
            }
        }
    }
    out.sort_by(|a, b| b.created.cmp(&a.created));
    out.truncate(500);
    Ok(out)
}
pub fn asset_bytes(path: &str, id: &str) -> Result<Vec<u8>> {
    if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Identifiant invalide".into());
    }
    let dir = asset_dir(path)?;
    let asset = assets(path)?
        .into_iter()
        .find(|x| x.id == id)
        .ok_or("Asset introuvable")?;
    if !asset.file.starts_with(id) || asset.file.contains(['/', '\\']) {
        return Err("Chemin invalide".into());
    }
    let f = fs::canonicalize(dir.join(asset.file)).map_err(err)?;
    if !f.starts_with(&dir) || fs::metadata(&f).map_err(err)?.len() > 20 * 1024 * 1024 {
        return Err("Asset trop volumineux ou hors projet".into());
    }
    fs::read(f).map_err(err)
}

#[derive(Default)]
struct Mesh {
    p: Vec<f32>,
    normal: Vec<f32>,
    color: Vec<f32>,
}
type V = [f32; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn normal(a: V, b: V, c: V) -> V {
    let x = sub(b, a);
    let y = sub(c, a);
    let n = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    let l = (n.iter().map(|x| x * x).sum::<f32>()).sqrt();
    if l < 1e-8 {
        [0., 1., 0.]
    } else {
        [n[0] / l, n[1] / l, n[2] / l]
    }
}
impl Mesh {
    fn tri(&mut self, a: V, b: V, c: V, color: V) {
        let u = sub(b, a);
        let v = sub(c, a);
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        if cross.iter().all(|x| x.abs() < 1e-10) {
            return;
        }
        let n = normal(a, b, c);
        for p in [a, b, c] {
            self.p.extend(p);
            self.normal.extend(n);
            self.color.extend(color)
        }
    }
    fn quad(&mut self, a: V, b: V, c: V, d: V, color: V) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color)
    }
    fn cube(&mut self, c: V, size: V, col: V) {
        let [x, y, z] = c;
        let [w, h, d] = [size[0] / 2., size[1] / 2., size[2] / 2.];
        let a = [x - w, y - h, z - d];
        let b = [x + w, y - h, z - d];
        let c = [x + w, y + h, z - d];
        let d0 = [x - w, y + h, z - d];
        let e = [x - w, y - h, z + d];
        let f = [x + w, y - h, z + d];
        let g = [x + w, y + h, z + d];
        let h0 = [x - w, y + h, z + d];
        self.quad(a, d0, c, b, col);
        self.quad(e, f, g, h0, col);
        self.quad(a, e, h0, d0, col);
        self.quad(b, c, g, f, col);
        self.quad(d0, h0, g, c, col);
        self.quad(a, b, f, e, col);
    }
    fn lathe(&mut self, rings: &[(f32, f32)], segments: usize, col: V) {
        for j in 0..rings.len() - 1 {
            let (y0, r0) = rings[j];
            let (y1, r1) = rings[j + 1];
            for i in 0..segments {
                let a = i as f32 * std::f32::consts::TAU / segments as f32;
                let b = (i + 1) as f32 * std::f32::consts::TAU / segments as f32;
                self.quad(
                    [a.cos() * r0, y0, a.sin() * r0],
                    [a.cos() * r1, y1, a.sin() * r1],
                    [b.cos() * r1, y1, b.sin() * r1],
                    [b.cos() * r0, y0, b.sin() * r0],
                    col,
                );
            }
        }
    }
}
#[path = "procedural.rs"]
mod procedural;
#[path = "creative.rs"]
mod creative;
#[path = "geometry.rs"]
mod geometry;
#[path = "surfaces.rs"]
mod surfaces;
fn list<'a>(a: &'a Value, k: &str, max: usize) -> Result<&'a Vec<Value>> {
    a[k].as_array()
        .filter(|v| !v.is_empty() && v.len() <= max)
        .ok_or_else(|| format!("{k} doit contenir 1 à {max} éléments"))
}
fn whole(a: &Value, k: &str, default: usize, min: usize, max: usize) -> Result<usize> {
    let v = n(a, k, default as f32, min as f32, max as f32)?;
    if v.fract() != 0. {
        return Err(format!("{k} doit être entier"));
    }
    Ok(v as usize)
}
fn triple(v: &Value, min: f32, max: f32) -> Result<V> {
    let arr = v
        .as_array()
        .filter(|v| v.len() == 3)
        .ok_or("Vecteur à trois valeurs requis")?;
    let mut out = [0.; 3];
    for (i, x) in arr.iter().enumerate() {
        let v = x.as_f64().ok_or("Nombre requis")? as f32;
        if !(min..=max).contains(&v) {
            return Err("Vecteur hors limites".into());
        }
        out[i] = v
    }
    Ok(out)
}
fn vector(a: &Value, k: &str, default: V, min: f32, max: f32) -> Result<V> {
    match a.get(k) {
        Some(v) => triple(v, min, max),
        None => Ok(default),
    }
}
fn encode_glb(gltf: Value, mut bin: Vec<u8>) -> Result<Vec<u8>> {
    let mut j = serde_json::to_vec(&gltf).map_err(err)?;
    while j.len() % 4 != 0 {
        j.push(b' ')
    }
    while bin.len() % 4 != 0 {
        bin.push(0)
    }
    let mut out = b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());
    out.extend(((12 + 8 + j.len() + 8 + bin.len()) as u32).to_le_bytes());
    out.extend((j.len() as u32).to_le_bytes());
    out.extend(0x4e4f534au32.to_le_bytes());
    out.extend(j);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(0x004e4942u32.to_le_bytes());
    out.extend(bin);
    Ok(out)
}
fn mesh(a: &Value, terrain: bool) -> Result<(Vec<u8>, Value)> {
    if terrain {
        return geometry::terrain(a);
    }
    if a.get("parts").is_some() || a.get("modules").is_some() {
        return geometry::compose(a);
    }
    let preset = s(a, "preset", "building");
    if preset == "building" {
        return geometry::building(a);
    }
    let mut scene = geometry::Scene::new();
    let m = &mut scene.0[7];
    let w = n(a, "width", 8., 1., 100.)?;
    let h = n(a, "height", 8., 1., 80.)?;
    let d = n(a, "depth", 6., 1., 100.)?;
    let c = rgb(a, "color", [0.62, 0.73, 0.68])?;
    match preset {
        "crate" => {
            m.cube([0., h / 2., 0.], [w, h, d], c);
            for t in [-1., 1.] {
                m.cube(
                    [t * w * 0.4, h / 2., -d / 2. - 0.04],
                    [w * 0.1, h, 0.12],
                    [0.29, 0.22, 0.15],
                );
                m.cube(
                    [0., h / 2. + t * h * 0.39, -d / 2. - 0.05],
                    [w, h * 0.10, 0.12],
                    [0.29, 0.22, 0.15],
                );
            }
        }
        "pillar" => {
            let r = w.min(d) / 2.;
            m.lathe(
                &[
                    (0., 0.),
                    (0., r),
                    (0.14 * h, r),
                    (0.18 * h, r * 0.7),
                    (0.82 * h, r * 0.7),
                    (0.88 * h, r),
                    (h, r),
                    (h, 0.),
                ],
                32,
                c,
            );
        }
        "sphere" => {
            let r = w.min(d) / 2.;
            let mut rings = Vec::new();
            for i in 0..=24 {
                let a = std::f32::consts::PI * i as f32 / 24.;
                rings.push((
                    h * (1. - a.cos()) / 2.,
                    if i == 24 { 0. } else { r * a.sin().abs() },
                ));
            }
            m.lathe(&rings, 32, c);
        }
        "arch" => {
            let radius = w / 2.;
            let thick = (w * 0.14).max(0.25);
            let height = (h - radius).max(0.5);
            for sign in [-1., 1.] {
                m.cube(
                    [sign * (radius - thick / 2.), height / 2., 0.],
                    [thick, height, d],
                    c,
                );
            }
            for i in 0..24 {
                let a = i as f32 * std::f32::consts::PI / 24.;
                let b = (i + 1) as f32 * std::f32::consts::PI / 24.;
                let pt = |ang: f32, r: f32, z: f32| [r * ang.cos(), height + r * ang.sin(), z];
                let inn = radius - thick;
                let f = -d / 2.;
                let k = d / 2.;
                m.quad(
                    pt(a, inn, f),
                    pt(a, radius, f),
                    pt(b, radius, f),
                    pt(b, inn, f),
                    c,
                );
                m.quad(
                    pt(a, inn, k),
                    pt(b, inn, k),
                    pt(b, radius, k),
                    pt(a, radius, k),
                    c,
                );
                m.quad(
                    pt(a, radius, f),
                    pt(a, radius, k),
                    pt(b, radius, k),
                    pt(b, radius, f),
                    c,
                );
                m.quad(
                    pt(a, inn, f),
                    pt(b, inn, f),
                    pt(b, inn, k),
                    pt(a, inn, k),
                    c,
                );
            }
        }
        _ => return Err("Preset 3D inconnu".into()),
    }
    scene.finish(preset, a, &[])
}
#[path = "compose.rs"]
mod compose;
fn ui(a: &Value) -> Result<Value> {
    if a.get("paths").is_some(){return procedural::vector_ui(a);}
    let preset = s(a, "preset", "hud");
    let title = clean_name(a, "Interface VibeForge");
    let (w, h) = (
        n(a, "width", 1280., 320., 1920.)?,
        n(a, "height", 720., 240., 1080.)?,
    );
    if a.get("elements").is_some() {
        return compose::layout(a, w, h);
    }
    let col = rgb(a, "color", [0.46, 0.90, 0.72])?;
    let hex = format!(
        "#{:02X}{:02X}{:02X}",
        (col[0] * 255.) as u8,
        (col[1] * 255.) as u8,
        (col[2] * 255.) as u8
    );
    let elements = match preset {
        "hud" => {
            json!([{"type":"frame","name":"Panel","x":0.03,"y":0.78,"w":0.29,"h":0.18,"color":"#121C24","radius":12},{"type":"label","name":"Title","x":0.05,"y":0.80,"w":0.25,"h":0.04,"text":title,"color":"#FFFFFF","fontSize":18},{"type":"bar","name":"Health","x":0.05,"y":0.87,"w":0.24,"h":0.024,"color":hex,"value":0.78},{"type":"label","name":"HealthLabel","x":0.05,"y":0.90,"w":0.24,"h":0.04,"text":"78 / 100","color":"#C7D5D5","fontSize":15}])
        }
        "menu" => {
            json!([{"type":"frame","name":"Panel","x":0.31,"y":0.18,"w":0.38,"h":0.64,"color":"#15212A","radius":14},{"type":"label","name":"Title","x":0.35,"y":0.24,"w":0.30,"h":0.08,"text":title,"color":"#FFFFFF","fontSize":28},{"type":"button","name":"Play","x":0.36,"y":0.40,"w":0.28,"h":0.09,"text":"Jouer","color":hex,"fontSize":20},{"type":"button","name":"Settings","x":0.36,"y":0.53,"w":0.28,"h":0.09,"text":"Paramètres","color":"#344650","fontSize":18},{"type":"button","name":"Exit","x":0.36,"y":0.66,"w":0.28,"h":0.09,"text":"Retour","color":"#344650","fontSize":18}])
        }
        "inventory" => {
            let mut items = vec![
                json!({"type":"frame","name":"Panel","x":0.25,"y":0.20,"w":0.50,"h":0.60,"color":"#17222B","radius":12}),
                json!({"type":"label","name":"Title","x":0.29,"y":0.24,"w":0.42,"h":0.08,"text":title,"color":"#FFFFFF","fontSize":24}),
            ];
            for row in 0..3 {
                for col in 0..4 {
                    items.push(json!({"type":"button","name":format!("Slot_{row}_{col}"),"x":0.29+col as f32*0.108,"y":0.35+row as f32*0.13,"w":0.095,"h":0.11,"color":if row==0 && col==0 {hex.as_str()} else {"#344650"},"text":"","fontSize":16}));
                }
            }
            json!(items)
        }
        _ => return Err("Preset 2D inconnu".into()),
    };
    Ok(json!({"version":1,"name":title,"width":w,"height":h,"preset":preset,"elements":elements}))
}
fn animation(a: &Value) -> Result<Value> {
    let duration = n(a, "duration", 2., 0.5, 12.)?;
    let rig = s(a, "rig", "R15");
    if rig != "R6" && rig != "R15" {
        return Err("Rig R6/R15 requis".into());
    }
    if a.get("tracks").is_some() {
        return compose::animate(a, rig, duration);
    }
    if a.get("follow").is_some(){return Err("follow nécessite tracks ou gait".into());}
    let preset = s(a, "preset", "wave");
    if !["wave", "walk", "idle"].contains(&preset) {
        return Err("Animation inconnue".into());
    }
    let names = if rig == "R15" {
        [
            "UpperTorso",
            "Head",
            "LeftUpperArm",
            "RightUpperArm",
            "LeftUpperLeg",
            "RightUpperLeg",
        ]
    } else {
        [
            "Torso",
            "Head",
            "Left Arm",
            "Right Arm",
            "Left Leg",
            "Right Leg",
        ]
    };
    let mut frames = Vec::new();
    for i in 0..=12 {
        let f = i as f32 / 12.;
        let p = (f * std::f32::consts::TAU).sin();
        let (arm_l, arm_r, leg_l, leg_r, roll) = match preset {
            "wave" => (0., -15., 0., 0., -125. - p * 20.),
            "walk" => (p * 32., -p * 32., -p * 30., p * 30., 0.),
            _ => (p * 4., -p * 4., 0., 0., 0.),
        };
        let mut poses = vec![json!({"name":"HumanoidRootPart","rotation":[0.,0.,0.]})];
        let base = if rig == "R15" {
            poses.push(
                json!({"name":"LowerTorso","parent":"HumanoidRootPart","rotation":[0.,0.,0.]}),
            );
            "LowerTorso"
        } else {
            "HumanoidRootPart"
        };
        let hips = if rig == "R15" { base } else { names[0] };
        poses.extend([
            json!({"name":names[0],"parent":base,"rotation":[0.,p*2.,0.]}),
            json!({"name":names[1],"parent":names[0],"rotation":[0.,p*5.,0.]}),
            json!({"name":names[2],"parent":names[0],"rotation":[arm_l,0.,0.]}),
            json!({"name":names[3],"parent":names[0],"rotation":[arm_r,0.,roll]}),
            json!({"name":names[4],"parent":hips,"rotation":[leg_l,0.,0.]}),
            json!({"name":names[5],"parent":hips,"rotation":[leg_r,0.,0.]}),
        ]);
        frames.push(json!({"time":duration*f,"poses":poses}));
    }
    Ok(
        json!({"name":clean_name(a,"Animation Forge"),"rig":rig,"preset":preset,"duration":duration,"loop":preset!="wave","frames":frames}),
    )
}
fn vfx(a: &Value) -> Result<Value> {
    let preset = s(a, "preset", "sparks");
    if !["sparks", "smoke", "magic"].contains(&preset) {
        return Err("Preset VFX inconnu".into());
    }
    Ok(
        json!({"name":clean_name(a,"Effet Forge"),"preset":preset,"rate":n(a,"rate",35.,1.,100.)?,"color":rgb(a,"color",[0.46,0.9,0.72])?,"position":[0,3,0],"lifetime":n(a,"lifetime",1.3,0.2,5.)?,"speed":n(a,"speed",4.,0.2,15.)?}),
    )
}
fn wav(a: &Value, music: bool) -> Result<(Vec<u8>, Value)> {
    if a.get(if music { "notes" } else { "layers" }).is_some() {
        return compose::audio(a, music);
    }
    if !music && a.get("acoustics").is_some(){return Err("acoustics nécessite des layers".into());}
    let preset = s(a, "preset", if music { "ambient" } else { "impact" });
    if music && !["ambient", "arcade", "tension"].contains(&preset)
        || !music && !["impact", "click", "laser", "wind"].contains(&preset)
    {
        return Err("Preset audio inconnu".into());
    }
    let dur = n(a, "duration", if music { 8. } else { 1. }, 0.1, 24.)?;
    let volume = n(a, "volume", 0.6, 0., 1.)?;
    let bpm = n(a, "bpm", 100., 50., 180.)?;
    let sr = 22050u32;
    let count = (dur * sr as f32) as usize;
    let mut pcm = Vec::with_capacity(count * 2);
    let mut seed = 1234567u32;
    let tau = std::f32::consts::TAU;
    let chord: [[f32; 3]; 4] = [
        [261.626, 329.628, 391.995],
        [220., 261.626, 329.628],
        [174.614, 220., 261.626],
        [195.998, 246.942, 293.665],
    ];
    for i in 0..count {
        let t = i as f32 / sr as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed as f64 / u32::MAX as f64 * 2. - 1.) as f32;
        let y = if music {
            let beats = t * bpm / 60.;
            let ix = ((beats / 4.).floor() as usize) % 4;
            let c = chord[ix];
            let beat = beats.fract();
            let lead = c[((beats * 2.).floor() as usize) % 3] * 2.;
            let pad = c.iter().map(|f| (tau * f * t).sin()).sum::<f32>() / 3.;
            let tone = (tau * lead * t).sin() * (-beat * 4.).exp();
            match preset {
                "arcade" => pad.signum() * 0.22 + tone.signum() * 0.18 * (-beat * 3.).exp(),
                "tension" => pad * 0.25 + (tau * 55. * t).sin() * 0.2 + noise * 0.035,
                _ => pad * 0.30 + tone * 0.17,
            }
        } else {
            match preset {
                "click" => {
                    (tau * 900. * t).sin() * (-t * 45.).exp() + noise * 0.12 * (-t * 30.).exp()
                }
                "laser" => (tau * (750. * t - 290. * t * t)).sin() * (-t * 3.).exp() * 0.65,
                "wind" => noise * 0.32 * (t * 2.).sin().abs(),
                _ => {
                    (tau * (100. * t - 30. * t * t)).sin() * (-t * 7.).exp() * 0.7
                        + noise * (-t * 14.).exp() * 0.35
                }
            }
        };
        let fade = (t / 0.015).min(1.).min(((dur - t) / 0.07).clamp(0., 1.));
        let v = (y * volume * fade).clamp(-1., 1.);
        pcm.extend(((v * 32767.) as i16).to_le_bytes());
    }
    pack_wave(pcm, dur, sr, bpm, preset)
}
pub(crate) fn pack_wave(
    pcm: Vec<u8>,
    dur: f32,
    sr: u32,
    bpm: f32,
    preset: &str,
) -> Result<(Vec<u8>, Value)> {
    let mut out = b"RIFF".to_vec();
    out.extend(((36 + pcm.len()) as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(sr.to_le_bytes());
    out.extend((sr * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend((pcm.len() as u32).to_le_bytes());
    out.extend(pcm);
    Ok((
        out,
        json!({"preset":preset,"duration":dur,"sampleRate":sr,"bpm":bpm,"original":true}),
    ))
}
// Shared by the agent preflight and the writer. Report all common unit errors together.
pub fn validate_recipe(kind: &str, a: &Value) -> Result<()> {
    let recipe = creative::expand(kind, a.clone())?;
    preflight(kind, &recipe)
}
pub fn preflight(kind:&str, a:&Value) -> Result<()> {
    let mut errors=Vec::new();
    let mut field=|v:&Value, path:String, lo:f64, hi:f64, unit:&str, example:&str| {
        if !v.as_f64().is_some_and(|x| (lo..=hi).contains(&x)) {
            errors.push(format!("{path} • {unit} [{lo}, {hi}] • exemple {example}"));
        }
    };
    let rows=|key:&str| a[key].as_array().into_iter().flatten().enumerate();
    match kind {
        "3d"=>for (i,p) in rows("parts") {
            for k in ["openingWidth","openingHeight"] {
                if let Some(v)=p.get(k) {field(v,format!("parts[{i}].{k}"),0.01,0.99,"proportion","0.65")}
            }
        },
        "world"=>for (i,c) in rows("corridors") {
            for (j,p) in c["points"].as_array().into_iter().flatten().enumerate(){
                for axis in 0..2 {field(&p[axis],format!("corridors[{i}].points[{j}][{axis}]"),0.,1.,"coordonnée normalisée","0.5")}
            }
        },
        "vfx"=>{
            if let Some(v)=a.get("speed"){field(v,"speed".into(),0.2,15.,"studs/s","4")}
            for (i,p) in rows("emitters") {
                if let Some(v)=p.get("speed"){field(v,format!("emitters[{i}].speed"),0.2,15.,"studs/s","4")}
            }
        },
        "sfx"|"music"=>if let Some(v)=a.get("duration"){field(v,"duration".into(),0.1,24.,"secondes","1.5")},
        _=>()
    }
    if errors.is_empty(){Ok(())}else{Err(errors.into_iter().take(16).collect::<Vec<_>>().join("\n"))}
}
#[path="refine.rs"]
pub mod refine;

struct Render {
    name: String,
    ext: &'static str,
    bytes: Vec<u8>,
    data: Value,
    extras: outputs::Extras,
}
impl Render {
    fn save(self, path:&str, kind:&str)->Result<Asset>{
        write_asset(&asset_dir(path)?,kind,self.name,self.ext,self.bytes,self.data,self.extras)
    }
}
pub fn generate(path: &str, kind: &str, a: Value) -> Result<Asset> {
    render(kind,a)?.save(path,kind)
}
fn render(kind:&str,a:Value)->Result<Render>{
    if !a.is_object() {
        return Err("Arguments JSON objet requis".into());
    }
    if serde_json::to_vec(&a).map_err(err)?.len() > 512000 {
        return Err("Requête trop grande".into());
    }
    let a = creative::expand(kind, a)?;
    preflight(kind,&a)?;
    let name = clean_name(
        &a,
        match kind {
            "3d" => "Modèle Forge",
            "world" => "Terrain Forge",
            "2d" => "Interface Forge",
            "animation" => "Animation Forge",
            "vfx" => "Effet Forge",
            "sfx" => "Son Forge",
            "music" => "Musique Forge",
            _ => return Err("Moteur inconnu".into()),
        },
    );
    let (ext, bytes, data) = match kind {
        "3d" | "world" => {
            let (b, m) = mesh(&a, kind == "world")?;
            ("glb", b, m)
        }
        "2d" | "animation" | "vfx" => {
            let v = match kind {
                "2d" => ui(&a)?,
                "animation" => animation(&a)?,
                "vfx" if a.get("field").is_some() => procedural::field(&a)?,
                "vfx" if a.get("emitters").is_some() => compose::effects(&a)?,
                _ => vfx(&a)?,
            };
            ("json", serde_json::to_vec_pretty(&v).map_err(err)?, v)
        }
        "sfx" | "music" => {
            let (b, m) = wav(&a, kind == "music")?;
            ("wav", b, m)
        }
        _ => return Err("Moteur inconnu".into()),
    };
    let mut data = data;
    let extras = outputs::check(kind, &bytes, &a, &mut data)?;
    Ok(Render{name,ext,bytes,data,extras})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn units_before_writing(){
        for (kind,args) in [("3d",json!({"parts":[{"openingWidth":5}]})),("world",json!({"corridors":[{"points":[[-1,0]]}]})),("sfx",json!({"duration":0.001})),("vfx",json!({"emitters":[{"speed":0}]}))] {
            assert!(preflight(kind,&args).unwrap_err().contains("exemple"));
        }
        preflight("vfx",&json!({"speed":0.2})).unwrap();
    }
    #[test]
    fn rig_tree_and_poles() {
        for rig in ["R6", "R15"] {
            let seq = animation(&json!({"rig":rig})).unwrap();
            let poses = seq["frames"][0]["poses"].as_array().unwrap();
            assert_eq!(poses[0]["name"], "HumanoidRootPart");
            for (i, p) in poses.iter().enumerate().skip(1) {
                assert!(poses[..i].iter().any(|a| a["name"] == p["parent"]));
            }
            assert_eq!(
                poses.last().unwrap()["parent"],
                if rig == "R15" { "LowerTorso" } else { "Torso" }
            );
        }
        let (_, m) = mesh(&json!({"preset":"sphere"}), false).unwrap();
        assert_eq!(m["triangles"], 32 * 46);
    }
    #[test]
    fn glb_mesh() {
        let (b, p) = mesh(&json!({"preset":"building"}), false).unwrap();
        assert_eq!(&b[..4], b"glTF");
        assert!(p["triangles"].as_u64().unwrap() > 30);
        assert_eq!(
            u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize,
            b.len()
        );
    }
    #[test]
    fn layouts() {
        let v = ui(&json!({"preset":"inventory"})).unwrap();
        assert_eq!(v["elements"].as_array().unwrap().len(), 14);
        assert!(ui(&json!({"preset":"invalid"})).is_err())
    }
    #[test]
    fn animation_and_audio() {
        let a = animation(&json!({"rig":"R15"})).unwrap();
        assert_eq!(a["frames"].as_array().unwrap().len(), 13);
        let (w, _) = wav(&json!({"duration":0.2}), false).unwrap();
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
    }
    #[test]
    fn blank_project_stays_empty() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().simple().to_string());
        fs::create_dir(&dir).unwrap();
        assert!(assets(dir.to_str().unwrap()).unwrap().is_empty());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn project_assets() {
        let root = std::env::temp_dir().join(format!("vf-test-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let p = root.to_string_lossy();
        let a = generate(&p, "3d", json!({"preset":"arch"})).unwrap();
        assert_eq!(assets(&p).unwrap().len(), 1);
        assert_eq!(&asset_bytes(&p, &a.id).unwrap()[..4], b"glTF");
        assert!(asset_bytes(&p, "../../hi").is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod advanced {
    use super::*;
    #[test]
    fn authored_outputs() {
        let examples: Value =
            serde_json::from_str(include_str!("../../tests/recipes.json")).unwrap();
        let dir = std::env::temp_dir().join(Uuid::new_v4().simple().to_string());
        fs::create_dir(&dir).unwrap();
        let root = dir.to_str().unwrap();
        for (kind, args) in examples.as_object().unwrap() {
            let a = generate(root, kind, args.clone()).unwrap();
            let b = asset_bytes(root, &a.id).unwrap();
            match kind.as_str() {
                "3d" => {
                    assert_eq!(a.payload["preset"], "assembly");
                    assert_eq!(a.payload["materials"], 4);
                    assert!(a.payload["triangles"].as_u64().unwrap() > 500)
                }
                "world" => {
                    assert_eq!(a.payload["triangles"], 28802);
                    assert_eq!(mesh(args, true).unwrap().0, b);
                    let mut next = args.clone();
                    next["seed"] = json!(52);
                    assert_ne!(mesh(&next, true).unwrap().0, b)
                }
                "2d" => assert_eq!(a.payload["elements"][1]["text"], "HÉLIPORT  04"),
                "animation" => {
                    let t = a.payload["frames"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|f| f["time"] == 1.0)
                        .unwrap();
                    assert_eq!(t["poses"][5]["name"], "LeftLowerArm");
                    assert_eq!(t["poses"][5]["rotation"][0], -80.0);
                }
                "vfx" => assert_eq!(a.payload["emitters"].as_array().unwrap().len(), 2),
                "music" | "sfx" => {
                    assert!(b[44..].iter().any(|x| *x != 0));
                    assert_eq!(a.payload["voices"], if kind == "music" { 3 } else { 2 })
                }
                _ => panic!(),
            }
        }
        assert_eq!(assets(root).unwrap().len(), 7);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn reject_invalid_inputs() {
        assert!(mesh(
            &json!({"parts":[{"shape":"sphere","segments":64,"count":64}]}),
            false
        )
        .is_err());
        assert!(ui(&json!({"elements":[{"type":"frame","x":0.95,"w":0.25}]})).is_err());
        assert!(
            animation(&json!({"tracks":[{"joint":"Head","keys":[{"time":1},{"time":0}]}]}))
                .is_err()
        );
        assert!(
            compose::effects(&json!({"emitters":[{"rate":100},{"rate":100},{"rate":100}]}))
                .is_err()
        );
        assert!(wav(
            &json!({"duration":1,"notes":[{"start":2,"length":10}]}),
            true
        )
        .is_err());
    }
}

#[cfg(test)]
mod production6 {
    use super::*;
    #[test]
    fn moving_parts_have_local_pivots_and_png_views() {
        let a = json!({"textured":true,"hinges":[{"pivot":[-1,0,0],"angle":90}],"parts":[{"shape":"box","material":"aluminium"},{"shape":"box","material":"wood","position":[0,1,0],"size":[2,2,0.12],"hinge":1}]});
        let (glb, meta) = mesh(&a, false).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let doc: Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        assert_eq!(doc["animations"][0]["channels"][0]["target"]["node"], 1);
        assert_eq!(doc["nodes"][1]["translation"][0], -1.);
        assert_eq!(meta["textures"], 2);
        assert_eq!(doc["images"].as_array().unwrap().len(), 6);
        for m in doc["materials"].as_array().unwrap() {
            assert_eq!(
                m["normalTexture"]["index"],
                m["pbrMetallicRoughness"]["baseColorTexture"]["index"]
                    .as_u64()
                    .unwrap()
                    + 1
            );
        }
        for image in doc["images"].as_array().unwrap() {
            let view = &doc["bufferViews"][image["bufferView"].as_u64().unwrap() as usize];
            let offset = 28 + len + view["byteOffset"].as_u64().unwrap() as usize;
            assert_eq!(&glb[offset + 1..offset + 4], b"PNG");
        }
        assert!(mesh(&json!({"parts":[{"shape":"box","hinge":3}]}), false).is_err());
        assert!(mesh(&json!({"lobby":true,"width":6}), false).is_err());
        let seed = json!({"terraces":6,"warp":0.2,"resolution":32});
        assert_ne!(
            mesh(&seed, true).unwrap().0,
            mesh(&json!({"resolution":32}), true).unwrap().0
        );
        assert_eq!(mesh(&seed, true).unwrap().0, mesh(&seed, true).unwrap().0);
    }
    #[test]
    fn layout_repairs_invalid_bounds_and_track_closes() {
        let v=ui(&json!({"autoFit":true,"elements":[{"type":"button","text":"Launch mission","x":0.95,"w":0.2,"fontSize":88}]})).unwrap();
        assert_eq!(v["adjustments"].as_array().unwrap().len(), 2);
        assert!(v["elements"][0]["x"].as_f64().unwrap() < 0.81);
        let clip=animation(&json!({"loop":true,"loopBlend":0.2,"tracks":[{"joint":"Head","keys":[{"time":0},{"time":1,"rotation":[70,0,0]}]}]})).unwrap();
        let frames = clip["frames"].as_array().unwrap();
        assert_eq!(
            frames.first().unwrap()["poses"],
            frames.last().unwrap()["poses"]
        );
        let mut fx = json!({"emitters":[{"curve":[{"time":0},{"time":0.5},{"time":1}]}]});
        assert_eq!(
            compose::effects(&fx).unwrap()["emitters"][0]["curve"][1]["time"],
            0.5
        );
        fx["emitters"][0]["curve"][1]["time"] = json!(1);
        assert!(compose::effects(&fx).is_err());
    }
    #[test]
    fn rhythmic_and_fm_controls_change_audio() {
        let mut fx = json!({"layers":[{"wave":"fm","frequency":320,"endFrequency":80}]});
        let before = wav(&fx, false).unwrap().0;
        fx["layers"][0]["fmRatio"] = json!(3);
        fx["layers"][0]["pitchCurve"] = json!(2);
        assert_ne!(before, wav(&fx, false).unwrap().0);
        let mut music = json!({"duration":2,"notes":[{"start":0.49,"midi":64,"tremolo":0.7}]});
        let before = wav(&music, true).unwrap().0;
        music["grid"] = json!(2);
        music["swing"] = json!(0.3);
        assert_ne!(before, wav(&music, true).unwrap().0);
    }
}

#[test]
fn loft_and_export() {
    let opts = json!({"parts":[{"shape":"loft","sections":[{"y":-0.5},{"y":0.5,"rx":0.25}]},{"shape":"opening"},{"shape":"extrude","polygon":[[0,0,0],[1,0,0],[0,0,1]],"subdivide":1}],"export":true});
    let (b, mut meta) = mesh(&opts, false).unwrap();
    let files = outputs::check("3d", &b, &opts, &mut meta).unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(
        std::str::from_utf8(&files[1].1)
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("f "))
            .count(),
        meta["triangles"].as_u64().unwrap() as usize
    );
    assert!(outputs::check("3d", &b[..b.len() - 1], &opts, &mut meta).is_err());
}
