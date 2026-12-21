//! Mesh assembly in Y-up coordinates. One draw group per surface finish.
use super::*;
const SURFACES: [(&str, f32, f32, f32); 15] = [
    ("concrete", 0., 0.85, 1.),
    ("aluminium", 0.76, 0.31, 1.),
    ("glass", 0.08, 0.12, 0.43),
    ("wood", 0., 0.62, 1.),
    ("light", 0., 0.36, 1.),
    ("stone", 0., 0.93, 1.),
    ("water", 0.12, 0.15, 0.84),
    ("paint", 0.03, 0.47, 1.),
    ("steel", 0.92, 0.42, 1.),
    ("asphalt", 0., 0.96, 1.),
    ("leather", 0., 0.63, 1.),
    ("plastic", 0., 0.41, 1.),
    ("fabric", 0., 0.94, 1.),
    ("wet", 0., 0.18, 1.),
    ("weathered", 0.56, 0.79, 1.),
];
pub(super) struct Scene(pub(super) Vec<Mesh>);
impl Scene {
    pub(super) fn new() -> Self {
        Self(SURFACES.iter().map(|_| Mesh::default()).collect())
    }
    fn block(&mut self, mat: usize, p: V, sz: V, c: V) {
        self.0[mat].cube(p, sz, c)
    }
    pub(super) fn finish(
        self,
        name: &str,
        opts: &Value,
        hinges: &[Value],
    ) -> Result<(Vec<u8>, Value)> {
        let mut buffers = Vec::<u8>::new();
        let mut views = vec![];
        let mut access = vec![];
        let mut primitives = vec![];
        let mut mats = vec![];
        let mut triangles = 0;
        let mut meshes = Vec::<Value>::new();
        let mut group = 0;
        let mut owners = Vec::new();
        let mut owner = 0;
        for (i, m) in self.0.iter().enumerate() {
            if m.p.is_empty() {
                continue;
            }
            if owner != i / SURFACES.len() {
                if group > 0 {
                    owners.push(owner);
                    meshes.push(json!({"primitives":std::mem::take(&mut primitives)}));
                    group = 0;
                }
                owner = i / SURFACES.len();
            }
            let (kind, metal, rough, alpha) = SURFACES[i % SURFACES.len()];
            let mut material = json!({"name":kind,"doubleSided":true,"pbrMetallicRoughness":{"metallicFactor":metal,"roughnessFactor":rough,"baseColorFactor":[1,1,1,alpha]}});
            if alpha < 1. {
                material["alphaMode"] = json!("BLEND")
            }
            if kind == "light" {
                material["emissiveFactor"] = json!([1., 0.72, 0.38])
            }
            let idx = mats.len();
            mats.push(material);
            // Cut on whole triangles before indexing. Keep positions in the same frame.
            for start in (0..m.p.len()).step_by(180_000) {
                let end = (start + 180_000).min(m.p.len());
                let m = Mesh {
                    p: m.p[start..end].to_vec(),
                    normal: m.normal[start..end].to_vec(),
                    color: m.color[start..end].to_vec(),
                };
                let num = (end - start) / 9;
                if group + num > 20000 {
                    owners.push(owner);
                    meshes.push(json!({"primitives":std::mem::take(&mut primitives)}));
                    group = 0;
                }
                group += num;
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                let mut uv = Vec::new();
                for (p, n) in m.p.chunks_exact(3).zip(m.normal.chunks_exact(3)) {
                    for k in 0..3 {
                        lo[k] = lo[k].min(p[k]);
                        hi[k] = hi[k].max(p[k]);
                    }
                    let (u, v) = if (name == "terrain" && kind=="stone") || n[1].abs() > 0.65 {
                        (p[0], p[2])
                    } else if n[0].abs() > n[2].abs() {
                        (p[2], -p[1])
                    } else {
                        (p[0], -p[1])
                    };
                    uv.extend([u / 3., v / 3.]);
                }
                // Preserve hard edges, UV seams and colour boundaries. A vertex may
                // be reused only when every attribute has the same float bits.
                let mut ids = std::collections::HashMap::<[u32; 9], u32>::new();
                let vertices = m.p.len() / 3;
                let mut unique = Vec::new();
                let mut indices = Vec::with_capacity(vertices);
                for j in 0..vertices {
                    let key = std::array::from_fn(|k| {
                        [&m.p, &m.normal, &m.color][k / 3][j * 3 + k % 3].to_bits()
                    });
                    let index = ids.entry(key).or_insert_with(|| {
                        let id = unique.len() as u32;
                        unique.push(j);
                        id
                    });
                    indices.push(*index);
                }
                // Avoid the reserved primitive-restart index. Keep a plain stream
                // when indices and the two extra JSON entries would cost more.
                let short = unique.len() <= 65535;
                let indexed =
                    (vertices - unique.len()) * 44 > vertices * (if short { 2 } else { 4 }) + 256;
                let base = access.len();
                let count = if indexed { unique.len() } else { vertices };
                triangles += vertices / 3;
                for (k, values) in [&m.p, &m.normal, &m.color, &uv].iter().enumerate() {
                    let offset = buffers.len();
                    let stride = if k == 3 { 2 } else { 3 };
                    for j in 0..count {
                        let start = if indexed { unique[j] } else { j } * stride;
                        for x in &values[start..start + stride] {
                            buffers.extend(x.to_le_bytes());
                        }
                    }
                    let mut acc = json!({"bufferView":views.len(),"componentType":5126,"count":count,"type":if k==3{"VEC2"}else{"VEC3"}});
                    if k == 0 {
                        acc["min"] = json!(lo);
                        acc["max"] = json!(hi)
                    }
                    views.push(json!({"buffer":0,"target":34962,"byteOffset":offset,"byteLength":buffers.len()-offset}));
                    access.push(acc)
                }
                let mut primitive = json!({"attributes":{"POSITION":base,"NORMAL":base+1,"COLOR_0":base+2,"TEXCOORD_0":base+3},"material":idx});
                if indexed {
                    let offset = buffers.len();
                    for id in indices {
                        if short {
                            buffers.extend((id as u16).to_le_bytes())
                        } else {
                            buffers.extend(id.to_le_bytes())
                        }
                    }
                    primitive["indices"] = json!(access.len());
                    access.push(json!({"bufferView":views.len(),"componentType":if short{5123}else{5125},"count":vertices,"type":"SCALAR"}));
                    views.push(json!({"buffer":0,"target":34963,"byteOffset":offset,"byteLength":buffers.len()-offset}));
                    while buffers.len() % 4 != 0 {
                        buffers.push(0)
                    }
                }
                primitives.push(primitive);
            }
        }
        if triangles == 0 || triangles > 60000 {
            return Err("Budget de géométrie hors limites".into());
        }
        owners.push(owner);
        meshes.push(json!({"primitives":primitives}));
        let nodes: Vec<_> = (0..meshes.len())
            .map(|i| json!({"name":format!("{name}_{}",i+1),"mesh":i}))
            .collect();
        let mut doc = json!({"asset":{"version":"2.0","generator":"VibeForge"},"scene":0,"scenes":[{"nodes":(0..nodes.len()).collect::<Vec<_>>()}],"nodes":nodes,"meshes":meshes,"materials":mats,"buffers":[{"byteLength":buffers.len()}],"bufferViews":views,"accessors":access});
        surfaces::animate(&mut doc, &mut buffers, &owners, hinges)?;
        let textures = if opts["textured"] != false {
            surfaces::embed(&mut doc, &mut buffers)?
        } else {
            0
        };
        doc["buffers"][0]["byteLength"] = json!(buffers.len());
        Ok((
            encode_glb(doc, buffers)?,
            json!({"textures":textures,"hinges":hinges.len(),"meshes":meshes.len(),"triangles":triangles,"materials":mats.len(),"format":"GLB 2.0","preset":name}),
        ))
    }
}
fn turn(mut v: V, rotation: V) -> V {
    for (i, a) in rotation.iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let y = (i + 1) % 3;
        let z = (i + 2) % 3;
        (v[y], v[z]) = (v[y] * c - v[z] * s, v[y] * s + v[z] * c);
    }
    v
}
// Project a subdivided box onto a smaller box plus a sphere. Adjacent faces
// share identical boundary coordinates, even on non-uniformly sized objects.
fn rounded(m: &mut Mesh, size: V, radius: f32, color: V) {
    let half = size.map(|s| s * 0.5);
    let extent = half.map(|v| v - radius);
    let coord = |i: usize, j: usize| {
        [
            -half[i],
            -half[i] + radius * 0.5,
            -extent[i],
            extent[i],
            half[i] - radius * 0.5,
            half[i],
        ][j]
    };
    for axis in 0..3 {
        for sign in [-1., 1.] {
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            let point = |x: usize, y: usize| {
                let mut p = [0.; 3];
                p[axis] = sign * half[axis];
                p[u] = coord(u, x);
                p[v] = coord(v, y);
                let center: V = std::array::from_fn(|i| p[i].clamp(-extent[i], extent[i]));
                let d = sub(p, center);
                let len = d.iter().map(|x| x * x).sum::<f32>().sqrt();
                std::array::from_fn(|i| center[i] + radius * d[i] / len)
            };
            for x in 0..5 {
                for y in 0..5 {
                    let (a, b, c, d) = (
                        point(x, y),
                        point(x + 1, y),
                        point(x + 1, y + 1),
                        point(x, y + 1),
                    );
                    if sign > 0. {
                        m.quad(a, b, c, d, color)
                    } else {
                        m.quad(a, d, c, b, color)
                    }
                }
            }
        }
    }
}

pub(super) fn compose(a: &Value) -> Result<(Vec<u8>, Value)> {
    // A module is one local assembly, reused at any heading. Borrow its
    // geometry descriptions so even a complex mesh isn't cloned per placement.
    let mut parts = Vec::new();
    if a.get("parts").is_some() {
        for p in list(a, "parts", 256)? {
            parts.push((p, [0.;3], 0., 1.));
        }
    }
    if a.get("modules").is_some() {
        for group in list(a, "modules", 32)? {
            let local = list(group,"parts",64)?;
            for at in list(group,"placements",64)? {
                if !at.is_object() { return Err("Placement 3D invalide".into()); }
                let origin = vector(at,"position",[0.;3],-5000.,5000.)?;
                let yaw = n(at,"yaw",0.,-360.,360.)?;
                let scale = n(at,"scale",1.,0.05,20.)?;
                if parts.len()+local.len()>512 {
                    return Err("512 pièces après placement des modules".into());
                }
                for p in local {
                    parts.push((p, origin, yaw, scale));
                }
            }
        }
    }
    let mut scene = Scene::new();
    let hinges = if a.get("hinges").is_some() {
        list(a, "hinges", 16)?.as_slice()
    } else {
        &[]
    };
    for _ in hinges {
        scene.0.extend(Scene::new().0);
    }
    let mut budget = 0;
    let mut bounds = vec![];
    for (p, origin, yaw, scale) in parts {
        if !p.is_object() { return Err("Pièce 3D invalide".into()); }
        let (sin, cos) = yaw.to_radians().sin_cos();
        let transform = |[x,y,z]: V| [scale*(x*cos+z*sin),scale*y,scale*(z*cos-x*sin)];
        let owner = whole(p, "hinge", 0, 0, hinges.len())?;
        let pivot = if owner == 0 {
            [0.; 3]
        } else {
            vector(&hinges[owner - 1], "pivot", [0.; 3], -5000., 5000.)?
        };
        let mat = SURFACES
            .iter()
            .position(|m| m.0 == s(p, "material", "paint"))
            .ok_or("Matériau inconnu")?;
        let c = rgb(p, "color", [0.5, 0.55, 0.57])?;
        let pos = vector(p, "position", [0.; 3], -5000., 5000.)?;
        let rot = vector(p, "rotation", [0.; 3], -360., 360.)?;
        let size = vector(p, "size", [1.; 3], 0.005, 1000.)?;
        let step = transform(vector(p, "step", [0.; 3], -500., 500.)?);
        let count = whole(p, "count", 1, 1, 64)?;
        let mut m = Mesh::default();
        let shape = s(p, "shape", "box");
        if p.get("boolean").is_some() && (shape!="box" || n(p,"bevel",0.,0.,500.)?>0.) {
            return Err("boolean requiert une boîte sans biseau".into());
        }
        match shape {
            "box" if p.get("boolean").is_some() => procedural::boolean_box(&mut m,p,size,c)?,
            "box" => {
                let bevel = n(
                    p,
                    "bevel",
                    0.,
                    0.,
                    size.into_iter().fold(f32::INFINITY, f32::min) * 0.49,
                )?;
                if bevel > 0. {
                    rounded(&mut m, size, bevel, c)
                } else {
                    m.cube([0.; 3], size, c)
                }
            }
            "cylinder" | "sphere" | "cone" | "lathe" => {
                let seg = whole(p, "segments", 24, 6, 64)?;
                let rings = match shape {
                    "cylinder" => vec![(-0.5, 0.), (-0.5, 0.5), (0.5, 0.5), (0.5, 0.)],
                    "cone" => vec![(-0.5, 0.), (-0.5, 0.5), (0.5, 0.)],
                    "sphere" => (0..=16)
                        .map(|k| {
                            let a = k as f32 * std::f32::consts::PI / 16.;
                            (-a.cos() * 0.5, if k == 16 { 0. } else { a.sin() * 0.5 })
                        })
                        .collect(),
                    _ => {
                        let mut r = vec![];
                        for ring in list(p, "profile", 32)? {
                            let y = n(ring, "y", 0., -0.5, 0.5)?;
                            let radius = n(ring, "radius", 0., 0., 0.5)?;
                            if r.last()
                                .is_some_and(|&(prev, rr)| y < prev || (prev == y && radius == rr))
                            {
                                return Err("Profil de révolution non ordonné".into());
                            }
                            r.push((y, radius))
                        }
                        if r.len() < 2 {
                            return Err("Profil trop court".into());
                        }
                        r
                    }
                };
                m.lathe(&rings, seg, c);
                for pt in m.p.chunks_exact_mut(3) {
                    for j in 0..3 {
                        pt[j] *= size[j]
                    }
                }
            }
            "tube" => {
                // Transport an orthonormal frame along the polyline (no twist at vertical turns).
                let pts = list(p, "path", 80)?
                    .iter()
                    .map(|pt| triple(pt, -500., 500.))
                    .collect::<Result<Vec<_>>>()?;
                let pts = procedural::smooth(pts,whole(p,"curveSteps",1,1,16)?)?;
                if pts.len() < 2 {
                    return Err("Deux points minimum".into());
                }
                let radius = n(p, "radius", 0.08, 0.002, 25.)?;
                let seg = whole(p, "segments", 16, 6, 64)?;
                let cross = |a: V, b: V| {
                    [
                        a[1] * b[2] - a[2] * b[1],
                        a[2] * b[0] - a[0] * b[2],
                        a[0] * b[1] - a[1] * b[0],
                    ]
                };
                let unit = |v: V| -> Result<V> {
                    let l = v.iter().map(|x| x * x).sum::<f32>().sqrt();
                    if l < 1e-5 {
                        return Err("Trajet du tube dégénéré".into());
                    }
                    Ok(v.map(|x| x / l))
                };
                let mut axis = [0., 1., 0.];
                let mut prev = Vec::<V>::new();
                for (j, &pt) in pts.iter().enumerate() {
                    if j > 0 {
                        unit(sub(pt, pts[j - 1]))?;
                    }
                    let dir = unit(sub(
                        pts[(j + 1).min(pts.len() - 1)],
                        pts[j.saturating_sub(1)],
                    ))?;
                    let b = unit(cross(dir, axis))
                        .or_else(|_| unit(cross(dir, [1., 0., 0.])))
                        .or_else(|_| unit(cross(dir, [0., 0., 1.])))?;
                    axis = cross(b, dir);
                    let ring: Vec<V> = (0..seg)
                        .map(|k| {
                            let (sn, cs) =
                                (std::f32::consts::TAU * k as f32 / seg as f32).sin_cos();
                            std::array::from_fn(|l| pt[l] + radius * (cs * axis[l] + sn * b[l]))
                        })
                        .collect();
                    for k in 0..seg {
                        let l = (k + 1) % seg;
                        if j == 0 {
                            m.tri(pt, ring[l], ring[k], c)
                        } else {
                            m.quad(prev[k], prev[l], ring[l], ring[k], c)
                        }
                        if j + 1 == pts.len() {
                            m.tri(pt, ring[k], ring[l], c)
                        }
                    }
                    prev = ring;
                }
            }
            "loft" | "extrude" => {
                let seg = whole(p, "segments", 24, 6, 64)?;
                let contours: Vec<Vec<V>> = if shape == "loft" {
                    let mut previous = -2.;
                    let mut out = vec![];
                    for section in list(p, "sections", 32)? {
                        let y = n(section, "y", 0., -1., 1.)?;
                        if y <= previous {
                            return Err("Sections non ordonnées".into());
                        }
                        previous = y;
                        let rx = n(section, "rx", 0.5, 0.001, 1.)?;
                        let rz = n(section, "rz", 0.5, 0.001, 1.)?;
                        let x = n(section, "x", 0., -1., 1.)?;
                        let z = n(section, "z", 0., -1., 1.)?;
                        out.push(
                            (0..seg)
                                .map(|k| {
                                    let (sin, cos) =
                                        (std::f32::consts::TAU * k as f32 / seg as f32).sin_cos();
                                    [
                                        (x + rx * cos) * size[0],
                                        y * size[1],
                                        (z + rz * sin) * size[2],
                                    ]
                                })
                                .collect(),
                        );
                    }
                    out
                } else {
                    let mut poly = vec![];
                    for v in list(p, "polygon", 48)? {
                        let [x, _, z] = triple(v, -1., 1.)?;
                        poly.push([x * size[0], 0., z * size[2]]);
                    }
                    if poly.len() < 3 {
                        return Err("Contour incomplet".into());
                    }
                    let side = |a: V, b: V, c: V| {
                        (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])
                    };
                    if side(poly[0], poly[1], poly[2]) < 0. {
                        poly.reverse()
                    }
                    for i in 0..poly.len() {
                        let j = (i + 1) % poly.len();
                        if poly
                            .iter()
                            .enumerate()
                            .any(|(k, &c)| k != i && k != j && side(poly[i], poly[j], c) <= 1e-8)
                        {
                            return Err("Polygone convexe et sans doublons requis".into());
                        }
                    }
                    [-0.5, 0.5]
                        .into_iter()
                        .map(|y| poly.iter().map(|v| [v[0], size[1] * y, v[2]]).collect())
                        .collect()
                };
                if contours.len() < 2 {
                    return Err("Deux sections requises".into());
                }
                for pair in contours.windows(2) {
                    let (u, v) = (&pair[0], &pair[1]);
                    for i in 0..u.len() {
                        let j = (i + 1) % u.len();
                        m.quad(u[i], v[i], v[j], u[j], c)
                    }
                }
                let bottom = &contours[0];
                let top = contours.last().unwrap();
                for i in 1..bottom.len() - 1 {
                    m.tri(bottom[0], bottom[i], bottom[i + 1], c);
                    m.tri(top[0], top[i + 1], top[i], c);
                }
            }
            "opening" => {
                // Box minus a rectangular through-cut. Four strips per face, no internal walls.
                let [w, h, d] = size.map(|x| x * 0.5);
                let x = n(p, "openingWidth", 0.65, 0.01, 0.99)? * w;
                let y = n(p, "openingHeight", 0.65, 0.01, 0.99)? * h;
                let corners = |a: f32, b: f32, z| [[-a, -b, z], [a, -b, z], [a, b, z], [-a, b, z]];
                let [a, b, u, v] = [
                    corners(w, h, -d),
                    corners(w, h, d),
                    corners(x, y, -d),
                    corners(x, y, d),
                ];
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    m.quad(a[i], a[j], b[j], b[i], c);
                    m.quad(u[i], v[i], v[j], u[j], c);
                    m.quad(a[j], a[i], u[i], u[j], c);
                    m.quad(b[i], b[j], v[j], v[i], c);
                }
            }
            "mesh" => {
                for tri in list(p, "triangles", 512)? {
                    let Some(t) = tri.as_array().filter(|t| t.len() == 3) else {
                        return Err("Triangle invalide".into());
                    };
                    let mut xyz = [[0.; 3]; 3];
                    for j in 0..3 {
                        xyz[j] = triple(&t[j], -1., 1.)?;
                        for k in 0..3 {
                            xyz[j][k] *= size[k]
                        }
                    }
                    m.tri(xyz[0], xyz[1], xyz[2], c);
                }
            }
            _ => return Err("Forme inconnue".into()),
        }
        if m.p.is_empty() {
            return Err("Pièce dégénérée".into());
        }
        for _ in 0..whole(p, "subdivide", 0, 0, 2)? {
            if budget + count * m.p.len() / 9 * 4 > 60000 {
                return Err("Subdivision trop dense".into());
            }
            let mut finer = Mesh::default();
            let mid = |a: V, b: V| std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
            for t in m.p.chunks_exact(9) {
                let a = [t[0], t[1], t[2]];
                let b = [t[3], t[4], t[5]];
                let z = [t[6], t[7], t[8]];
                let (ab, az, bz) = (mid(a, b), mid(a, z), mid(b, z));
                for [i, j, k] in [[a, ab, az], [ab, b, bz], [az, bz, z], [ab, bz, az]] {
                    finer.tri(i, j, k, c)
                }
            }
            m = finer;
        }
        budget += count * m.p.len() / 9;
        if budget > 60000 {
            return Err("Plus de 60 000 triangles, réduire les répétitions ou segments".into());
        }
        let angle=n(p,"smoothAngle",if matches!(shape,"sphere"|"cylinder"|"lathe"|"tube"|"loft"){52.}else{0.},0.,89.)?;
        if angle>0. { smooth_faces(&mut m,angle); }
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for i in 0..count {
            for (tri,t) in m.p.chunks_exact(9).enumerate() {
                let v = |k: usize| {
                    let mut v = turn([t[k], t[k + 1], t[k + 2]], rot);
                    v = transform(std::array::from_fn(|j| v[j] + pos[j]));
                    for j in 0..3 {
                        v[j] += origin[j] - pivot[j] + step[j] * i as f32
                    }
                    v
                };
                let [a, b, z] = [v(0), v(3), v(6)];
                if i == 0 {
                    for q in [a, b, z] {
                        for k in 0..3 {
                            lo[k] = lo[k].min(q[k] + pivot[k]);
                            hi[k] = hi[k].max(q[k] + pivot[k]);
                        }
                    }
                }
                let dst=&mut scene.0[owner * SURFACES.len() + mat];
                let begin=dst.normal.len();
                dst.tri(a,b,z,c);
                if angle>0. && dst.normal.len()==begin+9 {
                    for (dst,src) in dst.normal[begin..].chunks_exact_mut(3).zip(m.normal[tri*9..].chunks_exact(3)){
                        let [x,y,z]=turn([src[0],src[1],src[2]],rot);
                        dst.copy_from_slice(&[x*cos+z*sin,y,z*cos-x*sin]);
                    }
                }
            }
        }
        bounds.push(json!({"name":clean_name(p,shape),"min":lo,"max":hi,"repeat":count,"step":step,"pivot":pivot,"hinge":owner,"collision":p["collision"]!=false&&shape!="opening"&&mat!=2&&mat!=4}));
    }
    let (bytes, mut meta) = scene.finish("assembly", a, hinges)?;
    meta["bounds"] = json!(bounds);
    Ok((bytes, meta))
}
pub(super) fn building(a: &Value) -> Result<(Vec<u8>, Value)> {
    let w = n(a, "width", 24., 4., 100.)?;
    let d = n(a, "depth", 16., 3., 100.)?;
    let floors = whole(a, "floors", 3, 1, 12)?;
    let h = n(a, "height", 4. * floors as f32, 2., 100.)?;
    let fh = h / floors as f32;
    if fh < 1.6 {
        return Err("Augmenter la hauteur du bâtiment".into());
    }
    let mut scene = Scene::new();
    let wall = rgb(a, "color", [0.76, 0.73, 0.65])?;
    let frame = [0.075, 0.10, 0.125];
    let stone = [0.285, 0.31, 0.32];
    let wood = [0.41, 0.18, 0.07];
    let light = [1., 0.76, 0.40];
    let z = -d * 0.5;
    let half = w * 0.5;
    let mut b = |mat, p, sz, c| scene.block(mat, p, sz, c);
    b(5, [0., -0.16, -1.], [w + 3., 0.3, d + 5.], stone);
    b(0, [0., h * 0.5, -z - 0.12], [w, h, 0.24], wall);
    let bays = ((w / 3.6).round() as i32).clamp(1, 9) * 2 + 1;
    let bay = w / bays as f32;
    for floor in 0..floors {
        let y = floor as f32 * fh;
        b(0, [0., y + 0.07, 0.], [w, 0.14, d], wall);
        b(1, [0., y + fh - 0.36, z], [w + 0.24, 0.12, 0.55], frame);
        b(0, [0., y + fh - 0.13, 0.], [w + 0.36, 0.26, d + 0.55], wall);
        b(3, [0., y + fh - 0.46, z + 1.4], [w - 0.32, 0.06, 2.4], wood);
        for side in [-1., 1.] {
            let x = side * (half - 0.13);
            b(0, [x, y + fh * 0.5, 0.1], [0.26, fh, d - 0.2], wall);
            let n = ((d / 2.5).floor() as i32).min(18);
            for j in 0..n {
                let zz = z + (j as f32 + 0.5) * d / n as f32;
                b(
                    1,
                    [side * (half + 0.01), y + fh * 0.47, zz],
                    [0.08, fh * 0.62, d / n as f32 * 0.78],
                    frame,
                );
                b(
                    7,
                    [side * (half + 0.06), y + fh * 0.47, zz],
                    [0.022, fh * 0.56, d / n as f32 * 0.70],
                    [0.11, 0.22, 0.28],
                );
                b(
                    1,
                    [side * (half + 0.09), y + fh * 0.47, zz],
                    [0.09, fh * 0.56, 0.045],
                    frame,
                );
                b(
                    0,
                    [side * (half + 0.11), y + fh * 0.15, zz],
                    [0.26, 0.08, d / n as f32 * 0.82],
                    wall,
                );
            }
        }
        for i in 0..=bays {
            let x = -half + bay * i as f32;
            b(1, [x, y + fh * 0.5, z], [0.09, fh, 0.19], frame);
            if i == bays {
                continue;
            }
            let x = x + bay * 0.5;
            if i % 2 == 0 {
                b(
                    1,
                    [x, y + fh * 0.52, -z + 0.03],
                    [bay * 0.82, fh * 0.55, 0.12],
                    frame,
                );
                b(
                    7,
                    [x, y + fh * 0.52, -z + 0.10],
                    [bay * 0.74, fh * 0.49, 0.03],
                    [0.12, 0.205, 0.26],
                );
                b(
                    0,
                    [x, y + fh * 0.235, -z + 0.13],
                    [bay * 0.87, 0.09, 0.31],
                    wall,
                );
            } else if floor == 0 && i == 1 {
                b(
                    1,
                    [x, fh * 0.41, -z + 0.07],
                    [bay * 0.74, fh * 0.75, 0.15],
                    frame,
                );
                b(
                    1,
                    [x + bay * 0.24, fh * 0.42, -z + 0.18],
                    [0.035, 0.32, 0.09],
                    stone,
                );
            }
            if floor == 0 && i == bays / 2 {
                for dir in [-1., 1.] {
                    b(
                        3,
                        [x + dir * bay * 0.47, y + fh * 0.45, z + 0.55],
                        [0.10, fh * 0.9, 1.3],
                        wood,
                    );
                    b(
                        1,
                        [x + dir * bay * 0.4, y + fh * 0.42, z + 0.66],
                        [0.06, fh * 0.81, 0.08],
                        frame,
                    );
                    b(
                        1,
                        [x + dir * bay * 0.37, y + fh * 0.4, z + 0.53],
                        [0.035, fh * 0.26, 0.045],
                        [0.55, 0.59, 0.63],
                    );
                }
                b(
                    4,
                    [x, y + fh * 0.82, z + 0.4],
                    [bay * 0.8, 0.045, 0.055],
                    light,
                );
                continue;
            }
            let span = fh - 0.53;
            b(
                2,
                [x, y + 0.14 + span * 0.5, z + 0.085],
                [bay - 0.09, span, 0.052],
                [0.25, 0.51, 0.63],
            );
            b(1, [x, y + fh * 0.72, z - 0.03], [bay, 0.055, 0.18], frame);
            b(0, [x, y + 0.24, z], [bay - 0.10, 0.2, 0.3], wall);
            b(
                4,
                [x, y + fh - 0.51, z + 1.4],
                [bay * 0.65, 0.05, 0.16],
                light,
            );
            if (i + floor as i32) % 3 == 0 {
                for j in 0..5 {
                    b(
                        3,
                        [x, y + fh * 0.67 - j as f32 * 0.105, z + 0.34],
                        [bay - 0.15, 0.035, 0.16],
                        wood,
                    )
                }
            }
            if floor > 0 && (i == 0 || i == bays - 1) {
                for j in 0..5 {
                    b(
                        3,
                        [x + bay * (j as f32 - 2.) * 0.18, y + fh * 0.49, z - 0.21],
                        [0.07, fh * 0.94, 0.34],
                        wood,
                    )
                }
            }
        }
    }
    b(1, [0., h + 0.075, 0.], [w + 0.6, 0.15, d + 0.7], frame);
    for side in [-1., 1.] {
        b(0, [0., h + 0.28, side * d * 0.5], [w, 0.35, 0.17], wall);
        b(0, [side * half, h + 0.28, 0.], [0.17, 0.35, d], wall);
        let x = side * w * 0.26;
        let y = fh * 0.8;
        b(1, [x, y * 0.5, z - 1.6], [0.14, y, 0.14], frame);
        b(5, [x, 0.17, z - 1.6], [0.32, 0.34, 0.32], stone);
        for i in 0..6 {
            b(
                1,
                [x, h + 0.35 + i as f32 * 0.085, d * 0.18],
                [w * 0.16, 0.04, d * 0.19],
                frame,
            );
        }
    }
    b(1, [0., fh * 0.81, z - 1.05], [w * 0.6, 0.2, 2.5], frame);
    for k in 0..14 {
        b(
            3,
            [0., fh * 0.81 - 0.12, z - 0.17 - k as f32 * 0.15],
            [w * 0.585, 0.04, 0.12],
            wood,
        )
    }
    b(
        4,
        [0., fh * 0.81 - 0.16, z - 2.16],
        [w * 0.55, 0.034, 0.05],
        light,
    );
    if a["lobby"] == true {
        if w < 9. || d < 8. || fh < 3. {
            return Err("Hall aménagé · minimum 9 × 8 m et 3 m par niveau".into());
        }
        // Reception counter, reveal, guest seating and illuminated rear feature wall.
        let desk = 0.36 * w.min(16.);
        b(3, [0., 0.64, 0.42], [desk, 1., 0.76], wood);
        b(5, [0., 1.18, 0.42], [desk + 0.14, 0.08, 0.88], stone);
        b(4, [0., 1.07, 0.027], [desk - 0.1, 0.027, 0.018], light);
        for i in 0..(desk * 8.) as usize {
            b(
                1,
                [-desk * 0.5 + 0.08 + i as f32 * 0.125, 0.59, 0.03],
                [0.021, 0.89, 0.04],
                frame,
            )
        }
        for side in [-1., 1.] {
            let x = desk * 0.28 * side;
            b(1, [x, 1.36, 0.58], [0.05, 0.28, 0.08], frame);
            b(1, [x, 1.57, 0.58], [0.61, 0.37, 0.05], frame);
            let sx = side * (half - 0.97);
            for j in 0..3 {
                let sz = -1.85 + 0.78 * j as f32;
                b(1, [sx, 0.32, sz], [0.64, 0.36, 0.70], frame);
                b(7, [sx, 0.57, sz], [0.8, 0.15, 0.74], [0.13, 0.27, 0.24]);
                b(
                    7,
                    [sx + side * 0.36, 0.88, sz],
                    [0.12, 0.57, 0.74],
                    [0.13, 0.27, 0.24],
                );
            }
            b(
                4,
                [side * w * 0.23, fh - 0.34, d * 0.09],
                [0.09, 0.1, d * 0.54],
                light,
            );
        }
        for i in -12..=12 {
            b(
                3,
                [i as f32 * 0.19, (fh - 0.2) * 0.5, d * 0.5 - 0.32],
                [0.11, fh - 0.6, 0.14],
                wood,
            )
        }
    }
    let (bytes, mut meta) = scene.finish("building", a, &[])?;
    meta["floors"] = json!(floors);
    Ok((bytes, meta))
}
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let hash = |x: u32, y: u32| {
        let v = seed ^ x.wrapping_mul(0x9E3779B1) ^ y.wrapping_mul(0x85EBCA77);
        let v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
        let v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
        (v ^ (v >> 16)) as f32 / u32::MAX as f32
    };
    let smooth = |v: f32| v * v * (3. - 2. * v);
    let (u, v) = (smooth(x.fract()), smooth(y.fract()));
    let (i, j) = (x as u32, y as u32);
    let row = |k| (1. - u) * hash(i, k) + u * hash(i + 1, k);
    (1. - v) * row(j) + v * row(j + 1)
}
pub(super) fn terrain(a: &Value) -> Result<(Vec<u8>, Value)> {
    let (w, h, d) = (
        n(a, "width", 90., 1., 2000.)?,
        n(a, "height", 24., 1., 500.)?,
        n(a, "depth", 90., 1., 2000.)?,
    );
    let r = whole(a, "resolution", 80, 8, 144)?;
    let seed = whole(a, "seed", 7, 0, 100000)? as u32;
    let freq = n(a, "frequency", 3., 0.5, 20.)?;
    let rough = n(a, "roughness", 0.52, 0.1, 0.9)?;
    let water = n(a, "water", 0.23, 0., 0.9)?;
    let erosion = whole(a, "erosion", 4, 0, 32)?;
    let a_smooth = a["smoothNormals"].as_bool().unwrap_or(true);
    let island = a["island"].as_bool().unwrap_or(true);
    let warp = n(a, "warp", 0., 0., 0.4)?;
    let terraces = whole(a, "terraces", 0, 0, 32)?;
    let stride = r + 1;
    let mut heights = vec![0.; stride * stride];
    for (i, y) in heights.iter_mut().enumerate() {
        let x = (i % stride) as f32 / r as f32;
        let z = (i / stride) as f32 / r as f32;
        let u = if warp == 0. {
            x
        } else {
            1. + x + warp * (noise(4. * x, 4. * z, seed + 451) - 0.5)
        };
        let v = if warp == 0. {
            z
        } else {
            1. + z + warp * (noise(4. * x, 4. * z, seed + 671) - 0.5)
        };
        let (mut value, mut amplitude, mut total, mut scale) = (0., 1., 0., freq);
        for octave in 0..6 {
            let m = noise(u * scale, v * scale, seed + octave * 713);
            value += amplitude * (1. - (2. * m - 1.).abs());
            total += amplitude;
            amplitude *= rough;
            scale *= 2.07;
        }
        let dist = ((x - 0.5).powi(2) + (z - 0.5).powi(2)).sqrt();
        *y = (value / total * 1.14
            - if island {
                (dist * 1.94).powf(3.) * 0.86
            } else {
                0.
            })
        .clamp(0., 1.);
    }
    // Thermal erosion transfers material downhill without creating mass.
    for _ in 0..erosion {
        let mut delta = vec![0.; heights.len()];
        for z in 1..r {
            for x in 1..r {
                let k = z * stride + x;
                let mut low = k;
                for q in [k - 1, k + 1, k - stride, k + stride] {
                    if heights[q] < heights[low] {
                        low = q
                    }
                }
                let slide = ((heights[k] - heights[low]) - 0.95 / r as f32).max(0.) * 0.17;
                delta[k] -= slide;
                delta[low] += slide;
            }
        }
        for (v, d) in heights.iter_mut().zip(delta) {
            *v += d
        }
    }
    procedural::runoff(&mut heights,stride,whole(a,"rainSteps",0,0,64)?);
    let mut reserved=vec![false;heights.len()];
    if terraces > 0 {
        let layers = terraces as f32;
        for y in &mut heights {
            let level = *y * layers;
            let t = ((level.fract() - 0.7) / 0.3).clamp(0., 1.);
            *y = (level.floor() + t * t * (3. - 2. * t)) / layers;
        }
    }
    // Flatten buildable plots or carve a continuous river along a normalized path.
    if a.get("corridors").is_some() {
        for cut in list(a, "corridors", 12)? {
            let path = list(cut, "points", 32)?
                .iter()
                .map(|p| {
                    let pair = p
                        .as_array()
                        .filter(|v| v.len() == 2)
                        .ok_or("Point [x,z] attendu")?;
                    let coord = |i: usize| {
                        pair[i]
                            .as_f64()
                            .filter(|x| (0.0..=1.0).contains(x))
                            .map(|x| x as f32)
                            .ok_or("Coordonnée hors terrain")
                    };
                    Ok::<_, String>((coord(0)? * w, coord(1)? * d))
                })
                .collect::<Result<Vec<_>>>()?;
            if path.len() < 2 {
                return Err("Trajet trop court".into());
            }
            let profile = |key: &str, min: f32, max: f32| -> Result<Option<Vec<f32>>> {
                if cut.get(key).is_none() { return Ok(None); }
                let values = list(cut,key,32)?;
                if values.len()!=path.len() {return Err(format!("{key} : une valeur par point"));}
                let mut out = vec![];
                for value in values {
                    let v = value.as_f64().ok_or("Profil numérique attendu")? as f32;
                    if !(min..=max).contains(&v) {return Err(format!("{key} : valeurs de {min} à {max}"));}
                    out.push(v);
                }
                Ok(Some(out))
            };
            let levels = profile("levels",0.,1.)?;
            let widths = profile("widths",0.1,500.)?;
            if (levels.is_some() || widths.is_some()) && path.windows(2).any(|p|p[0]==p[1]) {
                return Err("Points successifs confondus sur le profil".into());
            }
            let width = n(cut, "width", 4., 0.1, 500.)? * 0.5;
            let edge = n(cut, "feather", 3., 0.01, 250.)?;
            let level = n(cut, "level", (water - 0.045).max(0.), 0., 1.)?;
            for (i, y) in heights.iter_mut().enumerate() {
                let x = (i % stride) as f32 * w / r as f32;
                let z = (i / stride) as f32 * d / r as f32;
                let (dist,j,t) = path.windows(2).enumerate()
                    .map(|(j,p)| {
                        let (a, b) = p[0];
                        let (dx, dz) = (p[1].0 - a, p[1].1 - b);
                        let u = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(1e-8))
                            .clamp(0., 1.);
                        ((x - a - u * dx).hypot(z - b - u * dz),j,u)
                    })
                    .min_by(|a,b|a.0.total_cmp(&b.0)).unwrap();
                let interpolate = |v:&Vec<f32>| v[j]+(v[j+1]-v[j])*t;
                let width = widths.as_ref().map_or(width, |v|interpolate(v)*0.5);
                let level = levels.as_ref().map_or(level,interpolate);
                reserved[i] |= dist <= width + edge;
                let u = ((dist - width) / edge).clamp(0., 1.);
                *y += (level - *y) * (1. - u * u * (3. - 2. * u));
            }
        }
    }
    let district = a["district"] == true;
    let plateau = (water + 0.12).min(1.);
    if district {
        if w < 100. || d < 100. || r < 40 || water < 0.08 || water > 0.6 {
            return Err(
                "Quartier côtier : largeur/profondeur ≥ 100, résolution ≥ 40, eau de 0.08 à 0.6"
                    .into(),
            );
        }
        for (i, y) in heights.iter_mut().enumerate() {
            let x = (i % stride) as f32 / r as f32 - 0.5;
            let z = (i / stride) as f32 / r as f32 - 0.5;
            let extent = x.abs().max(z.abs());
            let f = ((0.45 - extent) * 12.5).clamp(0., 1.);
            *y += f * (plateau - *y);
            let channel = (x + 0.008 * (z * 16.).sin()).abs();
            let cut = ((0.052 - channel) * 48.).clamp(0., 1.);
            *y += cut * ((water - 0.08) - *y);
        }
    }
    let pt = |i: usize| {
        [
            w * ((i % stride) as f32 / r as f32 - 0.5),
            h * heights[i],
            d * ((i / stride) as f32 / r as f32 - 0.5),
        ]
    };
    // Estimate a shared normal at each lattice point from the eroded heights.
    let normals: Vec<V> = (0..heights.len())
        .map(|i| {
            let x = i % stride;
            let z = i / stride;
            let dz = sub(
                pt(if z < r { i + stride } else { i }),
                pt(if z > 0 { i - stride } else { i }),
            );
            let dx = sub(
                pt(if x < r { i + 1 } else { i }),
                pt(if x > 0 { i - 1 } else { i }),
            );
            normal([0.; 3], dz, dx)
        })
        .collect();
    let biome = s(a, "biome", "temperate");
    let (sand, grass, rock, snow_line) = match biome {
        "temperate" => (
            [0.76, 0.63, 0.41],
            [0.14, 0.34, 0.085],
            [0.25, 0.23, 0.22],
            0.8,
        ),
        "tropical" => (
            [0.97, 0.83, 0.56],
            [0.048, 0.38, 0.115],
            [0.17, 0.15, 0.155],
            1.3,
        ),
        "alpine" => (
            [0.52, 0.48, 0.42],
            [0.16, 0.26, 0.15],
            [0.28, 0.31, 0.34],
            0.52,
        ),
        "arid" => (
            [0.95, 0.68, 0.32],
            [0.72, 0.39, 0.17],
            [0.44, 0.17, 0.068],
            1.3,
        ),
        _ => return Err("Biome inconnu".into()),
    };
    let blend = |a: V, b: V, t: f32| -> V {
        let f = t.clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f)
    };
    // Shared vertex colours avoid a visible grid at biome and shoreline transitions.
    let colors: Vec<V> = heights
        .iter()
        .enumerate()
        .map(|(i, &y)| {
            let u = (i % stride) as f32 / r as f32;
            let v = (i / stride) as f32 / r as f32;
            let moisture = noise(u * 8., v * 8., seed + 17);
            let grain = noise(u * 36., v * 36., seed + 41);
            let rise = y + 0.045 * (grain - 0.5);
            let low = blend(sand, grass, (rise - water - 0.012) / 0.07);
            let land = blend(
                low,
                [0.94, 0.96, 1.],
                (rise - snow_line + 0.065 * moisture) / 0.13,
            );
            let stone = blend(land, rock, (0.91 - normals[i][1]) / 0.25);
            let shade = (0.71 + 0.23 * moisture + 0.19 * grain).clamp(0.55, 1.);
            // Approximate sky visibility by the highest horizon in eight directions.
            let (x,z)=((i%stride) as i32,(i/stride) as i32);
            let mut shade=shade;
            if a["horizonShade"]!=false {
                let mut occlusion=0.;
                for (dx,dz) in [(-1,0),(1,0),(0,1),(0,-1),(-1,-1),(-1,1),(1,-1),(1,1)] {
                    let mut slope=0f32;
                    let step=(dx as f32*w).hypot(dz as f32*d)/r as f32;
                    for k in [1,2,4,8,16] {
                        let (u,v)=(x+k*dx,z+k*dz);
                        if u<0 || v<0 || u>r as i32 || v>r as i32 {break;}
                        slope=slope.max((heights[v as usize*stride+u as usize]-y)*h/(k as f32*step));
                    }
                    occlusion+=slope/slope.hypot(1.);
                }
                shade*=1.-0.45*occlusion/8.;
            }
            blend(stone, [0.028, 0.12, 0.14], (water - y) / 0.18).map(|c| c * shade)
        })
        .collect();
    let mut scene = Scene::new();
    for z in 0..r {
        for x in 0..r {
            let k = z * stride + x;
            let a = pt(k);
            let b = pt(k + stride);
            let c = pt(k + stride + 1);
            let end = pt(k + 1);
            let ground = &mut scene.0[5];
            let start = ground.normal.len();
            ground.quad(a, b, c, end, colors[k]);
            for (out, id) in ground.color[start..].chunks_exact_mut(3).zip([
                k,
                k + stride,
                k + stride + 1,
                k,
                k + stride + 1,
                k + 1,
            ]) {
                out.copy_from_slice(&colors[id]);
            }
            if a_smooth {
                for (out, id) in ground.normal[start..].chunks_exact_mut(3).zip([
                    k,
                    k + stride,
                    k + stride + 1,
                    k,
                    k + stride + 1,
                    k + 1,
                ]) {
                    out.copy_from_slice(&normals[id]);
                }
            }
        }
    }
    if water > 0. {
        let y = h * water;
        let x = w * 0.5;
        let z = d * 0.5;
        scene.0[6].quad(
            [-x, y, -z],
            [-x, y, z],
            [x, y, z],
            [x, y, -z],
            [0.022, 0.32, 0.39],
        )
    }
    let grove=procedural::scatter(a,seed,(0..heights.len()).filter(|&i|{
        !reserved[i] && heights[i]>water+0.035 && heights[i]<snow_line
            && normals[i][1]>0.85 && i%stride>0 && i%stride<r && i/stride>0 && i/stride<r
    }).map(pt),&mut scene)?;
    let mut zones = vec![];
    if district {
        let y = plateau * h;
        let asphalt = [0.085, 0.096, 0.125];
        let curb = [0.66, 0.63, 0.56];
        let mut block =
            |mat, x, dy, z, sx, sy, sz, col| scene.block(mat, [x, y + dy, z], [sx, sy, sz], col);
        for j in -1..=1 {
            let z = j as f32 * 0.29 * d;
            block(9, 0., 0.06, z, w * 0.7, 0.12, 6., asphalt);
            for k in -8..=8 {
                let x = k as f32 * w * 0.04;
                if (x.abs() - w * 0.21).abs() > 4. {
                    block(7, x, 0.132, z, 1.9, 0.024, 0.13, [1., 0.83, 0.4])
                }
            }
            for side in [-1., 1.] {
                block(8, 0., 0.51, z + side * 2.94, w * 0.155, 0.76, 0.12, curb);
                block(
                    0,
                    side * w * 0.027,
                    -(plateau * h - water * h) * 0.5,
                    z,
                    1.,
                    (plateau - water) * h,
                    5.6,
                    curb,
                );
            }
        }
        for side in [-1., 1.] {
            let lane = side * 0.21 * w;
            for j in [-1., 1.] {
                let z = j * 0.145 * d;
                block(9, lane, 0.06, z, 6., 0.12, 0.29 * d - 6., asphalt);
                for k in -2..=2 {
                    block(
                        7,
                        lane,
                        0.132,
                        z + k as f32 * 0.04 * d,
                        0.13,
                        0.024,
                        2.,
                        [1., 0.85, 0.5],
                    )
                }
                for sign in [-1., 1.] {
                    let x = lane + sign * 0.075 * w;
                    let width = 0.15 * w - 6.2;
                    let depth = 0.29 * d - 6.2;
                    let f = noise(x, z, seed + 7);
                    let park = side < 0. && sign > 0. && j < 0.;
                    let floors = 2 + (f * 6.) as usize;
                    zones.push(json!({"center":[x,y,z],"size":[width,depth],"type":if park{"park"}else if sign==side{"residential"}else{"commercial"},"floors":if park{0}else{floors}}));
                    block(0, x, 0.12, z, width, 0.24, depth, curb);
                    let bx = x + sign * 0.6;
                    let bw = width - 4.;
                    let bd = depth * 0.52;
                    if !park {
                        let facade = if sign == side {
                            [0.75, 0.54 + f * 0.3, 0.4]
                        } else {
                            [0.43, 0.55, 0.64]
                        };
                        for floor in 0..floors {
                            let base = 0.24 + floor as f32 * 3.2;
                            // Entry faces the lane. Ground level has a clear opening and a rear wall.
                            block(0, bx, base + 3.06, z, bw + 0.6, 0.28, bd + 0.5, facade);
                            block(
                                0,
                                bx + sign * (bw * 0.5 - 0.12),
                                base + 1.46,
                                z,
                                0.24,
                                2.92,
                                bd,
                                facade,
                            );
                            for t in [-1., 1.] {
                                block(
                                    7,
                                    bx,
                                    base + 1.46,
                                    z + t * (bd * 0.5 - 0.12),
                                    bw,
                                    2.92,
                                    0.24,
                                    [0.1, 0.19, 0.26],
                                );
                                block(
                                    2,
                                    bx - sign * bw * 0.5,
                                    base + 1.46,
                                    z + t * (bd * 0.25 + 0.6),
                                    0.17,
                                    2.92,
                                    bd * 0.5 - 1.2,
                                    [0.17, 0.49, 0.64],
                                );
                                block(
                                    1,
                                    bx - sign * bw * 0.5,
                                    base + 1.46,
                                    z + t * 1.25,
                                    0.37,
                                    2.92,
                                    0.19,
                                    facade,
                                );
                            }
                            if floor > 0 {
                                block(
                                    0,
                                    bx - sign * bw * 0.5,
                                    base + 1.46,
                                    z,
                                    0.2,
                                    2.92,
                                    2.4,
                                    facade,
                                )
                            }
                        }
                        if depth > 26. {
                            block(9, x, 0.26, z + depth * 0.38, bw, 0.04, 4.6, asphalt);
                            for n in 0..=(bw / 2.5) as i32 {
                                block(
                                    7,
                                    x - bw / 2. + n as f32 * 2.5,
                                    0.29,
                                    z + depth * 0.38,
                                    0.08,
                                    0.02,
                                    4.4,
                                    [0.95; 3],
                                )
                            }
                        }
                    } else {
                        block(
                            7,
                            x,
                            0.27,
                            z,
                            width - 2.,
                            0.06,
                            depth - 2.,
                            [0.15, 0.37, 0.12],
                        )
                    }
                    for n in 0..if park { 9 } else { 2 } {
                        let tx = x + (noise(x, n as f32, seed + 83) - 0.5) * (width - 3.);
                        let tz = z + if park {
                            (noise(z, n as f32, seed + 97) - 0.5) * (depth - 3.)
                        } else {
                            -depth * 0.38
                        };
                        let height = 3.1 + noise(tx, tz, seed) * 2.8;
                        block(
                            3,
                            tx,
                            height * 0.5,
                            tz,
                            0.28,
                            height,
                            0.28,
                            [0.31, 0.18, 0.075],
                        );
                        for k in 0..3 {
                            let size = 2.8 - k as f32 * 0.64;
                            block(
                                7,
                                tx,
                                height - 0.55 + k as f32 * 0.8,
                                tz,
                                size,
                                0.9,
                                size,
                                [0.065 + 0.03 * k as f32, 0.24 + 0.05 * k as f32, 0.115],
                            )
                        }
                    }
                }
            }
        }
    }
    let (b, mut meta) = scene.finish("terrain", a, &[])?;
    meta["seed"] = json!(seed);
    meta["resolution"] = json!(r);
    meta["biome"] = json!(biome);
    if a.get("grove").is_some() {meta["trees"]=json!(grove);}
    if district {
        meta["zones"] = json!(zones);
        meta["bridges"] = json!(3);
    }
    Ok((b, meta))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn district_includes_roads_and_bridges() {
        let a = json!({"width":160,"depth":155,"resolution":100,"district":true,"textured":false});
        let (bytes, meta) = terrain(&a).unwrap();
        assert_eq!(meta["zones"].as_array().unwrap().len(), 8);
        assert_eq!(meta["bridges"], 3);
        assert_eq!(bytes, terrain(&a).unwrap().0);
    }
    #[test]
    fn indexed_glb_preserves_triangle_count_and_alignment() {
        let (glb, meta) = terrain(&json!({"resolution":80})).unwrap();
        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let doc: Value = serde_json::from_slice(&glb[20..20 + json_len]).unwrap();
        let mut count = 0;
        for prim in doc["meshes"][0]["primitives"].as_array().unwrap() {
            let key = if prim["indices"].is_number() {
                &prim["indices"]
            } else {
                &prim["attributes"]["POSITION"]
            };
            count += doc["accessors"][key.as_u64().unwrap() as usize]["count"]
                .as_u64()
                .unwrap();
        }
        for view in doc["bufferViews"].as_array().unwrap() {
            assert_eq!(view["byteOffset"].as_u64().unwrap() % 4, 0)
        }
        assert_eq!(count, meta["triangles"].as_u64().unwrap() * 3);
        assert!(glb.len() < (count as usize) * 33);
    }
}

// Angle-weighted normals. Accumulate by position within one source part,
// never across separate objects. Cap the fan for pathological imported data.
fn smooth_faces(m:&mut Mesh,angle:f32) {
    let mut groups=std::collections::HashMap::<[i64;3],Vec<usize>>::new();
    let point=|i:usize|->[f32;3]{std::array::from_fn(|k|m.p[3*i+k])};
    let dot=|a:V,b:V|a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
    let mut weight=Vec::with_capacity(m.p.len()/3);
    for i in 0..m.p.len()/3 {
        let p=point(i);
        groups.entry(p.map(|v|(v*100000.).round() as i64)).or_default().push(i);
        let a=sub(point(i/3*3+(i+1)%3),p);
        let b=sub(point(i/3*3+(i+2)%3),p);
        weight.push((dot(a,b)/(dot(a,a)*dot(b,b)).sqrt().max(1e-14)).clamp(-1.,1.).acos());
    }
    let limit=angle.to_radians().cos();
    let normals=m.normal.clone();
    let face=|i:usize|->[f32;3]{std::array::from_fn(|k|normals[i*3+k])};
    for fan in groups.values().filter(|v|v.len()>1 && v.len()<=128) {
        for &i in fan {
            let mut v=[0.;3];
            for &j in fan {
                if dot(face(i),face(j))>=limit {
                    for k in 0..3 {v[k]+=weight[j]*normals[3*j+k];}
                }
            }
            let len=dot(v,v).sqrt();
            if len>1e-6 {m.normal[3*i..3*i+3].copy_from_slice(&v.map(|x|x/len));}
        }
    }
}

#[test]
fn smooth_preserves_caps_and_joins_curved_walls(){
    let mut m=Mesh::default();
    m.lathe(&[(-0.5,0.),(-0.5,0.5),(0.5,0.5),(0.5,0.)],16,[1.;3]);
    smooth_faces(&mut m,52.);
    for (p,n) in m.p.chunks_exact(3).zip(m.normal.chunks_exact(3)) {
        if n[1].abs()>0.5 {assert!((n[1].abs()-1.).abs()<0.0001);}
        else {assert!(p[0]*n[0]+p[2]*n[2]>0.4999);}
    }
}
