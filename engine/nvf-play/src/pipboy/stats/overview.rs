//! Native STATUS visual milestone: live-data panels and a stock paperdoll fallback.
//! No gameplay rules are implemented here. Final Ranger art and screenshot parity are separate.
use super::{Align, Ctx, Snapshot, Spot, StatsView, BOY_FACE, FACE, HEAD, LIMB_PIECES, LINE, TORSO};
use crate::interface::{at, pipboy_amber as amber};
use bevy::prelude::*;

const LEFT: Rect = Rect { min: Vec2::new(50.0, 50.0), max: Vec2::new(320.0, 552.0) };
const HEADER: Rect = Rect { min: Vec2::new(328.0, 50.0), max: Vec2::new(905.0, 118.0) };
const SPECIAL: Rect = Rect { min: Vec2::new(328.0, 126.0), max: Vec2::new(565.0, 376.0) };
const DERIVED: Rect = Rect { min: Vec2::new(328.0, 384.0), max: Vec2::new(565.0, 552.0) };
const CORE: Rect = Rect { min: Vec2::new(573.0, 126.0), max: Vec2::new(905.0, 300.0) };
const REP: Rect = Rect { min: Vec2::new(573.0, 308.0), max: Vec2::new(905.0, 552.0) };
const REP_ROWS: usize = 6;
const FONT: usize = 3;

fn fraction(value: Option<(f64, f64)>) -> f32 {
    value.filter(|(v, m)| v.is_finite() && m.is_finite() && *m > 0.0)
        .map_or(0.0, |(v, m)| (v / m).clamp(0.0, 1.0) as f32)
}

fn panel(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, title: &str) {
    let line = amber(LINE);
    c.boxed(p, r, line, Some(amber(22.0).with_alpha(0.32)));
    if !title.is_empty() {
        c.text(p, FONT, title, r.min.x + 8.0, r.min.y + 3.0, Align::Left, c.bright());
        c.line(p, r.min.x + 2.0, r.min.y + 29.0, r.width() - 4.0, 1.0, line);
    }
}

fn bar(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, value: f32) {
    c.boxed(p, r, amber(LINE), None);
    if value > 0.0 {
        c.line(p, r.min.x + 2.0, r.min.y + 2.0, (r.width() - 4.0) * value, r.height() - 4.0, c.bright());
    }
}

fn row(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, name: &str, value: &str) {
    let right = r.max.x - 7.0;
    let room = (r.width() - c.width(FONT, value) - 22.0).max(0.0);
    let name = super::fit_text_width(c, FONT, name, room);
    c.text(p, FONT, &name, r.min.x + 7.0, r.min.y, Align::Left, c.bright());
    c.text(p, FONT, value, right, r.min.y, Align::Right, c.bright());
}

fn meter(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, name: &str, value: Option<(f64, f64)>) {
    row(p, c, r, name, &super::figures(value));
    bar(p, c, Rect::new(r.min.x + 7.0, r.max.y - 13.0, r.max.x - 7.0, r.max.y - 2.0), fraction(value));
}

fn text_button(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, label: &str) {
    c.boxed(p, r, amber(LINE), Some(amber(50.0).with_alpha(0.25)));
    let label = super::fit_text_width(c, FONT, label, r.width() - 10.0);
    c.text(p, FONT, &label, r.min.x + r.width() / 2.0, r.min.y + 3.0, Align::Centre, c.bright());
}

fn paperdoll(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &Snapshot) {
    // Use the installed game's stock body textures until the approved independent Ranger artwork exists.
    let z = 0.77;
    let head = Vec2::new(152.0, 130.0);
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
}

fn condition(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &StatsView, s: &Snapshot) {
    panel(p, c, LEFT, "CONDITION");
    paperdoll(p, c, s);
    // Anatomical left is the viewer's right. Keep native Limb indices for aid actions.
    let cards = [
        ("Head", Rect::new(137.0, 82.0, 233.0, 127.0), Vec2::new(185.0, 143.0)),
        ("Torso", Rect::new(137.0, 334.0, 233.0, 379.0), Vec2::new(182.0, 246.0)),
        ("Left Arm", Rect::new(216.0, 179.0, 314.0, 224.0), Vec2::new(241.0, 212.0)),
        ("Right Arm", Rect::new(56.0, 179.0, 154.0, 224.0), Vec2::new(129.0, 212.0)),
        ("Left Leg", Rect::new(216.0, 387.0, 314.0, 432.0), Vec2::new(210.0, 319.0)),
        ("Right Leg", Rect::new(56.0, 387.0, 154.0, 432.0), Vec2::new(161.0, 319.0)),
    ];
    for (i, (name, r, anchor)) in cards.into_iter().enumerate() {
        let centre = r.center();
        let edge = if anchor.y < r.min.y { r.min.y } else { r.max.y };
        let y = anchor.y;
        let x = centre.x;
        c.line(p, x.min(anchor.x), y, (x - anchor.x).abs().max(1.0), 1.0, amber(LINE));
        c.line(p, x, y.min(edge), 1.0, (y - edge).abs().max(1.0), amber(LINE));
        let active = v.limb == Some(i) || v.hover == Some(Spot::Limb(i));
        c.boxed(p, r, if active { c.bright() } else { amber(LINE) }, Some(amber(10.0)));
        let name = super::fit_text_width(c, FONT, name, r.width() - 6.0);
        c.text(p, FONT, &name, centre.x, r.min.y + 1.0, Align::Centre, c.bright());
        let value = if !s.game { "--".into() } else if s.limbs[i] <= 0.0 { "Crippled".into() } else { format!("{:.0}%", s.limbs[i] * 100.0) };
        c.text(p, FONT, &value, centre.x, r.min.y + 21.0, Align::Centre, c.bright());
        super::spot(p, r, Spot::Limb(i));
    }
    if s.hardcore {
        // Raw game need counters, not invented percentages or reverse satiety meters.
        for (i, name) in ["Water (H2O)", "Food", "Sleep"].into_iter().enumerate() {
            let y = 449.0 + i as f32 * 30.0;
            row(p, c, Rect::new(LEFT.min.x, y, LEFT.max.x, y + 29.0), name, &super::model::whole(s.needs[i]));
        }
    }
}

#[derive(Component)]
struct RepStep(i32);

fn bounded_top(top: usize, by: i32, len: usize) -> usize {
    let next = if by < 0 { top.saturating_sub(by.unsigned_abs() as usize) } else { top.saturating_add(by as usize) };
    next.min(len.saturating_sub(REP_ROWS))
}

fn rep_click(event: On<PointerClick>, step: Query<&RepStep>, view: Option<ResMut<StatsView>>, prepared: Res<super::Prepared>) {
    let (Ok(step), Some(mut view), Some(snap)) = (step.get(event.entity), view, prepared.snap.as_ref()) else { return };
    super::change(&mut view, |v| v.overview_top = bounded_top(v.overview_top, step.0, snap.overview.standings.len()));
}

fn reputation(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &mut StatsView, s: &Snapshot) {
    panel(p, c, REP, "FACTIONS - REPUTATION");
    let list = &s.overview.standings;
    v.overview_top = bounded_top(v.overview_top, 0, list.len());
    for (i, st) in list.iter().skip(v.overview_top).take(REP_ROWS).enumerate() {
        let y = REP.min.y + 33.0 + i as f32 * 30.0;
        // The actual tier preserves the two-dimensional fame/infamy result. No fake linear bar.
        row(p, c, Rect::new(REP.min.x, y, REP.max.x, y + 29.0), &st.name, &st.title);
    }
    if list.is_empty() {
        c.text(p, FONT, "No reputation data", REP.center().x, REP.min.y + 65.0, Align::Centre, amber(LINE));
    }
    if list.len() > REP_ROWS {
        for (label, by, x) in [("Prev", -1, REP.min.x + 6.0), ("Next", 1, REP.max.x - 76.0)] {
            let r = Rect::new(x, 521.0, x + 70.0, 548.0);
            text_button(p, c, r, label);
            p.spawn((at(r.min.x, r.min.y, r.width(), r.height()), RepStep(by), Pickable::default())).observe(rep_click);
        }
        let count = format!("{}-{} / {}", v.overview_top + 1, (v.overview_top + REP_ROWS).min(list.len()), list.len());
        c.text(p, FONT, &count, REP.center().x, 523.0, Align::Centre, c.bright());
    }
}

pub(super) fn draw(p: &mut ChildSpawnerCommands, c: &mut Ctx, v: &mut StatsView, s: &Snapshot) {
    v.set_status_pages(3);
    condition(p, c, v, s);
    panel(p, c, HEADER, "");
    let name = super::fit_text_width(c, FONT, &s.name, 240.0);
    c.text(p, FONT, &name, HEADER.min.x + 8.0, HEADER.min.y + 4.0, Align::Left, c.bright());
    let level = s.level.map_or("Level --".into(), |l| format!("Level {l}"));
    c.text(p, FONT, &level, HEADER.min.x + 8.0, HEADER.min.y + 33.0, Align::Left, c.bright());
    let xp = Rect::new(HEADER.min.x + 245.0, HEADER.min.y + 5.0, HEADER.max.x - 5.0, HEADER.max.y - 5.0);
    meter(p, c, xp, "XP", s.xp);

    panel(p, c, SPECIAL, "S.P.E.C.I.A.L.");
    for (i, name) in ["Strength", "Perception", "Endurance", "Charisma", "Intelligence", "Agility", "Luck"].into_iter().enumerate() {
        let y = SPECIAL.min.y + 31.0 + i as f32 * 30.0;
        let code = fnv_game::actor_values::STRENGTH + i as u16;
        let value = s.special.iter().find(|r| r.key == super::model::RowKey::Av(code)).and_then(|r| r.value.as_deref()).unwrap_or("--");
        row(p, c, Rect::new(SPECIAL.min.x, y, SPECIAL.max.x, y + 29.0), name, value);
    }
    panel(p, c, DERIVED, "DERIVED STATS");
    let speed = s.overview.speed.map_or("--".into(), |v| format!("{v:.0}%"));
    let dr = s.overview.dr.map_or("--".into(), |v| format!("{v:.0}%"));
    let dt = s.overview.dt.map_or("--".into(), |v| format!("{v:.1}"));
    for (i, (name, value)) in [("Carry Weight", super::figures(s.overview.carry)), ("Move Speed", speed), ("Damage Threshold", dt), ("Damage Resistance", dr)].into_iter().enumerate() {
        let y = DERIVED.min.y + 33.0 + i as f32 * 30.0;
        row(p, c, Rect::new(DERIVED.min.x, y, DERIVED.max.x, y + 29.0), name, &value);
    }
    panel(p, c, CORE, "CORE STATS");
    for (i, (name, value)) in [("Health (HP)", s.hp), ("Action Points (AP)", s.ap), ("Radiation (RAD)", s.game.then_some((s.rads, super::RAD_MAX)))].into_iter().enumerate() {
        let y = CORE.min.y + 30.0 + i as f32 * 46.0;
        meter(p, c, Rect::new(CORE.min.x, y, CORE.max.x, y + 43.0), name, value);
    }
    reputation(p, c, v, s);

    // Keep every stock CND/RAD/EFF action and lower detail tab reachable.
    for (i, (name, spot)) in [
        ("RAD", Spot::Sub(1)), ("Effects", Spot::Sub(2)), ("Stimpak", Spot::Hint(0)),
        ("Doctor's Bag", Spot::Hint(1)), ("Switch Limb", Spot::Hint(super::SWITCH_LIMBS))
    ].into_iter().enumerate() {
        let x = 50.0 + i as f32 * 171.0;
        let r = Rect::new(x, 559.0, x + 165.0, 592.0);
        text_button(p, c, r, name);
        super::spot(p, r, spot);
    }
    c.line(p, 50.0, 601.0, 855.0, 1.0, amber(LINE));
    let when = super::fit_text_width(c, FONT, &s.overview.date_time, 400.0);
    let place = super::fit_text_width(c, FONT, &s.overview.place, 400.0);
    c.text(p, FONT, &when, 50.0, 607.0, Align::Left, c.bright());
    c.text(p, FONT, &place, 905.0, 607.0, Align::Right, c.bright());
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn unfiltered_pipboy_overview_reputation_can_reach_last_row() {
        assert_eq!(bounded_top(0, -1, 15), 0);
        assert_eq!(bounded_top(0, 50, 15), 9);
        assert_eq!(bounded_top(9, -1, 15), 8);
        assert_eq!(bounded_top(9, 0, 2), 0);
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
