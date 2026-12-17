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
fn write_asset(
    root: &Path,
    kind: &str,
    name: String,
    ext: &str,
    bytes: Vec<u8>,
    payload: Value,
) -> Result<Asset> {
    let id = Uuid::new_v4().simple().to_string();
    let file = format!("{id}.{ext}");
    fs::write(root.join(&file), &bytes).map_err(err)?;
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
    fs::write(
        root.join(format!("{id}.meta.json")),
        serde_json::to_vec_pretty(&asset).map_err(err)?,
    )
    .map_err(err)?;
    Ok(asset)
}
pub fn assets(path: &str) -> Result<Vec<Asset>> {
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
        if a == b || b == c || c == a {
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
    fn glb(&self) -> Result<Vec<u8>> {
        if self.p.is_empty() {
            return Err("Maillage vide".into());
        }
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for p in self.p.chunks_exact(3) {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let mut bin = Vec::<u8>::new();
        let mut views = Vec::new();
        for a in [&self.p, &self.normal, &self.color] {
            let start = bin.len();
            for x in a {
                bin.extend(x.to_le_bytes());
            }
            views.push(
                json!({"buffer":0,"byteOffset":start,"byteLength":bin.len()-start,"target":34962}),
            );
        }
        let count = self.p.len() / 3;
        let gltf = json!({"asset":{"version":"2.0","generator":"VibeForge Forge3D"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"COLOR_0":2},"material":0,"mode":4}]}],"materials":[{"pbrMetallicRoughness":{"metallicFactor":0.08,"roughnessFactor":0.76},"doubleSided":true}],"buffers":[{"byteLength":bin.len()}],"bufferViews":views,"accessors":[{"bufferView":0,"componentType":5126,"count":count,"type":"VEC3","min":lo,"max":hi},{"bufferView":1,"componentType":5126,"count":count,"type":"VEC3"},{"bufferView":2,"componentType":5126,"count":count,"type":"VEC3"}]});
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
}
fn mesh(a: &Value, terrain: bool) -> Result<(Vec<u8>, Value)> {
    let mut m = Mesh::default();
    let w = n(a, "width", 8., 1., 100.)?;
    let h = n(a, "height", 8., 1., 80.)?;
    let d = n(a, "depth", 6., 1., 100.)?;
    let c = rgb(a, "color", [0.62, 0.73, 0.68])?;
    let preset = if terrain {
        "terrain"
    } else {
        s(a, "preset", "building")
    };
    match preset {
        "building" => {
            let floors = n(a, "floors", 3., 1., 12.)?.round() as usize;
            let fh = h / floors as f32;
            m.cube([0., 0.15, 0.], [w + 0.9, 0.30, d + 0.9], [0.28, 0.31, 0.32]);
            m.cube([0., h / 2., d / 2. - 0.15], [w, h, 0.30], c);
            for side in [-1., 1.] {
                m.cube([side * (w / 2. - 0.15), h / 2., 0.], [0.30, h, d], c);
            }
            let bays = (w / 2.5).round().clamp(2., 20.) as usize;
            let bay = w / bays as f32;
            for floor in 0..floors {
                let y = floor as f32 * fh;
                m.cube([0., y + 0.09, 0.], [w, 0.18, d], c);
                m.cube(
                    [0., y + fh - 0.18, -d / 2.],
                    [w + 0.15, 0.35, 0.55],
                    [0.25, 0.29, 0.28],
                );
                for i in 0..bays {
                    let x = -w / 2. + (i as f32 + 0.5) * bay;
                    let entry = floor == 0 && i == bays / 2;
                    m.cube(
                        [x - bay / 2. + 0.10, y + fh / 2., -d / 2.],
                        [0.20, fh, 0.58],
                        c,
                    );
                    if !entry {
                        m.cube(
                            [x, y + fh * 0.52, -d / 2. + 0.05],
                            [bay - 0.25, fh * 0.69, 0.16],
                            [0.20, 0.39, 0.45],
                        );
                        m.cube(
                            [x, y + fh * 0.10, -d / 2.],
                            [bay - 0.22, fh * 0.20, 0.35],
                            c,
                        );
                    }
                }
            }
            m.cube(
                [0., h + 0.22, 0.],
                [w + 0.45, 0.44, d + 0.45],
                [0.31, 0.36, 0.36],
            );
            m.cube(
                [0., fh * 0.85, -d / 2. - 1.15],
                [w * 0.6, 0.18, 2.4],
                [0.25, 0.28, 0.28],
            );
        }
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
        "terrain" => {
            let res = n(a, "resolution", 40., 8., 96.)?.round() as usize;
            let seed = n(a, "seed", 7., 0., 100000.)?;
            let pt = |i: usize, j: usize| {
                let x = w * (i as f32 / res as f32 - 0.5);
                let z = d * (j as f32 / res as f32 - 0.5);
                let u = x / w;
                let v = z / d;
                let y = (0.50
                    + (u * 12. + seed).sin() * 0.16
                    + (v * 16. + seed * 0.6).cos() * 0.13
                    + (u * 14. + v * 10.).sin() * 0.11)
                    * h;
                [x, y, z]
            };
            for i in 0..res {
                for j in 0..res {
                    let p = pt(i, j);
                    let t = (p[1] / h).clamp(0., 1.);
                    let col = [0.13 + t * 0.38, 0.26 + t * 0.34, 0.14 + t * 0.25];
                    m.quad(p, pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j), col);
                }
            }
        }
        _ => return Err("Preset 3D inconnu".into()),
    }
    let triangles = m.p.len() / 9;
    Ok((
        m.glb()?,
        json!({"preset":preset,"triangles":triangles,"width":w,"height":h,"depth":d,"format":"GLB 2.0"}),
    ))
}
fn ui(a: &Value) -> Result<Value> {
    let preset = s(a, "preset", "hud");
    let title = clean_name(a, "Interface VibeForge");
    let (w, h) = (
        n(a, "width", 1280., 320., 1920.)?,
        n(a, "height", 720., 240., 1080.)?,
    );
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
pub fn generate(path: &str, kind: &str, a: Value) -> Result<Asset> {
    if !a.is_object() {
        return Err("Arguments JSON objet requis".into());
    }
    let root = asset_dir(path)?;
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
    write_asset(&root, kind, name, ext, bytes, data)
}
#[cfg(test)]
mod tests {
    use super::*;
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
