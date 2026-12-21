use super::*;
pub(super) fn layout(a: &Value, w: f32, h: f32) -> Result<Value> {
    let mut out = vec![];
    let mut adjustments = vec![];
    let auto = a["autoFit"] == true;
    for e in list(a, "elements", 64)? {
        let kind = s(e, "type", "");
        if !["frame", "label", "bar", "button"].contains(&kind) {
            return Err("Élément 2D inconnu".into());
        }
        let color = match s(e, "token", "") {
            "" => s(e, "color", "#FFFFFF"),
            role @ ("panel" | "accent" | "ink" | "muted" | "danger") => a["palette"][role]
                .as_str()
                .ok_or("Couleur absente de la palette")?,
            _ => return Err("Rôle graphique inconnu".into()),
        };
        let font_face = s(e, "font", "medium");
        if !matches!(font_face, "bold" | "medium" | "mono") {
            return Err("Police inconnue".into());
        }
        if color.len() != 7
            || !color.starts_with('#')
            || !color[1..].bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err("Couleur #RRGGBB requise".into());
        }
        let mut x = n(e, "x", 0., 0., 1.)?;
        let mut y = n(e, "y", 0., 0., 1.)?;
        let width = n(e, "w", 0.2, 0.001, 1.)?;
        let height = n(e, "h", 0.1, 0.001, 1.)?;
        let mut font = n(e, "fontSize", 18., 8., 90.)?;
        let name = clean_name(e, &format!("Item_{}", out.len() + 1));
        if auto {
            if x + width > 1. || y + height > 1. {
                x = x.min(1. - width);
                y = y.min(1. - height);
                adjustments.push(json!({"name":name,"position":[x,y]}));
            }
            if matches!(kind, "label" | "button") {
                let text = s(e, "text", "").chars().take(120).count().max(1) as f32;
                let original = font;
                let fits = |px: f32| {
                    let rows = (text / (w * width / (px * 0.59)).floor().max(1.)).ceil();
                    rows * px * 1.2 <= height * h
                };
                while font > 8. && !fits(font) {
                    font = (font - 1.).max(8.)
                }
                if font != original || !fits(font) {
                    adjustments
                        .push(json!({"name":name,"fontSize":font,"verifyWrapping":!fits(font)}))
                }
            }
        }
        if x + width > 1.00001 || y + height > 1.00001 {
            return Err("Un élément dépasse de l’écran".into());
        }
        let align = s(e, "align", "center");
        if !matches!(align, "left" | "center" | "right") {
            return Err("Alignement invalide".into());
        }
        if out.iter().any(|o: &Value| o["name"] == name) {
            return Err("Nom de calque en double".into());
        }
        let toggle = s(e, "toggle", "");
        if !toggle.is_empty() && (kind != "button" || toggle == name) {
            return Err("Seul un bouton peut cibler un autre calque".into());
        }
        let mut gradient = if e.get("gradient").is_some() {
            Some(rgb(e, "gradient", [1.; 3])?)
        } else {
            None
        };
        // Choose the foreground with the better worst-case contrast across the fill.
        let channels: V = std::array::from_fn(|i| {
            u8::from_str_radix(&color[1 + i * 2..3 + i * 2], 16).unwrap() as f32 / 255.
        });
        let luminance = |c: V| {
            let [r, g, b] = c.map(|x| {
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let end = gradient.unwrap_or([1.; 3]);
        let mut dark = (luminance(std::array::from_fn(|i| end[i] * channels[i])) + 0.05) / 0.05;
        let light = 1.05 / (luminance(channels) + 0.05);
        if kind == "button" && dark.max(light) < 4.5 {
            if a["autoContrast"]==true {
                // Raise the darker end just enough for black text to remain readable.
                let mut lo=0.;
                let mut hi=1.;
                let lighten=|t:f32| end.map(|x|x+(1.-x)*t);
                let ratio=|g:V| (luminance(std::array::from_fn(|i|g[i]*channels[i]))+0.05)/0.05;
                for _ in 0..14 {
                    let t=(lo+hi)*0.5;
                    if ratio(lighten(t))<4.55 {lo=t;} else {hi=t;}
                }
                let adjusted=lighten(hi);
                dark=ratio(adjusted);
                gradient=Some(adjusted);
                adjustments.push(json!({"name":name,"contrastCorrected":true,"minContrast":dark}));
            } else {
                adjustments.push(json!({"name":name,"verifyContrast":true}));
            }
        }
        out.push(json!({"font":font_face,"transition":n(e,"transition",0.,0.,1.)?,"toggle":toggle,"hidden":e["hidden"]==true,"name":name,"type":kind,"align":align,"rotation":n(e,"rotation",0.,-180.,180.)?,"color":color,"x":x,"y":y,"w":width,"h":height,"fontSize":font,"autoFit":auto,"outline":n(e,"outline",0.,0.,8.)?,"gradient":gradient,"gradientAngle":n(e,"gradientAngle",90.,-360.,360.)?,"textColor":if dark>light{"#000000"}else{"#FFFFFF"},"textStroke":n(e,"textStroke",0.,0.,1.)?,"radius":n(e,"radius",0.,0.,100.)?,"text":s(e,"text","").chars().take(120).collect::<String>(),"value":n(e,"value",1.,0.,1.)?}))
    }
    for el in &out {
        if el["toggle"] != "" && !out.iter().any(|x| x["name"] == el["toggle"]) {
            return Err("Calque cible introuvable".into());
        }
    }
    Ok(
        json!({"version":2,"adjustments":adjustments,"name":clean_name(a,"Interface"),"width":w,"height":h,"elements":out,"preset":"custom"}),
    )
}
type Key = (f32, V, V);
// Roblox CFrame.Angles uses XYZ order. Work in quaternion space between key poses.
fn quaternion(r: V) -> [f32; 4] {
    let [(x, a), (y, b), (z, c)] = r.map(|v| (v.to_radians() * 0.5).sin_cos());
    [
        x * b * c + a * y * z,
        a * y * c - x * b * z,
        a * b * z + x * y * c,
        a * b * c - x * y * z,
    ]
}
fn slerp(a: V, b: V, t: f32) -> V {
    if t <= 0. {
        return a;
    }
    if t >= 1. {
        return b;
    }
    let u = quaternion(a);
    let mut v = quaternion(b);
    let dot = |l: [f32; 4], r: [f32; 4]| l.into_iter().zip(r).map(|(x, y)| x * y).sum::<f32>();
    let mut cos = dot(u, v);
    if cos < 0. {
        v = v.map(|x| -x);
        cos = -cos;
    }
    let (left, right) = if cos > 0.9995 {
        (1. - t, t)
    } else {
        let angle = cos.acos();
        (
            ((1. - t) * angle).sin() / angle.sin(),
            (t * angle).sin() / angle.sin(),
        )
    };
    let q = std::array::from_fn(|i| left * u[i] + right * v[i]);
    let size = dot(q, q).sqrt();
    let [x, y, z, w] = q.map(|n| n / size);
    let sy = (2. * (x * z + w * y)).clamp(-1., 1.);
    let (rx, rz) = if sy.abs() > 0.999999 {
        ((2. * (w * x + y * z)).atan2(1. - 2. * (x * x + z * z)), 0.)
    } else {
        (
            (2. * (w * x - y * z)).atan2(1. - 2. * (x * x + y * y)),
            (2. * (w * z - x * y)).atan2(1. - 2. * (y * y + z * z)),
        )
    };
    [rx, sy.asin(), rz].map(f32::to_degrees)
}
fn sample(keys: &[Key], t: f32, easing: &str) -> (V, V) {
    let i = keys.partition_point(|k| k.0 < t);
    if i == 0 {
        return (keys[0].1, keys[0].2);
    }
    let a = keys[i - 1];
    if i == keys.len() {
        return (a.1, a.2);
    }
    let b = keys[i];
    let x = (t - a.0) / (b.0 - a.0);
    let k = if matches!(easing, "smooth" | "slerp") {
        x * x * (3. - 2. * x)
    } else {
        x
    };
    let mix = |get: fn(Key) -> V| {
        std::array::from_fn(|j| {
            let u = get(a)[j];
            let v = get(b)[j];
            if easing != "cubic" {
                return u + (v - u) * k;
            }
            // Monotone cubic Hermite. Limit tangents at direction changes.
            let tangent = |idx: usize| {
                if idx == 0 || idx + 1 == keys.len() {
                    return 0.;
                }
                let slope = |l: Key, r: Key| (get(r)[j] - get(l)[j]) / (r.0 - l.0).max(1e-6);
                let d0 = slope(keys[idx - 1], keys[idx]);
                let d1 = slope(keys[idx], keys[idx + 1]);
                if d0 * d1 <= 0. {
                    0.
                } else {
                    2. * d0 * d1 / (d0 + d1)
                }
            };
            let blend = x * x * (3. - 2. * x);
            (u + (v - u) * blend
                + (b.0 - a.0) * x * (1. - x) * ((1. - x) * tangent(i - 1) - x * tangent(i)))
            .clamp(u.min(v), u.max(v))
        })
    };
    (
        if easing == "slerp" {
            slerp(a.1, b.1, k)
        } else {
            mix(|k| k.1)
        },
        mix(|k| k.2),
    )
}
pub(super) fn animate(a: &Value, rig: &str, duration: f32) -> Result<Value> {
    let joints: &[(&str, &str)] = if rig == "R15" {
        &[
            ("LowerTorso", "HumanoidRootPart"),
            ("UpperTorso", "LowerTorso"),
            ("Head", "UpperTorso"),
            ("LeftUpperArm", "UpperTorso"),
            ("LeftLowerArm", "LeftUpperArm"),
            ("LeftHand", "LeftLowerArm"),
            ("RightUpperArm", "UpperTorso"),
            ("RightLowerArm", "RightUpperArm"),
            ("RightHand", "RightLowerArm"),
            ("LeftUpperLeg", "LowerTorso"),
            ("LeftLowerLeg", "LeftUpperLeg"),
            ("LeftFoot", "LeftLowerLeg"),
            ("RightUpperLeg", "LowerTorso"),
            ("RightLowerLeg", "RightUpperLeg"),
            ("RightFoot", "RightLowerLeg"),
        ]
    } else {
        &[
            ("Torso", "HumanoidRootPart"),
            ("Head", "Torso"),
            ("Left Arm", "Torso"),
            ("Right Arm", "Torso"),
            ("Left Leg", "Torso"),
            ("Right Leg", "Torso"),
        ]
    };
    let mut curves = std::collections::BTreeMap::new();
    let mut times = vec![0., duration];
    for track in list(a, "tracks", 15)? {
        let name = s(track, "joint", "");
        if !joints.iter().any(|j| j.0 == name) || curves.contains_key(name) {
            return Err(format!(
                "Articulation inconnue ou dupliquée pour {rig} · {name}"
            ));
        }
        let mut keys = vec![];
        for k in list(track, "keys", 48)? {
            let t = n(k, "time", 0., 0., duration)?;
            if keys.last().is_some_and(|x: &Key| x.0 >= t) {
                return Err("Les temps doivent être strictement croissants".into());
            }
            keys.push((
                t,
                vector(k, "rotation", [0.; 3], -360., 360.)?,
                vector(k, "position", [0.; 3], -10., 10.)?,
            ));
            times.push(t);
        }
        if a["shortestArc"] == true {
            for i in 1..keys.len() {
                for k in 0..3 {
                    let prev = keys[i - 1].1[k];
                    keys[i].1[k] = prev + (keys[i].1[k] - prev + 180.).rem_euclid(360.) - 180.;
                }
            }
        }
        if a["mirror"] == true {
            for (_, r, p) in &mut keys {
                r[1] *= -1.;
                r[2] *= -1.;
                p[0] *= -1.;
            }
        }
        curves.insert(name, keys);
    }
    if a.get("reach").is_some() {
        if rig != "R15" {
            return Err("La cinématique à deux segments nécessite R15".into());
        }
        let mut upper = vec![];
        let mut lower = vec![];
        let reach = &a["reach"];
        let side = s(reach, "side", "right");
        let (u, l) = match side {
            "right" => ("RightUpperArm", "RightLowerArm"),
            "left" => ("LeftUpperArm", "LeftLowerArm"),
            _ => return Err("Côté invalide".into()),
        };
        if curves.contains_key(u) || curves.contains_key(l) {
            return Err("Piste du bras déjà définie".into());
        }
        let a1 = n(reach, "upper", 0.86, 0.1, 5.)?;
        let a2 = n(reach, "lower", 0.82, 0.1, 5.)?;
        let mut prev = -1.;
        for k in list(reach, "targets", 24)? {
            let time = n(k, "time", 0., 0., duration)?;
            let forward = n(k, "forward", 0., -10., 10.)?;
            let down = n(k, "down", 1., -10., 10.)?;
            let radius = forward.hypot(down);
            if time <= prev || radius < 0.0001 || radius < (a1 - a2).abs() || radius > a1 + a2 {
                return Err("Cible hors de portée ou temps non croissants".into());
            }
            prev = time;
            times.push(time);
            let bend = ((radius * radius - a1 * a1 - a2 * a2) / (2. * a1 * a2))
                .clamp(-1., 1.)
                .acos();
            let shoulder = forward.atan2(down) - (a2 * bend.sin()).atan2(a1 + a2 * bend.cos());
            if shoulder.abs() > 2.95 || bend > 2.8 {
                return Err("Angle du bras hors limite".into());
            }
            upper.push((time, [shoulder.to_degrees(), 0., 0.], [0.; 3]));
            lower.push((time, [bend.to_degrees(), 0., 0.], [0.; 3]));
        }
        curves.insert(u, upper);
        curves.insert(l, lower);
    }
    let easing = s(a, "easing", "smooth");
    if !matches!(easing, "linear" | "smooth" | "cubic" | "slerp") {
        return Err("Interpolation invalide".into());
    }
    let smooth = easing != "linear";
    times.sort_by(f32::total_cmp);
    times.dedup();
    if times.len() > 50 {
        return Err("50 temps distincts maximum".into());
    }
    if smooth {
        for i in 1..=24 {
            let t = duration * i as f32 / 25.;
            if times.len() < 50 && !times.iter().any(|v| (*v - t).abs() < 0.0001) {
                times.push(t)
            }
        }
        times.sort_by(f32::total_cmp)
    }
    let mut markers = vec![];
    if a.get("markers").is_some() {
        for m in list(a, "markers", 24)? {
            let t = n(m, "time", 0., 0., duration)?;
            markers.push((t, clean_name(m, "Event")));
            if !times.contains(&t) {
                times.push(t)
            }
        }
        times.sort_by(f32::total_cmp);
        if times.len() > 50 {
            return Err("Trop de temps et marqueurs".into());
        }
    }
    let blend = n(a, "loopBlend", 0., 0., 0.5)?;
    if blend > 0. && a["loop"] != true {
        return Err("Active loop pour raccorder les poses".into());
    }
    if blend > 0. {
        for j in 0..6 {
            let t = duration * (1. - blend + blend * j as f32 / 6.);
            if times.len() < 50 && !times.iter().any(|v| (*v - t).abs() < 0.0001) {
                times.push(t)
            }
        }
        times.sort_by(f32::total_cmp);
    }
    let mut frames = vec![];
    for t in times {
        let mut poses = vec![json!({"name":"HumanoidRootPart","rotation":[0,0,0]})];
        for &(name, parent) in joints {
            let flipped;
            let source = if a["mirror"] == true {
                flipped = if let Some(tail) = name.strip_prefix("Left") {
                    format!("Right{tail}")
                } else if let Some(tail) = name.strip_prefix("Right") {
                    format!("Left{tail}")
                } else {
                    name.to_string()
                };
                &flipped[..]
            } else {
                name
            };
            let (mut r, mut p) = curves
                .get(source)
                .map(|keys| sample(keys, t, easing))
                .unwrap_or(([0.; 3], [0.; 3]));
            if blend > 0. && t >= duration * (1. - blend) {
                let f = ((t / duration - 1. + blend) / blend).clamp(0., 1.);
                let f = f * f * (3. - 2. * f);
                if let Some(keys) = curves.get(source) {
                    let (r0, p0) = sample(keys, 0., easing);
                    if easing == "slerp" {
                        r = slerp(r, r0, f);
                    }
                    for k in 0..3 {
                        if easing != "slerp" {
                            r[k] += ((r0[k] - r[k] + 180.).rem_euclid(360.) - 180.) * f;
                        }
                        p[k] += (p0[k] - p[k]) * f;
                    }
                }
            }
            poses.push(json!({"name":name,"parent":parent,"rotation":r,"position":p}))
        }
        let events: Vec<_> = markers.iter().filter(|m| m.0 == t).map(|m| &m.1).collect();
        frames.push(json!({"time":t,"poses":poses,"markers":events}))
    }
    procedural::follow(a,&mut frames)?;
    Ok(
        json!({"name":clean_name(a,"Animation"),"rig":rig,"duration":duration,"easing":easing,"frames":frames,"loop":a["loop"]==true,"preset":"custom"}),
    )
}
pub(super) fn effects(a: &Value) -> Result<Value> {
    let mut layers = vec![];
    let mut rate = 0.;
    for src in list(a, "emitters", 6)? {
        let mut obj = vfx(src)?;
        let end = rgb(src, "endColor", rgb(src, "color", [0.46, 0.9, 0.72])?)?;
        obj["endColor"] = json!(end);
        if src.get("curve").is_some() {
            let mut knots = vec![];
            let mut prev = -1.;
            for key in list(src, "curve", 10)? {
                let time = n(key, "time", 0., 0., 1.)?;
                if time <= prev || (knots.is_empty() && time != 0.) {
                    return Err("Courbe VFX attendue de 0 à 1 en ordre croissant".into());
                }
                knots.push(json!({"time":time,"size":n(key,"size",0.5,0.,20.)?,"opacity":n(key,"opacity",1.,0.,1.)?,"color":rgb(key,"color",end)?}));
                prev = time;
            }
            if prev != 1. {
                return Err("Clé finale VFX requise à 1".into());
            }
            obj["curve"] = json!(knots);
        }
        for (k, def, min, max) in [
            ("size", 0.45, 0.01, 20.),
            ("endSize", 0.05, 0., 20.),
            ("spread", 35., 0., 180.),
            ("speedVariance", 0., 0., 0.9),
            ("lifetimeVariance", 0., 0., 0.9),
            ("light", 0.6, 0., 1.),
            ("drag", 0., 0., 15.),
            (
                "opacity",
                if obj["preset"] == "smoke" { 0.4 } else { 1. },
                0.,
                1.,
            ),
            ("fadeIn", 0., 0., 0.9),
            ("spin", 0., -720., 720.),
            ("stretch", 0., -0.8, 3.),
            ("offset", 0., 0., 4.),
            ("burst", 0., 0., 100.),
            ("flash", 0., 0., 5.),
        ] {
            obj[k] = json!(n(src, k, def, min, max)?)
        }
        let direction = s(src, "direction", "up");
        if !matches!(direction, "up" | "down" | "left" | "right") {
            return Err("Direction inconnue".into());
        }
        obj["direction"] = json!(direction);
        obj["acceleration"] = json!(vector(src, "acceleration", [0.; 3], -100., 100.)?);
        rate += n(src, "rate", 35., 1., 100.)?;
        layers.push(obj)
    }
    if rate > 240. {
        return Err("Débit maximal de 240 particules par seconde".into());
    }
    Ok(
        json!({"area":n(a,"area",0.2,0.2,240.)?,"name":clean_name(a,"Effet"),"position":vector(a,"position",[0.,3.,0.],-5000.,5000.)?,"emitters":layers,"preset":"custom"}),
    )
}
// Time-domain oscillator bank. SFX use seconds, notes use beats.
pub(super) fn audio(a: &Value, music: bool) -> Result<(Vec<u8>, Value)> {
    let key = if music { "notes" } else { "layers" };
    let voices = list(a, key, if music { 384 } else { 24 })?;
    let bpm = n(a, "bpm", 100., 50., 180.)?;
    let scale = if music { 60. / bpm } else { 1. };
    let dur = n(a, "duration", if music { 8. } else { 2. }, 0.1, 24.)?;
    let sr = if a["hd"] == true { 44100u32 } else { 22050u32 };
    let stereo = a["stereo"] == true;
    let count = (sr as f32 * dur) as usize;
    let mut left = vec![0f32; count];
    let mut right = vec![0f32; count];
    let mut budget = 0;
    let mut seed = whole(a, "seed", 124, 0, 100000)? as u32;
    let mut score = vec![];
    let swing = if music {
        n(a, "swing", 0., 0., 0.45)?
    } else {
        0.
    };
    let quantize = if music {
        whole(a, "grid", 0, 0, 16)?
    } else {
        0
    };
    for v in voices {
        let mut beat = n(v, "start", 0., 0., dur / scale)?;
        if quantize > 0 {
            let grid = quantize as f32;
            beat = (beat * grid).round() / grid
        }
        let shift = if (beat.fract() - 0.5).abs() < 0.001 {
            swing * 0.5 * scale
        } else {
            0.
        };
        let start = beat * scale + shift;
        let mut len = n(
            v,
            "length",
            if music { 0.5 } else { dur - start },
            0.001,
            72.,
        )? * scale;
        if shift > 0. && start + len - shift <= dur + 0.0001 {
            len = len.min(dur - start)
        }
        if start >= dur || start + len > dur + 0.0001 {
            return Err("Une voix dépasse la durée du fichier".into());
        }
        let hz = if music {
            440. * 2f32.powf((n(v, "midi", 60., 12., 108.)? - 69.) / 12.)
        } else {
            n(v, "frequency", 440., 20., 9000.)?
        };
        let end = n(v, "endFrequency", hz, 20., 9000.)?;
        let pan = n(v, "pan", 0., -1., 1.)?;
        let end_pan = n(v, "endPan", pan, -1., 1.)?;
        let gain = n(v, "gain", 0.55, 0., 1.)?;
        if music {
            let channel = if v["drum"]==true {9} else {match s(v, "wave", "sine") {
                "piano" => 0,
                "pluck" => 2,
                "brass" => 3,
                "fm" => 4,
                "bell" => 5,
                "noise" => 9,
                _ => 1,
            }};
            score.push(json!([
                start / scale,
                (start + len) / scale,
                n(v, "midi", 60., 12., 108.)?,
                gain,
                channel
            ]));
        }
        let attack = n(v, "attack", 0.008, 0., 5.)?.max(0.0001);
        let release = n(v, "release", 0.09, 0., 5.)?.max(0.001);
        let decay = n(v, "decay", 1.3, 0., 60.)?;
        let wave = s(v, "wave", "sine");
        let cents = n(v, "vibrato", 0., 0., 120.)?;
        let rate = n(v, "vibratoHz", 5., 0.1, 20.)?;
        let sustain = n(v, "sustain", 0., 0., 1.)?;
        let modulation = n(v, "tremolo", 0., 0., 1.)?;
        let pulse = n(v, "tremoloHz", 5., 0.1, 50.)?;
        let ratio = n(v, "fmRatio", 2.01, 0.1, 8.)?;
        let index = n(v, "fmIndex", 3., 0., 12.)?;
        let curve = n(v, "pitchCurve", 1., 0.1, 6.)?;
        let mut phase = 0f32;
        // Independent, phase-continuous partials for struck strings and resonating objects.
        let hardness=n(v,"hardness",0.5,0.,1.)?;
        let modes: [(f32, f32, f32); 6] = if wave=="impact" && v.get("resonance").is_some() {
            match s(v,"resonance","") {
                "wood"=>[(1.,0.6,8.),(1.82,0.28,12.),(2.77,0.17,18.),(4.23,0.13,30.),(5.3,0.08,36.),(7.1,0.04,48.)],
                "metal"=>[(1.,0.47,1.3),(1.003,0.18,1.6),(2.71,0.22,2.4),(4.13,0.17,3.8),(5.92,0.12,6.),(8.81,0.08,9.)],
                "glass"=>[(1.,0.45,2.),(2.32,0.27,2.8),(2.34,0.16,4.2),(3.96,0.15,3.1),(6.1,0.1,5.5),(9.5,0.06,9.)],
                _=>return Err("Résonance inconnue".into()),
            }
        } else if wave == "impact" {
            [
                (1., 0.48, 5.),
                (1.47, 0.2, 8.),
                (2.32, 0.17, 11.),
                (3.88, 0.14, 17.),
                (5.41, 0.09, 24.),
                (7.7, 0.07, 36.),
            ]
        } else {
            [
                (1., 0.41, 0.32),
                (1.0013, 0.25, 0.43),
                (2.0008, 0.19, 0.83),
                (3.003, 0.11, 1.9),
                (4.008, 0.065, 3.8),
                (6.027, 0.04, 7.),
            ]
        };
        let mut phases = [0f32; 6];
        // Fractional Karplus-Strong delay with a half-sample loss filter.
        // Size for the lowest pitch, including downward vibrato.
        let mut string=Vec::new();
        if wave=="pluck" {
            let period=sr as f32/hz.min(end)*2f32.powf(cents/1200.);
            let mut last=0.;
            for _ in 0..period.ceil() as usize+4 {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                last+=(seed as f32/u32::MAX as f32*2.-1.-last)*(0.25+0.75*hardness);
                string.push(last);
            }
            let dc=string.iter().sum::<f32>()/string.len() as f32;
            for x in &mut string {*x-=dc;}
        }
        let mut string_last=0.;
        let harmonics = (sr as f32 * 0.45 / hz.max(end)).min(8.) as usize;
        let base = (start * sr as f32) as usize;
        let length = (len * sr as f32) as usize;
        budget += length;
        if budget > 12_000_000 {
            return Err("Trop de voix simultanées".into());
        }
        for (i, sample) in left
            .iter_mut()
            .skip((start * sr as f32) as usize)
            .take(length)
            .enumerate()
        {
            let t = i as f32 / sr as f32;
            let pitch = if cents > 0. {
                2f32.powf(cents * (t * rate * std::f32::consts::TAU).sin() / 1200.)
            } else {
                1.
            };
            let step = pitch * (hz + (end - hz) * (t / len).powf(curve)) / sr as f32;
            phase = (phase + step).fract();
            let sine = (phase * std::f32::consts::TAU).sin();
            let y = match wave {
                "impact" | "piano" => {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let knock = if wave == "impact" { 0.42 } else { 0.055 }*(0.2+1.6*hardness);
                    let mut sum =
                        (seed as f32 / u32::MAX as f32 * 2. - 1.) * knock * (-155. * t).exp();
                    for (p, (ratio, weight, damping)) in phases.iter_mut().zip(modes) {
                        let freq = step * ratio;
                        *p = (*p + freq).fract();
                        let rolloff = ((0.5 - freq) * 20.).clamp(0., 1.);
                        if rolloff > 0. {
                            sum += (*p * std::f32::consts::TAU).sin()
                                * weight * (1.+(hardness-0.5)*(ratio-1.).clamp(0.,2.)*0.8)
                                * rolloff
                                * (-damping * t).exp();
                        }
                    }
                    sum
                }
                "sine" => sine,
                "triangle" => 1. - 4. * (phase - 0.5).abs(),
                "square" => sine.signum(),
                "bell" => {
                    sine * 0.77
                        + (phase * std::f32::consts::TAU * 3.).sin() * 0.23 * (-5. * t).exp()
                }
                "pluck" => {
                    let period=(step.recip()-0.5).clamp(1.,(string.len()-2) as f32);
                    let write=i%string.len();
                    let read=(write+string.len()-period.floor() as usize)%string.len();
                    let prev=(read+string.len()-1)%string.len();
                    let raw=string[read]+period.fract()*(string[prev]-string[read]);
                    string[write]=(raw+string_last)*0.498;
                    string_last=raw;
                    raw
                }
                "brass" => {
                    (1..=harmonics)
                        .map(|h| (phase * std::f32::consts::TAU * h as f32).sin() / h as f32)
                        .sum::<f32>()
                        * 0.64
                }
                "fm" => {
                    let p = phase * std::f32::consts::TAU;
                    (p + index * (-4. * t).exp() * (p * ratio).sin()).sin()
                }
                "noise" => {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    seed as f32 / u32::MAX as f32 * 2. - 1.
                }
                _ => return Err("Forme d’onde inconnue".into()),
            };
            let mono = gain
                * y
                * (t / attack).min(1.)
                * ((len - t) / release).min(1.)
                * (sustain + (1. - sustain) * (-decay * t).exp())
                * (1. - modulation * 0.5 * (1. - (std::f32::consts::TAU * pulse * t).cos()));
            if stereo {
                let position = pan + (end_pan - pan) * t / len;
                let (rvol, lvol) = ((position + 1.) * std::f32::consts::FRAC_PI_4).sin_cos();
                *sample += mono * lvol;
                right[base + i] += mono * rvol
            } else {
                *sample += mono;
            }
        }
    }
    if !music {
        creative::pass_by(a,&mut left,&mut right,sr)?;
        procedural::reflections(a,&mut left,&mut right,sr)?;
    }
    let delay = n(a, "delay", 0., 0., 1.)?;
    let feedback = n(a, "feedback", 0.32, 0., 0.85)?;
    let lag = (delay * sr as f32) as usize;
    let cutoff = n(a, "cutoff", 9500., 50., 10000.)?;
    let end_cutoff = n(a, "endCutoff", cutoff, 50., 10000.)?;
    let coeff = |f: f32| 1. - (-std::f32::consts::TAU * f / sr as f32).exp();
    let start_alpha = coeff(cutoff);
    let room = n(a, "room", 0., 0., 0.88)?;
    let process = |samples: &mut Vec<f32>, offset: usize| {
        let mut filtered = 0.;
        for i in 0..count {
            let alpha = if cutoff == end_cutoff {
                start_alpha
            } else {
                coeff(cutoff + (end_cutoff - cutoff) * i as f32 / count as f32)
            };
            filtered += alpha * (samples[i] - filtered);
            samples[i] = filtered;
            if lag > 0 && i >= lag {
                samples[i] += samples[i - lag] * feedback
            }
        }
        if room > 0. {
            for millis in [29, 37, 43, 53] {
                let delay = (sr as usize * millis) / 1000 + offset;
                let mut line = vec![0f32; delay];
                for (i, s) in samples.iter_mut().enumerate() {
                    let a = &mut line[i % delay];
                    let wet = *a;
                    *a = *s + wet * room;
                    *s += room * 0.22 * wet;
                }
            }
        }
    };
    process(&mut left, 0);
    if stereo {
        process(&mut right, 73)
    }
    let width = n(a, "width", 1., 0., 2.)?;
    if stereo && width != 1. {
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let mid = (*l + *r) * 0.5;
            let side = (*l - *r) * 0.5 * width;
            *l = mid + side;
            *r = mid - side;
        }
    }
    let bass = 10f32.powf(n(a, "bassDb", 0., -15., 15.)? / 20.);
    let high = 10f32.powf(n(a, "trebleDb", 0., -15., 15.)? / 20.);
    let threshold = 10f32.powf(n(a, "thresholdDb", 0., -40., 0.)? / 20.);
    let ratio = n(a, "ratio", 1., 1., 16.)?;
    let mut env = 0f32;
    let mut low = [0.; 2];
    let mut lp = [0.; 2];
    let channels = if stereo { 2 } else { 1 };
    for i in 0..count {
        let mut frame = [left[i], right[i]];
        for k in 0..channels {
            low[k] += coeff(170.) * (frame[k] - low[k]);
            lp[k] += coeff(3600.) * (frame[k] - lp[k]);
            frame[k] += low[k] * (bass - 1.) + (frame[k] - lp[k]) * (high - 1.);
        }
        let level = frame[0].abs().max(frame[1].abs());
        env += (level - env) * if level > env { coeff(80.) } else { coeff(3.) };
        let gain = if env > threshold {
            (env / threshold).powf(1. / ratio - 1.)
        } else {
            1.
        };
        left[i] = frame[0] * gain;
        right[i] = frame[1] * gain;
    }
    let seamless = a["loop"] == true;
    if seamless {
        // Smooth both endpoints toward the same sample while retaining the bar duration.
        for samples in [&mut left, &mut right] {
            let window = (sr as usize / 90).min(count / 4);
            for j in 0..window {
                let t = j as f32 / window as f32;
                let weight = 0.25 * (1. + (t * std::f32::consts::PI).cos());
                let diff = (samples[count - 1 - j] - samples[j]) * weight;
                samples[j] += diff;
                samples[count - 1 - j] -= diff;
            }
        }
    }
    let peak = left.iter().chain(&right).fold(
        if a["normalize"] == true {
            0.00001f32
        } else {
            1f32
        },
        |p, x| p.max(x.abs()),
    );
    let volume = n(a, "volume", 0.75, 0., 1.)? / peak;
    let mut pcm = Vec::new();
    for i in 0..count {
        for v in [left[i], right[i]].iter().take(if stereo { 2 } else { 1 }) {
            let fade = if seamless {
                1.
            } else {
                ((count - i) as f32 / 240.).min(1.)
            };
            pcm.extend(((v * volume * 32766. * fade) as i16).to_le_bytes())
        }
    }
    let (mut bytes, mut meta) = pack_wave(pcm, dur, sr, bpm, "custom")?;
    if stereo {
        bytes[22..24].copy_from_slice(&2u16.to_le_bytes());
        bytes[28..32].copy_from_slice(&(sr * 4).to_le_bytes());
        bytes[32..34].copy_from_slice(&4u16.to_le_bytes());
    }
    meta["channels"] = json!(if stereo { 2 } else { 1 });
    meta["voices"] = json!(voices.len());
    if music {
        meta["score"] = json!(score);
    }
    meta["loop"] = json!(seamless);
    Ok((bytes, meta))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cubic_passes_through_keys_without_overshoot() {
        let keys = [
            (0., [0.; 3], [0.; 3]),
            (1., [25.; 3], [1.; 3]),
            (2., [50.; 3], [0.; 3]),
        ];
        let (r, p) = sample(&keys, 0.5, "cubic");
        assert!(r[0] < 12.5 && r[0] > 0.);
        assert_eq!(p, [0.5; 3]);
        assert_eq!(sample(&keys, 1., "cubic").0, [25.; 3]);
    }
    #[test]
    fn modulation_changes_samples() {
        for music in [false, true] {
            let k = if music { "notes" } else { "layers" };
            let mut a = json!({"duration":1.0,k:[{}]});
            let b = audio(&a, music).unwrap().0;
            a[k][0]["vibrato"] = json!(32);
            let c = audio(&a, music).unwrap().0;
            assert_ne!(b, c);
            a["endCutoff"] = json!(150);
            assert_ne!(c, audio(&a, music).unwrap().0)
        }
    }
    #[test]
    fn rounded_shapes_and_terrain() {
        let (_, m) = geometry::compose(&json!({"parts":[{"shape":"box","bevel":0.1}]})).unwrap();
        assert_eq!(m["triangles"], 300);
        assert!(geometry::compose(&json!({"parts":[{"shape":"box","bevel":0.6}]})).is_err());
        let land = |smooth: bool| {
            geometry::terrain(&json!({"resolution":10,"smoothNormals":smooth}))
                .unwrap()
                .0
        };
        assert_ne!(land(true), land(false))
    }
}
#[cfg(test)]
#[test]
fn advanced_production() {
    let (_, m) = geometry::compose(
        &json!({"parts":[{"shape":"tube","path":[[0,0,0],[0,2,0],[1,3,0]],"radius":0.12}]}),
    )
    .unwrap();
    assert_eq!(m["triangles"], 96);
    let land = |a| geometry::terrain(&a).unwrap().0;
    assert_ne!(
        land(json!({})),
        land(json!({"corridors":[{"points":[[0,0],[1,1]],"width":10}]}))
    );
    let v=animate(&json!({"mirror":true,"shortestArc":true,"markers":[{"name":"Hit","time":0.5}],"tracks":[{"joint":"LeftHand","keys":[{"time":0,"rotation":[170,0,0]},{"time":1,"rotation":[-170,0,0]}]}]}),"R15",1.).unwrap();
    let f = v["frames"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["markers"][0] == "Hit")
        .unwrap();
    assert_eq!(f["poses"][9]["rotation"][0], 180.0);
    assert!(layout(
        &json!({"elements":[{"type":"button","name":"A","toggle":"Missing"}]}),
        800.,
        450.
    )
    .is_err());
    let fx = effects(&json!({"emitters":[{"flash":2,"burst":50,"spin":120}]})).unwrap();
    assert_eq!(fx["emitters"][0]["spin"], 120.);
    for wave in ["fm", "brass", "pluck"] {
        let (w,_)=audio(&json!({"duration":1,"notes":[{"wave":wave,"pan":-1}],"hd":true,"room":0.4,"stereo":true}),true).unwrap();
        assert_eq!(w.len(), 44100 * 4 + 44);
        assert_eq!(w[22], 2);
        assert!(w[44..].chunks_exact(4).any(|s| s[0] != 0));
        assert!(w[44..].chunks_exact(4).all(|s| s[2] == 0 && s[3] == 0));
    }
}

#[cfg(test)]
mod fidelity {
    use super::*;
    #[test]
    fn quaternion_midpoint_and_seam() {
        let angle = slerp([0., 0., 170.], [0., 0., -170.], 0.5);
        assert!((angle[2].abs() - 180.).abs() < 0.001);
        let a = [42., 85., -70.];
        let b = [-80., 41., 96.];
        let q = quaternion(slerp(a, b, 0.5));
        let dot = |r| {
            quaternion(r)
                .into_iter()
                .zip(q)
                .map(|(x, y)| x * y)
                .sum::<f32>()
                .abs()
        };
        assert!((dot(a) - dot(b)).abs() < 0.0001);
        assert!(dot(a) > 0.70);
    }
    #[test]
    fn layout_direction_and_ranges() {
        let l=layout(&json!({"elements":[{"type":"button","color":"#FFFF00","gradientAngle":45,"textStroke":0.4},{"type":"button","color":"#060A09"}]}),640.,480.).unwrap();
        assert_eq!(l["elements"][0]["textColor"], "#000000");
        assert_eq!(l["elements"][1]["textColor"], "#FFFFFF");
        assert_eq!(l["elements"][0]["gradientAngle"], 45.);
        assert!(effects(&json!({"emitters":[{"direction":"bad"}]})).is_err());
        assert!(effects(&json!({"emitters":[{"speedVariance":1}]})).is_err());
        assert_eq!(
            effects(&json!({"emitters":[{"direction":"down"}]})).unwrap()["emitters"][0]
                ["direction"],
            "down"
        );
    }
    #[test]
    fn stereo_movement_and_modal_synthesis() {
        let mut a = json!({"duration":1,"stereo":true,"layers":[{"wave":"impact","pan":-1,"endPan":1,"frequency":130,"length":1,"decay":0}]});
        let (w, _) = audio(&a, false).unwrap();
        let channels = |data: &[u8]| {
            data.chunks_exact(4).fold([0i64; 2], |acc, v| {
                std::array::from_fn(|i| {
                    acc[i] + (i16::from_le_bytes([v[i * 2], v[i * 2 + 1]]) as i64).abs()
                })
            })
        };
        let start = channels(&w[44..4044]);
        let end = channels(&w[w.len() - 8000..]);
        assert!(start[0] > start[1] && end[1] > end[0]);
        a["layers"][0]["wave"] = json!("piano");
        assert_ne!(audio(&a, false).unwrap().0, w);
        a["layers"][0]["endPan"] = json!(2);
        assert!(audio(&a, false).is_err());
    }
    #[test]
    fn altitude_biomes_are_deterministic() {
        let input = json!({"biome":"alpine","resolution":20,"textured":false});
        let (data, meta) = geometry::terrain(&input).unwrap();
        assert_eq!(meta["biome"], "alpine");
        assert_eq!(geometry::terrain(&input).unwrap().0, data);
        assert_ne!(
            geometry::terrain(&json!({"biome":"arid","resolution":20,"textured":false}))
                .unwrap()
                .0,
            data
        );
        assert!(geometry::terrain(&json!({"biome":"bad"})).is_err());
    }
}

#[test]
fn reach_target_fk_and_theme() {
    let a = json!({"tracks":[{"joint":"Head","keys":[{"time":0}]}],"reach":{"side":"left","upper":1,"lower":1,"targets":[{"time":0,"forward":1,"down":1}]}});
    let pose = animate(&a, "R15", 2.).unwrap();
    let rotation = |name: &str| {
        (pose["frames"][0]["poses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == name)
            .unwrap()["rotation"][0]
            .as_f64()
            .unwrap())
        .to_radians()
    };
    let shoulder = rotation("LeftUpperArm");
    let arm = shoulder + rotation("LeftLowerArm");
    assert!(
        (shoulder.sin() + arm.sin() - 1.).abs() < 1e-5
            && (shoulder.cos() + arm.cos() - 1.).abs() < 1e-5
    );
    assert!(animate(&a, "R6", 2.).is_err());
    let ui=layout(&json!({"palette":{"accent":"#DCBBFF"},"elements":[{"type":"button","token":"accent","font":"bold"}]}),640.,480.).unwrap();
    assert_eq!(ui["elements"][0]["color"], "#DCBBFF");
}

#[test]
fn midi_and_loop() {
    let a = json!({"notes":[{"midi":64,"length":1,"wave":"piano"}],"bpm":120,"duration":0.5,"stereo":true,"loop":true,"thresholdDb":-18,"ratio":4,"bassDb":3,"exportMidi":true});
    let (w, mut meta) = audio(&a, true).unwrap();
    let files = super::outputs::check("music", &w, &a, &mut meta).unwrap();
    assert_eq!(&files[0].1[..4], b"MThd");
    assert_eq!(&w[44..48], &w[w.len() - 4..]);
    assert!(meta["qc"]["rms"].as_f64().unwrap() > 0.);
}

#[test]
fn contrast_and_resonance_are_measured(){
    let frame=layout(&json!({"autoContrast":true,"elements":[{"type":"button","color":"#EEEEEE","gradient":[0.05,0.05,0.05]}]}),640.,360.).unwrap();
    assert!(frame["adjustments"][0]["minContrast"].as_f64().unwrap()>=4.5);
    let sound=|r|audio(&json!({"duration":0.4,"layers":[{"wave":"impact","resonance":r}]}),false).unwrap().0;
    assert_ne!(sound("wood"),sound("metal"));
    assert_ne!(sound("metal"),sound("glass"));
}
#[test]
fn pluck_responds_to_fractional_pitch(){
    let note=|hz|audio(&json!({"duration":0.3,"layers":[{"wave":"pluck","frequency":hz}]}),false).unwrap().0;
    assert_ne!(note(1200),note(1210));
    assert_eq!(note(1200),note(1200));
}
