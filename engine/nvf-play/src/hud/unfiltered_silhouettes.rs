//! Local, weapon-specific silhouette catalog. No game-derived or third-party assets bundled.
//! Stable key uses origin plugin + local FormID + winning plugin + actual attachment mask.
//! An absent/invalid asset is never substituted with another weapon's silhouette.
use super::unfiltered_perspective::Silhouette;
use fnv_sim::FormId;
use nvf_assets::GameData;
use std::fmt::Write as _;

fn plugin_segment(name: &str) -> String {
    let mut out = String::from("p-");
    for byte in name.bytes() {
        let byte = byte.to_ascii_lowercase();
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02x}");
        }
    }
    out
}

fn asset_path(origin: &str, local: u32, winner: &str, mods: u8) -> String {
    format!("textures\\interface\\unfiltered\\silhouettes\\{}\\{:06x}\\{}-{:02x}.dds",
        plugin_segment(origin), local & 0x00ff_ffff, plugin_segment(winner), mods)
}

pub(super) fn path(lo: &fnv_esm::LoadOrder<'_>, id: FormId, mods: u8) -> Option<String> {
    let origin = lo.plugins.get((id.0 >> 24) as usize)?;
    let (winner, record) = lo.winner(id.0)?;
    if &record.header.sig != b"WEAP" || record.header.flags & fnv_esm::raw::record_flags::DELETED != 0 { return None; }
    Some(asset_path(&origin.name, id.0, &winner.name, mods))
}

fn decode(bytes: &[u8]) -> Option<Silhouette> {
    if bytes.len() > 5 * 1024 * 1024 { return None; }
    let head = fnv_dds::DdsHeader::parse(bytes).ok()?;
    if !(1..=1024).contains(&head.width) || !(1..=1024).contains(&head.height) || head.is_cubemap() { return None; }
    let normalized = fnv_dds::normalize_dds(bytes).ok()?;
    let dds = fnv_dds::Dds::parse(&normalized).ok()?;
    let (w,h) = (dds.header.width, dds.header.height);
    let top = dds.levels.first()?.first()?;
    let rgba = fnv_dds::to_rgba8(dds.format, top)
        .or_else(|| fnv_dds::decode_blocks(dds.format, w, h, top))?;
    if rgba.len() != w as usize * h as usize * 4 { return None; }
    let alpha: Vec<u8> = rgba.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
    if !alpha.contains(&0) || !alpha.iter().any(|&a| a > 0) { return None; }
    Some(Silhouette { width: w as usize, height: h as usize, alpha })
}

pub(super) fn load(data: &GameData, path: &str) -> Option<Silhouette> {
    let bytes=data.read_at_most(path,5*1024*1024,5*1024*1024)?.ok()?;
    decode(&bytes)
}

// Generate a static side projection from local game geometry when a curated
// alpha mask does not exist. Never export meshes or write third-party assets.
// Reject unsupported attachment/scene states rather than claim they are accurate.
pub(super) fn model_mask(play: &crate::PlayData, data: &GameData, id: FormId, mods: u8) -> Option<Silhouette> {
    if mods & !7 != 0 { return None; }
    let weapon = fnv_actor::records::ActorForms::weapon_record(play.lo, play.schema, id)?;
    if !weapon.addons.is_empty() { return None; }
    let name = if mods == 0 { weapon.model_for(false, 0) } else { weapon.modded_model(false, mods) }?;
    let path = fnv_actor::resolve::mesh_path(name);
    let bytes = data.read_at_most(&path, 16*1024*1024, 16*1024*1024)?.ok()?;
    // The engine also guards its NIF decoder against broken third-party files.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        project_nif(&bytes, &data.schema, true)
    })).ok().flatten()
}

/// Shared unwarped picture for the crafting UI, from the exact same local
/// weapon assets as the HUD. White alpha is tinted by the caller's UI.
pub(crate) fn workbench_picture(play:&crate::PlayData,data:&GameData,id:FormId,mods:u8)->Option<bevy::prelude::Image> {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d,TextureDimension,TextureFormat};
    let (_,record)=play.lo.winner(id.0)?;
    if record.header.flags & fnv_esm::raw::record_flags::DELETED != 0 {return None;}
    let mask=if record.header.sig==*b"WEAP" {
        path(play.lo,id,mods).and_then(|p|load(data,&p)).or_else(||model_mask(play,data,id,mods))
    }else if mods==0 {
        // For nonweapons use the actual static inventory/ground model, never
        // a worn or skinned body mesh. Ambiguous male/female ground art falls
        // back to the authored item icon instead of guessing.
        use fnv_sim::extract::{decode,first,text};
        let decoded=decode(record,play.schema).ok()?;
        let get=|tag:&[u8;4]|first(&decoded,tag).and_then(text).filter(|s|!s.trim().is_empty());
        let name=match &record.header.sig {
            b"MISC"|b"AMMO"|b"IMOD"|b"ALCH"|b"BOOK"=>get(b"MODL"),
            b"ARMO"=>match (get(b"MOD2"),get(b"MOD4")){
                (Some(a),Some(b)) if a.eq_ignore_ascii_case(&b)=>Some(a),
                (Some(a),None)|(None,Some(a))=>Some(a),
                _=>None,
            },
            _=>None,
        }?;
        let path=fnv_actor::resolve::mesh_path(&name);
        let bytes=data.read_at_most(&path,16*1024*1024,16*1024*1024)?.ok()?;
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(||project_nif(&bytes,&data.schema,false))).ok().flatten()
    }else{None}?;
    if mask.width==0 || mask.height==0 || mask.width.checked_mul(mask.height)!=Some(mask.alpha.len()){return None;}
    let rgba:Vec<u8>=mask.alpha.into_iter().flat_map(|a|[255,255,255,a]).collect();
    Some(bevy::prelude::Image::new(Extent3d{width:mask.width as u32,height:mask.height as u32,depth_or_array_layers:1},
        TextureDimension::D2,rgba,TextureFormat::Rgba8UnormSrgb,RenderAssetUsages::default()))
}

fn transform_point(t: fnv_nif::scene::Transform, p: [f32;3]) -> [f32;3] {
    std::array::from_fn(|i| t.translation[i] + t.scale*(0..3).map(|j| t.rotation[i*3+j]*p[j]).sum::<f32>())
}

fn project_nif(bytes: &[u8], schema: &fnv_nif::Schema, weapon: bool) -> Option<Silhouette> {
    use fnv_nif::scene::{Decoded, scene_objects, mesh_data};
    let file = fnv_nif::file::NifFile::parse(bytes, Some(schema)).ok()?;
    if file.blocks.len() > 4096 { return None; }
    let decoded = Decoded::new(&file,bytes,schema);
    let objects = scene_objects(&file,&decoded);
    let by_block: std::collections::BTreeMap<_,_> = objects.iter().map(|o| (o.block,o)).collect();
    let mut triangles = Vec::new();
    let mut position_budget=400_000usize;
    for shape in objects.iter().filter(|o| !o.is_node) {
        let mut chain = Vec::new();
        let mut visited=std::collections::BTreeSet::new();
        let mut node = Some(shape.block);
        let mut hidden = false;
        while let Some(block) = node {
            if chain.len() >= 64 || !visited.insert(block) { return None; }
            let o = by_block.get(&block)?;
            let raw = decoded.blocks.get(block)?.as_ref().ok()?;
            let beam = weapon && o.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case("##LaserSightBeam"));
            if beam || raw.int("flags").unwrap_or(0) & 1 != 0 { hidden = true; break; }
            // These need runtime selection/animation, not a static mask.
            if o.type_name.contains("Switch") || o.type_name.contains("LOD") { return None; }
            chain.push(o.transform);
            node = o.parent;
        }
        if hidden { continue; }
        let raw = decoded.blocks.get(shape.block)?.as_ref().ok()?;
        if raw.block_ref("skin_instance").is_some_and(|r| r >= 0) { return None; }
        let mesh = mesh_data(decoded.get(raw.block_ref("data")?)?);
        if mesh.positions.len() > 200_000 || triangles.len().checked_add(mesh.triangles.len())? > 60_000 { return None; }
        position_budget=position_budget.checked_sub(mesh.positions.len())?;
        let positions: Vec<_> = mesh.positions.into_iter().map(|p| chain.iter().fold(p, |p,&t| transform_point(t,p))).collect();
        for [a,b,c] in mesh.triangles {
            let t = [*positions.get(a as usize)?,*positions.get(b as usize)?,*positions.get(c as usize)?];
            if t.iter().flatten().any(|v| !v.is_finite() || v.abs() > 1e6) { return None; }
            triangles.push(t);
        }
    }
    rasterize(&triangles, weapon)
}

fn rasterize(triangles: &[[[f32;3];3]], weapon: bool) -> Option<Silhouette> {
    const W: usize = 320;
    const H: usize = 128;
    if triangles.is_empty() || triangles.iter().flatten().flatten().any(|v|!v.is_finite() || v.abs()>1e6){return None;}
    let mut min = [f32::INFINITY;3];
    let mut max = [f32::NEG_INFINITY;3];
    for p in triangles.iter().flatten() {
        for i in 0..3 { min[i] = min[i].min(p[i]); max[i] = max[i].max(p[i]); }
    }
    let extent: [f32; 3] = std::array::from_fn(|axis| max[axis] - min[axis]);
    let (horizontal, vertical) = if weapon {
        // Weapon meshes can be authored with their up axis in Y. Project
        // their broad side, leaving the thinnest axis as depth.
        let mut axes = [0, 1, 2];
        axes.sort_by(|&a, &b| extent[b].total_cmp(&extent[a]));
        (axes[0], axes[1])
    } else {
        (usize::from(extent[1] > extent[0]), 2)
    };
    let dx = extent[horizontal];
    let dy = extent[vertical];
    if !dx.is_finite() || !dy.is_finite() || dx <= 1e-5 || dy <= 1e-5 { return None; }
    let scale = ((W-4) as f32/dx).min((H-4) as f32/dy);
    let project = |p:[f32;3]| [
        (W as f32-dx*scale)*0.5+(p[horizontal]-min[horizontal])*scale,
        (H as f32-dy*scale)*0.5+(max[vertical]-p[vertical])*scale,
    ];
    let edge = |a:[f32;2],b:[f32;2],p:[f32;2]| (b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0]);
    let mut alpha = vec![0;W*H];
    let mut budget = 20_000_000usize;
    for &tri in triangles {
        let [a,b,c] = tri.map(project);
        let area = edge(a,b,c);
        if !area.is_finite() || area.abs() < 1e-5 { continue; }
        let sign=area.signum();
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let x1 = a[0].max(b[0]).max(c[0]).ceil().min((W-1) as f32) as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let y1 = a[1].max(b[1]).max(c[1]).ceil().min((H-1) as f32) as usize;
        if x1<x0 || y1<y0 { continue; }
        budget = budget.checked_sub((x1-x0+1)*(y1-y0+1))?;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = [x as f32+0.5,y as f32+0.5];
                if edge(a,b,p)*sign >= 0.0 && edge(b,c,p)*sign >= 0.0 && edge(c,a,p)*sign >= 0.0 {
                    alpha[y*W+x] = 255;
                }
            }
        }
    }
    alpha.contains(&255).then_some(Silhouette { width:W,height:H,alpha })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_triangle_projection_is_not_a_bounding_box() {
        let mask = rasterize(&[[[0.0,0.0,0.0],[10.0,0.0,0.0],[0.0,0.0,3.0]]], true).unwrap();
        assert_eq!(mask.alpha.len(),mask.width*mask.height);
        let filled = mask.alpha.iter().filter(|&&a| a == 255).count();
        assert!(filled > 1000 && filled < mask.alpha.len()/2);
        assert!(rasterize(&[], true).is_none());
    }
    #[test]
    fn weapon_side_keeps_y_up_geometry() {
        let triangles = [[[0.0, 0.0, 0.0], [22.0, 12.0, 0.0], [1.0, 12.0, 4.0]]];
        let side = rasterize(&triangles, true).unwrap();
        let top = rasterize(&triangles, false).unwrap();
        let occupied_rows = |mask: Silhouette| {
            mask.alpha.chunks_exact(mask.width).filter(|row| row.contains(&255)).count()
        };
        assert!(occupied_rows(side) > occupied_rows(top));
    }

    #[test]
    fn invalid_and_degenerate_geometry_is_not_reported_as_exact_art() {
        let triangle=[[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,0.0,1.0]]];
        assert!(rasterize(&triangle,true).is_some());
        assert!(rasterize(&[[[f32::NAN,0.0,0.0],triangle[0][1],triangle[0][2]]],true).is_none());
        assert!(rasterize(&[[[0.0;3];3]],true).is_none());
        assert!(rasterize(&[[[1e9,0.0,0.0],triangle[0][1],triangle[0][2]]],true).is_none());
    }
    #[test]
    fn stable_paths_include_plugin_and_mod_identity() {
        assert_eq!(asset_path("FalloutNV.esm", 0x01001234, "Patch.esp", 3),
            "textures\\interface\\unfiltered\\silhouettes\\p-falloutnv.esm\\001234\\p-patch.esp-03.dds");
        assert_eq!(asset_path("FalloutNV.esm", 0x01001234, "Patch.esp", 3),
            asset_path("falloutnv.ESM", 0x09001234, "patch.ESP", 3));
        assert_ne!(asset_path("A.esp", 0x1234, "A.esp", 0), asset_path("B.esp", 0x1234, "B.esp", 0));
        assert_ne!(asset_path("A.esp", 0x1234, "A.esp", 0), asset_path("A.esp", 0x1234, "A.esp", 1));
        assert!(!plugin_segment("../x\\y").contains('/'));
        assert!(decode(b"not DDS").is_none());
    }
}
