use super::*;
pub(super) fn layout(a: &Value, w: f32, h: f32) -> Result<Value> {
    let mut out = vec![];
    for e in list(a, "elements", 64)? {
        let kind = s(e, "type", "");
        if !["frame", "label", "bar", "button"].contains(&kind) {
            return Err("Élément 2D inconnu".into());
        }
        let color = s(e, "color", "#FFFFFF");
        if color.len() != 7
            || !color.starts_with('#')
            || !color[1..].bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err("Couleur #RRGGBB requise".into());
        }
        let x = n(e, "x", 0., 0., 1.)?;
        let y = n(e, "y", 0., 0., 1.)?;
        let width = n(e, "w", 0.2, 0.001, 1.)?;
        let height = n(e, "h", 0.1, 0.001, 1.)?;
        if x + width > 1.00001 || y + height > 1.00001 {
            return Err("Un élément dépasse de l’écran".into());
        }
        let align = s(e, "align", "center");
        if !matches!(align, "left" | "center" | "right") {
            return Err("Alignement invalide".into());
        }
        let name = clean_name(e, &format!("Item_{}", out.len() + 1));
        if out.iter().any(|o: &Value| o["name"] == name) {
            return Err("Nom de calque en double".into());
        }
        let toggle = s(e, "toggle", "");
        if !toggle.is_empty() && (kind != "button" || toggle == name) {
            return Err("Seul un bouton peut cibler un autre calque".into());
        }
        out.push(json!({"toggle":toggle,"hidden":e["hidden"]==true,"name":name,"type":kind,"align":align,"rotation":n(e,"rotation",0.,-180.,180.)?,"color":color,"x":x,"y":y,"w":width,"h":height,"fontSize":n(e,"fontSize",18.,8.,90.)?,"radius":n(e,"radius",0.,0.,100.)?,"text":s(e,"text","").chars().take(120).collect::<String>(),"value":n(e,"value",1.,0.,1.)?}))
    }
    for el in &out {
        if el["toggle"] != "" && !out.iter().any(|x| x["name"] == el["toggle"]) {
            return Err("Calque cible introuvable".into());
        }
    }
    Ok(
        json!({"version":2,"name":clean_name(a,"Interface"),"width":w,"height":h,"elements":out,"preset":"custom"}),
    )
}
type Key = (f32, V, V);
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
    let k = if easing == "smooth" {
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
    (mix(|k| k.1), mix(|k| k.2))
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
    let easing = s(a, "easing", "smooth");
    if !matches!(easing, "linear" | "smooth" | "cubic") {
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
            let (r, p) = curves
                .get(source)
                .map(|keys| sample(keys, t, easing))
                .unwrap_or(([0.; 3], [0.; 3]));
            poses.push(json!({"name":name,"parent":parent,"rotation":r,"position":p}))
        }
        let events: Vec<_> = markers.iter().filter(|m| m.0 == t).map(|m| &m.1).collect();
        frames.push(json!({"time":t,"poses":poses,"markers":events}))
    }
    Ok(
        json!({"name":clean_name(a,"Animation"),"rig":rig,"duration":duration,"frames":frames,"loop":a["loop"]==true,"preset":"custom"}),
    )
}
pub(super) fn effects(a: &Value) -> Result<Value> {
    let mut layers = vec![];
    let mut rate = 0.;
    for src in list(a, "emitters", 6)? {
        let mut obj = vfx(src)?;
        let end = rgb(src, "endColor", rgb(src, "color", [0.46, 0.9, 0.72])?)?;
        obj["endColor"] = json!(end);
        for (k, def, min, max) in [
            ("size", 0.45, 0.01, 20.),
            ("endSize", 0.05, 0., 20.),
            ("spread", 35., 0., 180.),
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
        obj["acceleration"] = json!(vector(src, "acceleration", [0.; 3], -100., 100.)?);
        rate += n(src, "rate", 35., 1., 100.)?;
        layers.push(obj)
    }
    if rate > 240. {
        return Err("Débit maximal de 240 particules par seconde".into());
    }
    Ok(
        json!({"name":clean_name(a,"Effet"),"position":vector(a,"position",[0.,3.,0.],-5000.,5000.)?,"emitters":layers,"preset":"custom"}),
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
    let mut seed = 124u32;
    for v in voices {
        let start = n(v, "start", 0., 0., dur / scale)? * scale;
        let len = n(
            v,
            "length",
            if music { 0.5 } else { dur - start },
            0.001,
            72.,
        )? * scale;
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
        let (rvol, lvol) = ((pan + 1.) * std::f32::consts::FRAC_PI_4).sin_cos();
        let gain = n(v, "gain", 0.55, 0., 1.)?;
        let attack = n(v, "attack", 0.008, 0., 5.)?.max(0.0001);
        let release = n(v, "release", 0.09, 0., 5.)?.max(0.001);
        let decay = n(v, "decay", 1.3, 0., 60.)?;
        let wave = s(v, "wave", "sine");
        let cents = n(v, "vibrato", 0., 0., 120.)?;
        let rate = n(v, "vibratoHz", 5., 0.1, 20.)?;
        let mut phase = 0f32;
        let mut string = vec![0f32; ((sr as f32 / hz).round() as usize).max(2)];
        if wave == "pluck" {
            for x in &mut string {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *x = seed as f32 / u32::MAX as f32 * 2. - 1.;
            }
        }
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
            phase = (phase + pitch * (hz + (end - hz) * t / len) / sr as f32).fract();
            let sine = (phase * std::f32::consts::TAU).sin();
            let y = match wave {
                "sine" => sine,
                "triangle" => 1. - 4. * (phase - 0.5).abs(),
                "square" => sine.signum(),
                "bell" => {
                    sine * 0.77
                        + (phase * std::f32::consts::TAU * 3.).sin() * 0.23 * (-5. * t).exp()
                }
                "pluck" => {
                    let k = i % string.len();
                    let raw = string[k];
                    string[k] = (raw + string[(k + 1) % string.len()]) * 0.498;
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
                    (p + 3. * (-4. * t).exp() * (p * 2.01).sin()).sin()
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
                * (-decay * t).exp();
            *sample += if stereo { mono * lvol } else { mono };
            if stereo {
                right[base + i] += mono * rvol
            }
        }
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
    let peak = left.iter().chain(&right).fold(1f32, |p, x| p.max(x.abs()));
    let volume = n(a, "volume", 0.75, 0., 1.)? / peak;
    let mut pcm = Vec::new();
    for i in 0..count {
        for v in [left[i], right[i]].iter().take(if stereo { 2 } else { 1 }) {
            let fade = ((count - i) as f32 / 240.).min(1.);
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
