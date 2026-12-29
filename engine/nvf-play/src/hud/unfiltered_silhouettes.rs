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
    if &record.header.sig != b"WEAP" { return None; }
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
    let alpha: Vec<u8> = rgba.chunks_exact(4).map(|p| p[3]).collect();
    if !alpha.contains(&0) || !alpha.iter().any(|&a| a > 0) { return None; }
    Some(Silhouette { width: w as usize, height: h as usize, alpha })
}

pub(super) fn load(data: &GameData, path: &str) -> Option<Silhouette> {
    decode(&data.read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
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
