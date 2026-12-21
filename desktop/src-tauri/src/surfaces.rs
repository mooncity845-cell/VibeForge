//! Embedded, tileable surface maps and rigid GLB motion. No network resources.
use super::*;
fn tile(material: &str) -> Result<[Vec<u8>; 3]> {
    let mut pixels = Vec::new();
    let mut seed = 0x9a37_u32;
    for y in 0..128 {
        for x in 0..128 {
            let a = std::f32::consts::TAU * x as f32 / 128.;
            let b = std::f32::consts::TAU * y as f32 / 128.;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let grain = (seed >> 24) as f32 / 255. - 0.5;
            let vein = (a * 3. + (b * 2.).sin()).sin() + (b * 5. + a.sin()).sin();
            let tint = match material {
                "wood" => {
                    let rings = (a * 19. + 2.7 * vein + 0.9 * b.cos()).sin();
                    if x % 32 == 0 {
                        159.
                    } else {
                        223. + 12. * rings + 7. * vein + 19. * grain
                    }
                }
                "asphalt" => 206. + 52. * grain + 7. * vein,
                "fabric" => 218. + 13. * (a * 44.).sin() * (b * 44.).cos() + 11. * grain,
                "leather" => {
                    217. + 9. * vein + 27. * grain - 19. * (b * 11. + vein).sin().abs().powf(8.)
                }
                "plastic" => 250. + 5. * grain,
                "wet" => 232. + 7. * vein + 13. * grain,
                "weathered" => {
                    201. + 17. * vein + 52. * grain - 43. * (a * 6. + vein).cos().max(0.).powf(12.)
                }
                "steel" | "aluminium" => 240. + 7. * (b * 43.).sin() + 10. * grain,
                "stone" => {
                    218. + 15. * vein + 27. * grain - 19. * (a * 7. + vein).sin().abs().powf(12.)
                }
                "paint" => 247. + 9. * grain,
                _ => 232. + 31. * grain + 5. * vein - if grain < -0.47 { 24. } else { 0. },
            };
            pixels.push(tint.clamp(0., 255.) as u8)
        }
    }
    // Central differences on the torus keep the height derivative continuous at tile boundaries.
    let relief = match material {
        "stone" => 1.65,
        "wood" => 1.25,
        "aluminium" => 0.65,
        "paint" => 0.35,
        _ => 0.9,
    };
    let mut normals = Vec::with_capacity(128 * 128 * 3);
    let at = |x: usize, y: usize| pixels[(y % 128) * 128 + x % 128] as f32 * relief / 255.;
    for y in 0..128 {
        for x in 0..128 {
            let dx = at(x + 127, y) - at(x + 1, y);
            let dy = at(x, y + 1) - at(x, y + 127);
            let scale = 127.5 / (dx * dx + dy * dy + 1.).sqrt();
            normals.extend([dx, dy, 1.].map(|v| (127.5 + v * scale).round() as u8));
        }
    }
    let mut packed = Vec::with_capacity(pixels.len() * 3);
    for (i,&l) in pixels.iter().enumerate() {
        let (x,y)=(i%128,i/128);
        let mean=(at(x+127,y)+at(x+1,y)+at(x,y+127)+at(x,y+1))*0.25;
        let recess=((mean-at(x,y))*2.).clamp(0.,0.55);
        let occlusion=(255.*(1.-recess)) as u8;
        let metal=if material=="weathered" {l.saturating_sub((recess*200.) as u8)}else{255};
        let rough=match material {
            "wet"|"steel"|"aluminium"=>165.,
            "stone"|"concrete"|"asphalt"|"fabric"=>236.,
            _=>208.,
        };
        packed.extend([occlusion,(rough+recess*92.+(220.-l as f32)*0.35).clamp(0.,255.) as u8,metal]);
    }
    Ok([
        encode(&pixels, png::ColorType::Grayscale)?,
        encode(&normals, png::ColorType::Rgb)?,
        encode(&packed, png::ColorType::Rgb)?,
    ])
}
fn encode(pixels: &[u8], kind: png::ColorType) -> Result<Vec<u8>> {
    let mut out = vec![];
    {
        let mut encoder = png::Encoder::new(&mut out, 128, 128);
        encoder.set_color(kind);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(err)?;
        writer.write_image_data(pixels).map_err(err)?;
        writer.finish().map_err(err)?;
    }
    Ok(out)
}
pub(super) fn embed(doc: &mut Value, buf: &mut Vec<u8>) -> Result<usize> {
    let mut ids = std::collections::BTreeMap::new();
    let mut images = vec![];
    let mut textures = vec![];
    for i in 0..doc["materials"].as_array().unwrap().len() {
        let material = doc["materials"][i]["name"].as_str().unwrap().to_string();
        if matches!(material.as_str(), "glass" | "water" | "light") {
            continue;
        }
        let id = if let Some(&j) = ids.get(&material) {
            j
        } else {
            let j = images.len();
            for (kind, map) in ["albedo", "normal", "roughnessMetallic"]
                .into_iter()
                .zip(tile(&material)?)
            {
                let views = doc["bufferViews"].as_array_mut().unwrap();
                images.push(json!({"name":format!("{material}_{kind}"),"bufferView":views.len(),"mimeType":"image/png"}));
                textures.push(json!({"source":textures.len()}));
                views.push(json!({"buffer":0,"byteOffset":buf.len(),"byteLength":map.len()}));
                buf.extend(map);
                while buf.len() % 4 != 0 {
                    buf.push(0)
                }
            }
            ids.insert(material, j);
            j
        };
        doc["materials"][i]["pbrMetallicRoughness"]["metallicRoughnessTexture"] =
            json!({"index":id+2});
        doc["materials"][i]["occlusionTexture"]=json!({"index":id+2,"strength":0.68});
        doc["materials"][i]["normalTexture"] = json!({"index":id+1});
        doc["materials"][i]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index":id});
    }
    if !images.is_empty() {
        doc["images"] = json!(images);
        doc["textures"] = json!(textures);
    }
    Ok(ids.len())
}

pub(super) fn animate(
    doc: &mut Value,
    buf: &mut Vec<u8>,
    owners: &[usize],
    hinges: &[Value],
) -> Result<()> {
    if hinges.is_empty() {
        return Ok(());
    }
    let mut samplers = vec![];
    let mut channels = vec![];
    for (i, h) in hinges.iter().enumerate() {
        let target: Vec<_> = owners
            .iter()
            .enumerate()
            .filter_map(|(j, &group)| (group == i + 1).then_some(j))
            .collect();
        if target.is_empty() {
            return Err("Articulation sans géométrie".into());
        }
        let pivot = vector(h, "pivot", [0.; 3], -5000., 5000.)?;
        let axis = match s(h, "axis", "y") {
            "x" => 0,
            "y" => 1,
            "z" => 2,
            _ => return Err("Axe invalide".into()),
        };
        let angle = n(h, "angle", 80., -360., 360.)?.to_radians();
        let duration = n(h, "duration", 2., 0.2, 15.)?;
        let first = doc["accessors"].as_array().unwrap().len();
        let samples = 17;
        for channel in 0..2 {
            let offset = buf.len();
            for j in 0..samples {
                let t = j as f32 / (samples - 1) as f32;
                if channel == 0 {
                    buf.extend((t * duration).to_le_bytes())
                } else {
                    let phase = if h["continuous"] == true {
                        t
                    } else {
                        0.5 - 0.5 * (t * std::f32::consts::TAU).cos()
                    };
                    let (sin, cos) = (0.5 * angle * phase).sin_cos();
                    let mut q = [0., 0., 0., cos];
                    q[axis] = sin;
                    for v in q {
                        buf.extend(v.to_le_bytes())
                    }
                }
            }
            let views = doc["bufferViews"].as_array_mut().unwrap();
            let mut acc = json!({"bufferView":views.len(),"componentType":5126,"count":samples,"type":if channel==0{"SCALAR"}else{"VEC4"}});
            if channel == 0 {
                acc["min"] = json!([0]);
                acc["max"] = json!([duration]);
            }
            views.push(json!({"buffer":0,"byteOffset":offset,"byteLength":buf.len()-offset}));
            doc["accessors"].as_array_mut().unwrap().push(acc);
        }
        for node in target {
            doc["nodes"][node]["name"] = json!(format!("{}_{}", clean_name(h, "Pivot"), node));
            doc["nodes"][node]["translation"] = json!(pivot);
            channels
                .push(json!({"sampler":samplers.len(),"target":{"node":node,"path":"rotation"}}));
        }
        samplers.push(json!({"input":first,"output":first+1,"interpolation":"LINEAR"}));
    }
    doc["animations"] = json!([{"name":"Motion","samplers":samplers,"channels":channels}]);
    Ok(())
}
