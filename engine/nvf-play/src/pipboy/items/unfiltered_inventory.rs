//! Native inventory visual pass. No independent item list, transactions or synthetic stats.
use super::{Align, Ctx, Info, Row, MenuModel, Side, Page, PipBoy, Hint, ROW_H, LIST, RowButton, on_row_over, on_touch_row_press, on_row_click};
use crate::interface::{at, pipboy_amber as amber};
use bevy::prelude::*;

const RAIL: Rect = Rect { min: Vec2::new(50.0, 50.0), max: Vec2::new(200.0, 595.0) };
const TABLE: Rect = Rect { min: Vec2::new(208.0, 50.0), max: Vec2::new(620.0, 595.0) };
const DETAIL: Rect = Rect { min: Vec2::new(628.0, 50.0), max: Vec2::new(905.0, 595.0) };
const TOP: f32 = 120.0;
const FONT: usize = 3;

fn label(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &str, r: Rect, align: Align, color: Color) {
    c.compact_text(p, FONT, s, r, align, color);
}

fn panel(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, title: &str) {
    c.boxed(p, r, amber(160.0), Some(amber(22.0).with_alpha(0.32)));
    c.line(p, r.min.x + 2.0, r.min.y + 2.0, r.width() - 4.0, 29.0, amber(55.0).with_alpha(0.32));
    label(p, c, title, Rect::new(r.min.x + 8.0, r.min.y + 3.0, r.max.x - 8.0, r.min.y + 30.0), Align::Left, c.bright());
}

#[derive(Component)]
struct CategoryTab(usize);

#[allow(clippy::too_many_arguments)]
fn category_click(
    event: On<PointerClick>, tabs: Query<&CategoryTab>, pip: Res<PipBoy>,
    active: Res<crate::menu::ActiveMenu>, taken: Res<super::super::KeysTaken>,
    repair: Res<super::super::repair::PipRepair>, mods: Res<super::super::item_mod::PipItemMod>,
    mut out: MessageWriter<super::super::PipBoyInput>,
) {
    if event.button != PointerButton::Primary || !pip.open() || pip.page != Page::Items
        || pip.live || taken.taken() || repair.is_open() || mods.is_open()
        || !active.0.as_ref().is_some_and(|m| m.mode == super::Mode::Inventory && m.quantity.is_none()) {
        return;
    }
    if let Some(tab) = tabs.get(event.entity).ok().filter(|tab| tab.0 != pip.tab()) {
        out.write(super::super::PipBoyInput::Tab(tab.0));
    }
}

fn category_rail(p: &mut ChildSpawnerCommands, c: &mut Ctx, tab: usize) {
    panel(p, c, RAIL, "CATEGORIES");
    for (i, title) in ["Weapons", "Apparel", "Aid", "Misc", "Ammo"].into_iter().enumerate() {
        let y = 90.0 + i as f32 * 46.0;
        let r = Rect::new(56.0, y, 194.0, y + 40.0);
        if i == tab {
            c.boxed(p, r, c.bright(), Some(amber(65.0).with_alpha(0.45)));
        }
        label(p, c, title, Rect::new(r.min.x + 8.0, r.min.y + 3.0, r.max.x - 5.0, r.max.y - 3.0), Align::Left, if i == tab { c.bright() } else { amber(180.0) });
        p.spawn((at(r.min.x, r.min.y, r.width(), r.height()), CategoryTab(i), Pickable::default())).observe(category_click);
    }
}

fn cell(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &str, x: f32, end: f32, y: f32, color: Color) {
    label(p, c, s, Rect::new(x, y, end, y + 23.0), Align::Right, color);
}

fn base_weight(r: &Row) -> String {
    if r.folder.is_some() { return "--".into(); }
    r.weight.filter(|v| v.is_finite() && *v >= 0.0).map_or("--".into(), |v| format!("{v:.1}"))
}

fn base_value(r: &Row) -> String {
    if r.folder.is_some() { return "--".into(); }
    r.value.map_or("--".into(), |v| v.to_string())
}

fn table(p: &mut ChildSpawnerCommands, c: &mut Ctx, m: &MenuModel, first: usize, tab: usize) {
    panel(p, c, TABLE, "INVENTORY");
    let rows = &m.list(Side::Player).rows;
    let bright = c.bright();
    label(p, c, "ITEM", Rect::new(236.0, 87.0, 425.0, 111.0), Align::Left, bright);
    for (s,x,end) in [("WGT", 430.0, 484.0), ("VAL", 490.0, 550.0), ("QTY", 557.0, 609.0)] {
        cell(p,c,s,x,end,87.0,bright);
    }
    let mut fit = 0;
    for (i, r) in rows.iter().enumerate().skip(first) {
        let y = TOP + fit as f32 * ROW_H;
        if y + ROW_H > TOP + LIST.height() { break; }
        fit += 1;
        let ink = if r.dim { bright.with_alpha(bright.alpha() * 0.5) } else { bright };
        if i == m.selected[Side::Player as usize] {
            c.boxed(p, Rect::new(228.0, y, 614.0, y + ROW_H - 2.0), bright, Some(amber(50.0).with_alpha(0.35)));
        } else {
            c.line(p, 228.0, y + ROW_H - 2.0, 386.0, 1.0, amber(55.0));
        }
        if r.equipped || r.loaded { c.line(p, 232.0, y + 9.0, 4.0, 30.0, ink); }
        if let Some(icon) = r.ysi.as_ref().and_then(|d| d.icon.as_deref()).or(r.icon.as_deref()) {
            c.image(p, icon, at(240.0, y + 9.0, 29.0, 29.0), ink);
        }
        label(p,c,&r.name,Rect::new(274.0,y+3.0,425.0,y+46.0),Align::Left,ink);
        cell(p,c,&base_weight(r),430.0,484.0,y+12.0,ink);
        cell(p,c,&base_value(r),490.0,550.0,y+12.0,ink);
        let qty = if r.folder.is_some() { "--".into() } else { r.count.to_string() };
        cell(p,c,&qty,557.0,609.0,y+12.0,ink);
        // Keep the exact native row index, touch capture, hover and selection observers.
        p.spawn((at(228.0, y, 386.0, ROW_H), RowButton(i), Pickable::default())).observe(on_row_over).observe(on_touch_row_press).observe(on_row_click);
    }
    if let Some((from, part)) = super::scroll_part(first, fit, rows.len()) {
        let x = 209.0;
        let height = LIST.height();
        p.spawn((at(x,TOP,18.0,height), Pickable::IGNORE)).with_children(|b| {
            let (mt,mh) = super::super::data::bar_marker(height,from,part);
            let (tt,tb) = super::super::data::bar_track(height);
            // Stock arrow textures are 32 units wide; draw them within the 18-unit
            // compact hit area instead of overlapping the item-row pick targets.
            let ah = tt - 4.0;
            let ink = amber(160.0);
            c.image(b, "Interface\\Shared\\scrollbar\\arrow_up.dds", at(0.0,0.0,18.0,ah), ink);
            c.image(b, "Interface\\Shared\\scrollbar\\arrow_down.dds", at(0.0,height-ah,18.0,ah), ink);
            c.line(b,8.0,mt,2.0,mh.min(tb-mt).max(0.0),ink);
            super::super::scrollbar::hits(b,Page::Items,tab,Rect::new(0.0,0.0,18.0,height),
                Rect::new(0.0,tt,18.0,tb), Rect::new(0.0,mt,18.0,(mt+mh).min(tb)), Vec2::new(x,TOP));
        });
    }
    if rows.is_empty() {
        label(p,c,"No items",Rect::new(230.0,155.0,610.0,185.0),Align::Centre,bright);
    }
}

fn detail_line(p: &mut ChildSpawnerCommands, c: &mut Ctx, y: f32, name: &str, value: &str) {
    label(p,c,name,Rect::new(637.0,y,750.0,y+23.0),Align::Left,amber(175.0));
    label(p,c,value,Rect::new(755.0,y,896.0,y+23.0),Align::Right,c.bright());
}

fn preview(p: &mut ChildSpawnerCommands,c: &mut Ctx,r: Option<&Row>,i: Option<&Info>,description: &str) {
    panel(p,c,DETAIL,"SELECTED ITEM");
    let (Some(r),Some(i))=(r,i) else { return; };
    label(p,c,&r.name,Rect::new(637.0,87.0,896.0,119.0),Align::Left,c.bright());
    // Preserve the item's real icon and its aspect ratio.
    let picture = r.icon.as_deref().and_then(|icon| {
        c.picture_size(icon).filter(|s| s.x > 0.0 && s.y > 0.0).map(|size| (icon, size))
    });
    if let Some((icon,size))=picture {
        let scale=(234.0/size.x).min(135.0/size.y);
        let size=size*scale;
        c.image(p,icon,at(DETAIL.center().x-size.x/2.0,123.0+(135.0-size.y)/2.0,size.x,size.y),c.bright());
    }
    let mut y=267.0;
    if let Some((_,title,value))=&i.first { detail_line(p,c,y,title,value); y+=25.0; }
    if let Some(dps)=&i.dps { detail_line(p,c,y,"DPS",dps); y+=25.0; }
    for (title,value) in [("Weight",i.weight.as_deref()),("Value",i.value.as_deref()),("Ammo / Class",i.beside.as_deref())] {
        if let Some(value)=value { detail_line(p,c,y,title,value); y+=25.0; }
    }
    if let Some(v)=i.condition.filter(|v| v.is_finite()) {
        let value=v.clamp(0.0,1.0);
        detail_line(p,c,y,"Condition",&format!("{:.0}%",value*100.0));
        c.line(p,637.0,y+24.0,259.0,6.0,amber(60.0));
        if value>0.0 { c.line(p,637.0,y+24.0,259.0*value,6.0,c.bright()); }
        y+=34.0;
    }
    if let Some(req)=i.strength { detail_line(p,c,y,"Strength req.",&req.to_string()); y+=25.0; }
    if let Some(req)=i.skill_req { detail_line(p,c,y,"Skill req.",&req.to_string()); y+=25.0; }
    if let Some(effects)=i.effects.as_deref() {
        label(p,c,effects,Rect::new(637.0,y,896.0,y+25.0),Align::Left,c.bright());
        y+=27.0;
    }
    if !description.trim().is_empty() && y+23.0<=DETAIL.max.y-5.0 {
        // Show only a bounded preview, not fabricated description text.
        let mut words=description.split_whitespace().peekable();
        while y+23.0<=DETAIL.max.y-5.0 && words.peek().is_some() {
            let mut line=String::new();
            while let Some(word)=words.peek() {
                if !line.is_empty() && line.chars().count()+1+word.chars().count()>38 { break; }
                if !line.is_empty() { line.push(' '); }
                line.push_str(words.next().unwrap_or_default());
            }
            if y+46.0>DETAIL.max.y-5.0 && words.peek().is_some() { line.push_str("..."); }
            label(p,c,&line,Rect::new(637.0,y,896.0,y+23.0),Align::Left,amber(180.0));
            y+=23.0;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut ChildSpawnerCommands,c: &mut Ctx,m: &MenuModel,first: usize,tab: usize,r: Option<&Row>,i: Option<&Info>,description: &str,caps: i32,hints: &[Hint]) {
    category_rail(p,c,tab);
    table(p,c,m,first,tab);
    preview(p,c,r,i,description);
    let footer=format!("Weight {}   Caps {caps}",super::wg_text(m));
    label(p,c,&footer,Rect::new(50.0,599.0,360.0,629.0),Align::Left,c.bright());
    let width=540.0/hints.len().max(1) as f32;
    for (n,hint) in hints.iter().enumerate() {
        let x=365.0+n as f32*width;
        label(p,c,&hint.text(),Rect::new(x+3.0,599.0,x+width-3.0,629.0),Align::Centre,hint.color(c.kit.text()));
    }
    // WGT/VAL columns are per-record unit figures; selected item's native card applies
    // the game's counted-weight and single/stack tweaks. Do not equate the two.
    label(p,c,"Table: unit record values",Rect::new(57.0,530.0,193.0,574.0),Align::Left,amber(170.0));
}

#[cfg(test)]
#[test]
fn unfiltered_inventory_panels_and_rows_fit() {
    let panels=[RAIL,TABLE,DETAIL];
    assert!(panels.windows(2).all(|p| p[0].max.x<p[1].min.x));
    assert!(TOP+LIST.height()<=TABLE.max.y);
    assert_eq!((LIST.height()/ROW_H).floor() as usize,9);
    assert!(DETAIL.max.x<=super::super::frame::MAIN.max.x);
}
