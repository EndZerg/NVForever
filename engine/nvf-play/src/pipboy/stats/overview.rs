//! Native STATUS visual milestone: live-data panels and a stock paperdoll fallback.
//! The character illustration is static. Condition and other readouts use live game data.
use super::{Align, Ctx, Snapshot, Spot, StatsView, BOY_FACE, FACE, HEAD, LIMB_PIECES, LINE, TORSO};
use crate::interface::{at, pipboy_amber as amber};
use super::super::unfiltered::{glyph, Glyph};
use bevy::prelude::*;

const LEFT: Rect = Rect { min: Vec2::new(50.0, 50.0), max: Vec2::new(354.0, 552.0) };
const HEADER: Rect = Rect { min: Vec2::new(362.0, 50.0), max: Vec2::new(905.0, 118.0) };
const SPECIAL: Rect = Rect { min: Vec2::new(362.0, 126.0), max: Vec2::new(559.0, 376.0) };
const DERIVED: Rect = Rect { min: Vec2::new(362.0, 384.0), max: Vec2::new(559.0, 552.0) };
const CORE: Rect = Rect { min: Vec2::new(567.0, 126.0), max: Vec2::new(905.0, 300.0) };
const REP: Rect = Rect { min: Vec2::new(567.0, 308.0), max: Vec2::new(905.0, 552.0) };
const REP_ROWS: usize = 7;
const REP_PITCH: f32 = 26.0;
pub(super) const REP_SCROLL_STEP: f32 = REP_PITCH;
const REP_FIRST: f32 = 342.0;
const REP_FOOT: f32 = 526.0;
const FONT: usize = 3;
const NEEDS_TOP: f32 = 457.0;
const LIMB_CARD_HEIGHT: f32 = 54.0;

/// Give the art its own unobstructed column, independent of the clickable cards.
fn ranger_frame(hardcore: bool) -> Rect {
    Rect::new(58.0, 88.0, 236.0, if hardcore { 452.0 } else { 540.0 })
}

fn limb_cards(hardcore: bool) -> [Rect; 6] {
    let pitch = if hardcore { 60.0 } else { 73.0 };
    std::array::from_fn(|i| {
        let y = 88.0 + i as f32 * pitch;
        Rect::new(244.0, y, 346.0, y + LIMB_CARD_HEIGHT)
    })
}
const RANGER_PNG: &[u8] = include_bytes!("../../../assets/pipboy-ranger-condition.png");
const RANGER_TEXTURE: &str = "Interface\\Unfiltered\\RangerCondition.dds";

fn fraction(value: Option<(f64, f64)>) -> f32 {
    value.filter(|(v, m)| v.is_finite() && m.is_finite() && *m > 0.0)
        .map_or(0.0, |(v, m)| (v / m).clamp(0.0, 1.0) as f32)
}

fn panel(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, title: &str) {
    let line = amber(LINE);
    c.boxed(p, r, line, Some(amber(22.0).with_alpha(0.32)));
    if !title.is_empty() {
        c.line(p, r.min.x + 2.0, r.min.y + 2.0, r.width() - 4.0, 31.0, amber(55.0).with_alpha(0.32));
        let icon = match title {
            "CONDITION" => Glyph::Status, "S.P.E.C.I.A.L." => Glyph::Bars,
            "DERIVED STATS" => Glyph::Gear, "CORE STATS" => Glyph::Status,
            _ => Glyph::Faction,
        };
        glyph(p, c, icon, Vec2::new(r.min.x + 7.0, r.min.y + 6.0), 21.0, c.bright());
        c.compact_text(p, super::super::unfiltered::TITLE_FONT, title, Rect::new(r.min.x + 35.0, r.min.y + 2.0, r.max.x - 6.0, r.min.y + 31.0), Align::Left, c.bright());
        c.line(p, r.min.x + 2.0, r.min.y + 33.0, r.width() - 4.0, 1.0, line);
    }
}

fn bar(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, value: f32) {
    c.boxed(p, r, amber(LINE), None);
    if value > 0.0 {
        c.line(p, r.min.x + 2.0, r.min.y + 2.0, (r.width() - 4.0) * value, r.height() - 4.0, c.bright());
    }
}

fn segments(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, fraction: f32, count: usize) {
    let pitch = r.width() / count as f32;
    let units = fraction.clamp(0.0, 1.0) * count as f32;
    for i in 0..count {
        let x = r.min.x + i as f32 * pitch;
        let w = (pitch - 2.0).max(1.0);
        c.line(p, x, r.min.y, w, r.height(), amber(65.0).with_alpha(0.35));
        let filled = (units - i as f32).clamp(0.0, 1.0);
        if filled > 0.0 {
            c.line(p, x, r.min.y, w * filled, r.height(), c.bright());
        }
    }
}

fn row(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, name: &str, value: &str) {
    let right = r.max.x - 7.0;
    let value_width = (r.width() * 0.32).max(25.0);
    let value_left = right - value_width;
    let height = r.height().min(28.0);
    c.compact_text(p, FONT, name, Rect::new(r.min.x + 7.0, r.min.y, value_left - 5.0, r.min.y + height), Align::Left, c.bright());
    c.compact_text(p, FONT, value, Rect::new(value_left, r.min.y, right, r.min.y + height), Align::Right, c.bright());
}

fn meter(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, name: &str, value: Option<(f64, f64)>) {
    row(p, c, r, name, &super::figures(value));
    bar(p, c, Rect::new(r.min.x + 7.0, r.max.y - 14.0, r.max.x - 7.0, r.max.y - 2.0), fraction(value));
}

fn text_button(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, label: &str) {
    c.boxed(p, r, amber(LINE), Some(amber(50.0).with_alpha(0.25)));
    c.compact_text(p, FONT, label, Rect::new(r.min.x + 4.0, r.min.y + 2.0, r.max.x - 4.0, r.max.y - 2.0), Align::Centre, c.bright());
}

fn ranger_image() -> Result<Image, bevy::image::TextureError> {
    Image::from_buffer(
        RANGER_PNG,
        bevy::image::ImageType::Extension("png"),
        default(),
        true,
        bevy::image::ImageSampler::linear(),
        default(),
    )
}

fn ranger_rect(size: Vec2, hardcore: bool) -> Rect {
    let frame = ranger_frame(hardcore);
    let fit = size * (frame.width() / size.x).min(frame.height() / size.y);
    Rect::from_center_size(frame.center(), fit)
}

/// Stock Vault Boy's combined bounds relative to its head origin. Fit the
/// complete fallback into the same art column, rather than covering the cards.
fn fallback_layout(hardcore: bool) -> (Vec2, f32) {
    let frame = ranger_frame(hardcore);
    let size = Vec2::new(278.0, 284.0);
    let z = (frame.width() / size.x).min(frame.height() / size.y);
    let origin = frame.center() - Vec2::new(37.0, 142.0) * z;
    (origin, z)
}

fn fallback_anchors(hardcore: bool) -> [Vec2; 6] {
    let (head, z) = fallback_layout(hardcore);
    let torso = head + TORSO.0 * z;
    std::array::from_fn(|i| match i {
        0 => head + HEAD * (z / 2.0),
        1 => torso + TORSO.1 * (z / 2.0),
        _ => {
            let (place, size, _) = LIMB_PIECES[i - 2];
            torso + (place + size / 2.0) * z
        }
    })
}

fn paperdoll(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &Snapshot) -> Option<Rect> {
    if let Some(size) = c.picture_size(RANGER_TEXTURE).filter(|size| size.x > 0.0 && size.y > 0.0) {
        let r = ranger_rect(size, s.hardcore);
        if c.image(p, RANGER_TEXTURE, at(r.min.x, r.min.y, r.width(), r.height()), c.bright()).is_some() {
            return Some(r);
        }
    }
    if c.kit.ranger.is_none() {
        match ranger_image() {
            Ok(image) => c.kit.ranger = Some(c.images.add(image)),
            Err(error) => warn_once!("bundled Pip-Boy Ranger texture: {error}"),
        }
    }
    if let Some(handle) = &c.kit.ranger {
        if let Some(image) = c.images.get(handle) {
            let r = ranger_rect(Vec2::new(image.width() as f32, image.height() as f32), s.hardcore);
            p.spawn((
                at(r.min.x, r.min.y, r.width(), r.height()),
                ImageNode { color: c.bright(), image_mode: NodeImageMode::Stretch, ..ImageNode::new(handle.clone()) },
                Pickable::IGNORE,
            ));
            return Some(r);
        }
    }
    // A failed image decode still leaves the original stock condition display usable.
    let (head, z) = fallback_layout(s.hardcore);
    let size = HEAD * z;
    let path = super::boy_picture("head", s.game && s.limbs[0] <= 0.0);
    let zoom = z * c.picture_zoom(&path, 128.0);
    c.image_cut(p, &path, head.x, head.y, size.x, size.y, zoom, c.bright());
    let face_size = FACE.1 * z;
    let face_zoom = z * c.picture_zoom(BOY_FACE, 128.0);
    c.image_cut(p, BOY_FACE, head.x + FACE.0.x * z, head.y + (size.y - face_size.y) / 2.0 + FACE.0.y * z, face_size.x, face_size.y, face_zoom, c.bright());
    let torso = head + TORSO.0 * z;
    let path = super::boy_picture("torso", s.game && s.limbs[1] <= 0.0);
    let zoom = z * c.picture_zoom(&path, 128.0);
    c.image_cut(p, &path, torso.x, torso.y, TORSO.1.x * z, TORSO.1.y * z, zoom, c.bright());
    for (i, (place, size, name)) in LIMB_PIECES.iter().enumerate() {
        let path = super::boy_picture(name, s.game && s.limbs[i + 2] <= 0.0);
        let zoom = z * c.picture_zoom(&path, 128.0);
        c.image_cut(p, &path, torso.x + place.x * z, torso.y + place.y * z, size.x * z, size.y * z, zoom, c.bright());
    }
    None
}

fn condition(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &StatsView, s: &Snapshot) {
    panel(p, c, LEFT, "CONDITION");
    let ranger = paperdoll(p, c, s);
    // Anatomical left is the viewer's right. Keep native Limb indices for aid actions.
    let names = ["Head", "Torso", "Left Arm", "Right Arm", "Left Leg", "Right Leg"];
    let cards = limb_cards(s.hardcore);
    let fallback = fallback_anchors(s.hardcore);
    // These are normalized landmarks on the authored cutout, in native limb order.
    let ranger_points = [
        Vec2::new(0.61, 0.12), Vec2::new(0.55, 0.39), Vec2::new(0.83, 0.34),
        Vec2::new(0.16, 0.33), Vec2::new(0.71, 0.69), Vec2::new(0.34, 0.70),
    ];
    for (i, (name, r)) in names.into_iter().zip(cards).enumerate() {
        let anchor = ranger.map_or(fallback[i], |art| art.min + ranger_points[i] * art.size());
        // Route the vertical segment in the narrow corridor between the art and
        // cards. It never crosses another card's text or click target.
        let lane = 240.0;
        let edge_y = anchor.y.clamp(r.min.y + 4.0, r.max.y - 4.0);
        c.line(p, anchor.x, anchor.y, (lane - anchor.x).max(0.0), 1.0, amber(LINE));
        if (edge_y - anchor.y).abs() > 1.0 {
            c.line(p, lane, edge_y.min(anchor.y), 1.0, (edge_y - anchor.y).abs(), amber(LINE));
        }
        c.line(p, lane, edge_y, r.min.x - lane, 1.0, amber(LINE));
        let active = v.limb == Some(i) || v.hover == Some(Spot::Limb(i));
        c.boxed(p, r, if active { c.bright() } else { amber(LINE) }, Some(amber(10.0)));
        c.compact_text(p, FONT, name, Rect::new(r.min.x + 4.0, r.min.y + 2.0, r.max.x - 4.0, r.min.y + 25.0), Align::Centre, c.bright());
        let known = s.game && s.overview.limb_known[i];
        let value = if !known { "--".into() } else if s.limbs[i] <= 0.0 { "Crippled".into() } else { format!("{:.0}%", s.limbs[i] * 100.0) };
        c.compact_text(p, FONT, &value, Rect::new(r.min.x + 4.0, r.min.y + 25.0, r.max.x - 4.0, r.max.y - 11.0), Align::Centre, c.bright());
        segments(p, c, Rect::new(r.min.x + 5.0, r.max.y - 9.0, r.max.x - 5.0, r.max.y - 3.0), if known { fraction(Some((s.limbs[i], 1.0))) } else { 0.0 }, 8);
        super::spot(p, r, Spot::Limb(i));
    }
    if s.hardcore {
        // Native Hardcore counters increase with deprivation, as the stock 0..1000 meters do.
        for (i, name) in ["Water", "Food", "Sleep"].into_iter().enumerate() {
            let y = NEEDS_TOP + i as f32 * 30.0;
            let value = s.overview.need_known[i].then_some((s.needs[i], super::RAD_MAX));
            let text = super::figures(value);
            row(p, c, Rect::new(LEFT.min.x, y, LEFT.max.x, y + 22.0), name, &text);
            segments(p, c, Rect::new(LEFT.min.x + 8.0, y + 23.0, LEFT.max.x - 6.0, y + 28.0), fraction(value), 12);
        }
    }
}

#[derive(Component)]
struct RepStep(i32);

fn bounded_top(top: usize, by: i32, len: usize) -> usize {
    let next = if by < 0 { top.saturating_sub(by.unsigned_abs() as usize) } else { top.saturating_add(by as usize) };
    next.min(len.saturating_sub(REP_ROWS))
}

pub(super) fn reputation_contains(p: Vec2) -> bool { REP.contains(p) }

pub(super) fn scroll(v: &mut StatsView, by: i32, len: usize) {
    v.overview_top = bounded_top(v.overview_top, by, len);
}

fn rep_click(event: On<PointerClick>, step: Query<&RepStep>, view: Option<ResMut<StatsView>>, prepared: Res<super::Prepared>) {
    let (Ok(step), Some(mut view), Some(snap)) = (step.get(event.entity), view, prepared.snap.as_ref()) else { return };
    super::change(&mut view, |v| scroll(v, step.0, snap.overview.standings.len()));
}

fn reputation(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &mut StatsView, s: &Snapshot) {
    panel(p, c, REP, "FACTIONS - REPUTATION");
    let list = &s.overview.standings;
    v.overview_top = bounded_top(v.overview_top, 0, list.len());
    for (i, st) in list.iter().skip(v.overview_top).take(REP_ROWS).enumerate() {
        let y = REP_FIRST + i as f32 * REP_PITCH;
        // Larger scrollable rows, with separate real fame and infamy tiers.
        // Use the real REPU record's icon where installed, never a guessed faction emblem.
        if let Some(icon)=st.icon.as_deref() {
            c.image(p,icon,at(REP.min.x+6.0,y+1.0,21.0,21.0),c.bright());
        }
        // The approved reference uses inline reputation tracks. Keep two distinct
        // tracks instead of implying a fictional net fame/infamy score.
        c.compact_text(p, FONT, &st.name, Rect::new(REP.min.x+31.0,y,REP.min.x+157.0,y+23.0), Align::Left, c.bright());
        c.compact_text(p, FONT, &st.title, Rect::new(REP.min.x+241.0,y,REP.max.x-7.0,y+23.0), Align::Right, c.bright());
        if let Some((_, [fame, infamy])) = s.overview.rep_levels.iter().find(|(form, _)| *form == st.form) {
            let x = REP.min.x + 162.0;
            segments(p, c, Rect::new(x, y + 7.0, x + 34.0, y + 16.0), *fame as f32 / 3.0, 3);
            segments(p, c, Rect::new(x + 41.0, y + 7.0, x + 75.0, y + 16.0), *infamy as f32 / 3.0, 3);
        }
        c.line(p, REP.min.x+5.0, y+24.0, REP.width()-10.0, 1.0, amber(45.0).with_alpha(0.45));
    }
    if list.is_empty() {
        c.compact_text(p, FONT, "No reputation data", Rect::new(REP.min.x + 8.0, REP.min.y + 60.0, REP.max.x - 8.0, REP.min.y + 88.0), Align::Centre, amber(LINE));
    }
    if !list.is_empty() && list.len() <= REP_ROWS {
        c.compact_text(p, FONT, "Fame / Infamy (left / right)", Rect::new(REP.min.x + 8.0, REP_FOOT + 2.0, REP.max.x - 8.0, 550.0), Align::Left, c.bright());
    }
    if list.len() > REP_ROWS {
        for (label, by, x) in [("Prev", -1, REP.min.x + 6.0), ("Next", 1, REP.max.x - 76.0)] {
            let r = Rect::new(x, REP_FOOT + 2.0, x + 70.0, 550.0);
            text_button(p, c, r, label);
            p.spawn((at(r.min.x, r.min.y, r.width(), r.height()), RepStep(by), Pickable::default())).observe(rep_click);
        }
        let count = format!("Fame / Infamy  {}-{} / {}", v.overview_top + 1, (v.overview_top + REP_ROWS).min(list.len()), list.len());
        c.compact_text(p, FONT, &count, Rect::new(REP.min.x + 81.0, REP_FOOT + 2.0, REP.max.x - 81.0, 550.0), Align::Centre, c.bright());
    }
}

pub(super) fn draw(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &mut StatsView, s: &Snapshot) {
    v.set_status_pages(3);
    condition(p, c, v, s);
    panel(p, c, HEADER, "");
    glyph(p, c, Glyph::Terminal, Vec2::new(HEADER.min.x + 10.0, HEADER.min.y + 17.0), 35.0, c.bright());
    c.compact_text(p, FONT, &s.name, Rect::new(HEADER.min.x + 52.0, HEADER.min.y + 3.0, HEADER.min.x + 227.0, HEADER.min.y + 32.0), Align::Left, c.bright());
    let level = s.level.map_or("Level --".into(), |l| format!("Level {l}"));
    c.compact_text(p, FONT, &level, Rect::new(HEADER.min.x + 52.0, HEADER.min.y + 34.0, HEADER.min.x + 227.0, HEADER.max.y - 4.0), Align::Left, c.bright());
    let xp = Rect::new(HEADER.min.x + 234.0, HEADER.min.y + 5.0, HEADER.max.x - 5.0, HEADER.max.y - 5.0);
    let xp_label = format!("XP: {}", super::figures(s.xp));
    c.compact_text(p, FONT, &xp_label, Rect::new(xp.min.x+7.0,xp.min.y+2.0,xp.max.x-7.0,xp.min.y+28.0), Align::Right, c.bright());
    bar(p, c, Rect::new(xp.min.x + 7.0, xp.max.y - 19.0, xp.max.x - 7.0, xp.max.y - 4.0), fraction(s.overview.xp_progress.map(|v| (v, 1.0))));

    panel(p, c, SPECIAL, "S.P.E.C.I.A.L.");
    for (i, name) in ["Strength", "Perception", "Endurance", "Charisma", "Intelligence", "Agility", "Luck"].into_iter().enumerate() {
        let y = SPECIAL.min.y + 35.0 + i as f32 * 30.0;
        let code = fnv_game::actor_values::STRENGTH + i as u16;
        let value = s.special.iter().find(|r| r.key == super::model::RowKey::Av(code)).and_then(|r| r.value.as_deref()).unwrap_or("--");
        row(p, c, Rect::new(SPECIAL.min.x, y, SPECIAL.max.x, y + 29.0), name, value);
        if i < 6 { c.line(p,SPECIAL.min.x+7.0,y+28.0,SPECIAL.width()-14.0,1.0,amber(45.0).with_alpha(0.5)); }
    }
    panel(p, c, DERIVED, "DERIVED STATS");
    let speed = s.overview.speed.map_or("--".into(), |v| format!("{v:.0}%"));
    let dr = s.overview.dr.map_or("--".into(), |v| format!("{v:.0}%"));
    let dt = s.overview.dt.map_or("--".into(), |v| format!("{v:.1}"));
    for (i, (name, value, icon)) in [
        ("Carry Weight", super::figures(s.overview.carry), Glyph::Load),
        ("Move Speed", speed, Glyph::Move),
        ("Armor DT", dt, Glyph::Shield),
        ("Armor DR", dr, Glyph::Armour),
    ].into_iter().enumerate() {
        let y = DERIVED.min.y + 35.0 + i as f32 * 30.0;
        glyph(p, c, icon, Vec2::new(DERIVED.min.x + 8.0, y + 4.0), 16.0, c.bright());
        row(p, c, Rect::new(DERIVED.min.x + 22.0, y, DERIVED.max.x, y + 29.0), name, &value);
        if i < 3 { c.line(p,DERIVED.min.x+7.0,y+28.0,DERIVED.width()-14.0,1.0,amber(45.0).with_alpha(0.5)); }
    }
    panel(p, c, CORE, "CORE STATS");
    for (i, (name, value, icon)) in [("Health (HP)", s.hp, Glyph::Heart), ("Action Points (AP)", s.ap, Glyph::Bolt), ("Radiation (RAD)", s.overview.rad_known.then_some((s.rads, super::RAD_MAX)), Glyph::Radiation)].into_iter().enumerate() {
        let y = CORE.min.y + 35.0 + i as f32 * 45.0;
        glyph(p, c, icon, Vec2::new(CORE.min.x + 9.0, y + 7.0), 23.0, c.bright());
        meter(p, c, Rect::new(CORE.min.x + 36.0, y, CORE.max.x, y + 43.0), name, value);
    }
    reputation(p, c, v, s);

    // Keep every stock CND/RAD/EFF action and lower detail tab reachable.
    for (i, (name, spot)) in [
        ("RAD", Spot::Sub(1)), ("Effects", Spot::Sub(2)), ("Stimpak", Spot::Hint(0)),
        ("Doctor's Bag", Spot::Hint(1)), ("Switch Limb", Spot::Hint(super::SWITCH_LIMBS))
    ].into_iter().enumerate() {
        let x = 50.0 + i as f32 * 171.0;
        let r = Rect::new(x, 557.0, x + 165.0, 594.0);
        text_button(p, c, r, name);
        super::spot(p, r, spot);
    }
    c.line(p, 50.0, 601.0, 855.0, 1.0, amber(LINE));
    glyph(p, c, Glyph::Clock, Vec2::new(53.0, 609.0), 19.0, c.bright());
    glyph(p, c, Glyph::Terminal, Vec2::new(465.0, 608.0), 24.0, c.bright());
    c.compact_text(p, FONT, &s.overview.date_time, Rect::new(80.0, 604.0, 442.0, 632.0), Align::Left, c.bright());
    let place_width = (c.width(FONT, &s.overview.place) * (28.0 / c.line_height(FONT)).min(1.0)).min(346.0);
    let place_left = 905.0 - place_width;
    glyph(p, c, Glyph::Map, Vec2::new(place_left - 25.0, 609.0), 19.0, c.bright());
    c.compact_text(p, FONT, &s.overview.place, Rect::new(place_left, 604.0, 905.0, 632.0), Align::Right, c.bright());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unfiltered_pipboy_ranger_is_transparent_and_fits_the_condition_panel() {
        let image = ranger_image().expect("bundled Ranger sprite must decode");
        let size = Vec2::new(image.width() as f32, image.height() as f32);
        let pixels = image.data.expect("decoded sprite pixels");
        assert_eq!(size, Vec2::new(220.0, 560.0));
        assert!(pixels.iter().skip(3).step_by(4).any(|&a| a == 0));
        assert!(pixels.iter().skip(3).step_by(4).any(|&a| a >= 250));
        for hardcore in [false, true] {
            let fitted = ranger_rect(size, hardcore);
            assert!(LEFT.contains(fitted.min) && LEFT.contains(fitted.max));
            assert!((fitted.width() / fitted.height() - size.x / size.y).abs() < 0.001);
            assert!(fitted.height() > 338.0);
            assert!(fitted.max.x < limb_cards(hardcore)[0].min.x);
            if hardcore { assert!(fitted.max.y < NEEDS_TOP); }
        }
    }

    #[test]
    fn unfiltered_pipboy_condition_art_and_all_six_targets_fit() {
        for hardcore in [false, true] {
            let art = ranger_frame(hardcore);
            let cards = limb_cards(hardcore);
            assert!(LEFT.contains(art.min) && LEFT.contains(art.max));
            for r in cards {
                assert!(LEFT.contains(r.min) && LEFT.contains(r.max));
                assert!(r.min.x > art.max.x);
                assert!(r.width() >= 100.0 && r.height() >= 54.0);
                if hardcore { assert!(r.max.y < NEEDS_TOP); }
            }
            assert!(cards.windows(2).all(|pair| pair[0].max.y < pair[1].min.y));
            for anchor in fallback_anchors(hardcore) {
                assert!(art.contains(anchor));
            }
        }
        const { assert!(NEEDS_TOP + 2.0 * 30.0 + 28.0 < LEFT.max.y); }
    }

    #[test]
    fn unfiltered_pipboy_overview_bars_are_bounded_and_do_not_invent_values() {
        assert_eq!(fraction(None), 0.0);
        assert_eq!(fraction(Some((1.0, 0.0))), 0.0);
        assert_eq!(fraction(Some((f64::NAN, 1.0))), 0.0);
        assert_eq!(fraction(Some((2.0, 1.0))), 1.0);
        assert_eq!(fraction(Some((-1.0, 1.0))), 0.0);
        assert_eq!(fraction(Some((50.0, 100.0))), 0.5);
    }
    #[test]
    fn unfiltered_pipboy_overview_xp_is_level_relative() {
        assert_eq!(super::super::model::level_progress(750.0, 550.0, 1050.0), Some(0.4));
        assert_eq!(super::super::model::level_progress(550.0, 550.0, 1050.0), Some(0.0));
        assert_eq!(super::super::model::level_progress(1200.0, 550.0, 1050.0), Some(1.0));
        assert_eq!(super::super::model::level_progress(5.0, 5.0, 5.0), None);
    }
    #[test]
    fn unfiltered_pipboy_overview_reputation_can_reach_last_row() {
        assert_eq!(bounded_top(0, -1, 15), 0);
        assert_eq!(bounded_top(0, 50, 15), 8);
        assert_eq!(bounded_top(7, -1, 15), 6);
        assert_eq!(bounded_top(9, 0, 2), 0);
        assert!(REP_FIRST + (REP_ROWS - 1) as f32 * REP_PITCH + 25.0 <= REP_FOOT);
    }
    #[test]
    fn unfiltered_pipboy_overview_panels_fit_native_canvas_without_overlap() {
        let panels = [LEFT, HEADER, SPECIAL, DERIVED, CORE, REP];
        for (i, r) in panels.iter().enumerate() {
            assert!(r.min.x >= 50.0 && r.min.y >= 50.0);
            assert!(r.max.x <= 905.0 && r.max.y <= 552.0);
            for s in &panels[i + 1..] {
                assert!(r.max.x <= s.min.x || s.max.x <= r.min.x || r.max.y <= s.min.y || s.max.y <= r.min.y);
            }
        }
    }
}
