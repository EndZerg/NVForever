//! Native inventory visual pass. No independent item list, transactions or synthetic stats.
use super::{Align, Ctx, Info, Row, MenuModel, Side, Page, PipBoy, Hint, RowButton, on_row_over, on_touch_row_press, on_row_click};
use crate::interface::{at, pipboy_amber as amber};
use crate::menu::model::{NativeColumn, NativeFilter, RowKey};
use bevy::prelude::*;

const RAIL: Rect = Rect { min: Vec2::new(50.0, 50.0), max: Vec2::new(200.0, 595.0) };
const TABLE: Rect = Rect { min: Vec2::new(208.0, 50.0), max: Vec2::new(620.0, 595.0) };
const DETAIL: Rect = Rect { min: Vec2::new(628.0, 50.0), max: Vec2::new(905.0, 595.0) };
const TOP: f32 = 132.0;
pub(super) const ROW_HEIGHT: f32 = 57.0;
pub(super) const LIST_HEIGHT: f32 = 456.0;
const DETAIL_PITCH: f32 = 29.0;
const TEXT_PITCH: f32 = 25.0;
const ART_TOP: f32 = 147.0;
const FONT: usize = 3;

fn prefs_path(settings: Option<&crate::settings::SettingsFile>) -> Option<std::path::PathBuf> {
    Some(settings?.0.as_ref()?.with_file_name("unfiltered-pipboy-inventory.ini"))
}
pub(super) fn read_preferences(settings: Option<&crate::settings::SettingsFile>) -> String {
    prefs_path(settings).and_then(|path|std::fs::read_to_string(path).ok()).unwrap_or_default()
}
fn save_preferences(settings: Option<&crate::settings::SettingsFile>,model:&MenuModel) {
    if let Some(path)=prefs_path(settings) {
        if let Err(e)=std::fs::write(path,model.native_preferences()) { warn!("unfiltered inventory preferences: {e}"); }
    }
}

fn label(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &str, r: Rect, align: Align, color: Color) {
    c.compact_text(p, FONT, s, r, align, color);
}

fn panel(p: &mut ChildSpawnerCommands, c: &mut Ctx, r: Rect, title: &str) {
    c.boxed(p, r, amber(160.0), Some(amber(22.0).with_alpha(0.32)));
    c.line(p, r.min.x + 2.0, r.min.y + 2.0, r.width() - 4.0, 33.0, amber(55.0).with_alpha(0.32));
    if !title.is_empty() {
        label(p, c, title, Rect::new(r.min.x + 8.0, r.min.y + 3.0, r.max.x - 8.0, r.min.y + 34.0), Align::Left, c.bright());
    }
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

#[derive(Component)]
struct SortHeader(NativeColumn);
fn sort_click(event: On<PointerClick>, headers: Query<&SortHeader>, mut active: ResMut<crate::menu::ActiveMenu>, pip: Res<PipBoy>, hold: Res<super::HotkeyHold>, settings: Option<Res<crate::settings::SettingsFile>>, taken: Res<super::super::KeysTaken>) {
    if event.button!=PointerButton::Primary || !pip.open() || pip.page!=Page::Items || pip.live || hold.slot.is_some() || taken.taken() { return; }
    if let (Ok(header),Some(model))=(headers.get(event.entity),active.0.as_mut().filter(|m|m.mode==super::Mode::Inventory && m.quantity.is_none())) {
        model.set_native_order(header.0);
        save_preferences(settings.as_deref(),model);
    }
}

#[derive(Component)]
struct FilterButton(NativeFilter);
#[allow(clippy::too_many_arguments)]
fn filter_click(event: On<PointerClick>, buttons: Query<&FilterButton>, mut active: ResMut<crate::menu::ActiveMenu>, mut sim: ResMut<crate::sim::SimState>, mut script: Option<ResMut<crate::script::ScriptState>>, pip: Res<PipBoy>, hold: Res<super::HotkeyHold>, settings: Option<Res<crate::settings::SettingsFile>>, taken: Res<super::super::KeysTaken>) {
    if event.button!=PointerButton::Primary || !pip.open() || pip.page!=Page::Items || pip.live || hold.slot.is_some() || taken.taken() { return; }
    let (Ok(button),Some(model))=(buttons.get(event.entity),active.0.as_mut().filter(|m|m.mode==super::Mode::Inventory && m.quantity.is_none())) else { return; };
    if let Some(rt)=script.as_ref().and_then(|s|s.rt.as_ref()) { model.set_native_aid_types(&rt.game); }
    match model.set_native_filter(&mut sim.world,button.0) {
        Ok(true)=>{
            if let Some(rt)=script.as_mut().and_then(|s| s.bypass_change_detection().rt.as_mut()) {
                crate::menu::sync_ysi_model(model, &mut rt.game);
            }
            save_preferences(settings.as_deref(),model);
        },
        Ok(false)=>(),
        Err(e)=>warn!("unfiltered inventory filter: {e}"),
    }
}

fn category_rect(i: usize) -> Rect {
    let y = 88.0 + i as f32 * 47.0;
    Rect::new(56.0, y, 194.0, y + 44.0)
}

fn filter_rect(i: usize) -> Rect {
    let y = 354.0 + i as f32 * 29.0;
    Rect::new(56.0, y, 194.0, y + 27.0)
}

fn category_rail(p: &mut ChildSpawnerCommands, c: &mut Ctx, tab: usize, m: &MenuModel) {
    panel(p, c, RAIL, "CATEGORIES");
    for (i, title) in ["Weapons", "Apparel", "Aid", "Misc", "Ammo"].into_iter().enumerate() {
        let r = category_rect(i);
        if i == tab {
            c.boxed(p, r, c.bright(), Some(amber(65.0).with_alpha(0.45)));
        }
        label(p, c, title, Rect::new(r.min.x + 8.0, r.min.y + 3.0, r.max.x - 5.0, r.max.y - 3.0), Align::Left, if i == tab { c.bright() } else { amber(180.0) });
        p.spawn((at(r.min.x, r.min.y, r.width(), r.height()), CategoryTab(i), Pickable::default())).observe(category_click);
    }
    let filters = super::TABS.get(tab).map_or(&[] as &[_], |&category| NativeFilter::for_category(category));
    if !filters.is_empty() {
        label(p,c,"FILTER",Rect::new(58.0,324.0,192.0,350.0),Align::Left,c.bright());
        for (i,&filter) in filters.iter().enumerate() {
            let r=filter_rect(i);
            if m.native_filter()==filter { c.boxed(p,r,c.bright(),Some(amber(65.0).with_alpha(0.35))); }
            label(p,c,filter.label(),Rect::new(60.0,r.min.y+2.0,190.0,r.max.y-2.0),Align::Left,c.bright());
            p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),FilterButton(filter),Pickable::default())).observe(filter_click);
        }
    }
}

fn cell(p: &mut ChildSpawnerCommands, c: &mut Ctx, s: &str, x: f32, end: f32, y: f32, color: Color) {
    label(p, c, s, Rect::new(x + 2.0, y, end - 3.0, y + 29.0), Align::Right, color);
}

fn base_weight(r: &Row) -> String {
    if r.folder.is_some() { return "--".into(); }
    r.weight.filter(|v| v.is_finite() && *v >= 0.0).map_or("--".into(), |v| format!("{v:.1}"))
}

fn base_value(r: &Row) -> String {
    if r.folder.is_some() { return "--".into(); }
    r.value.map_or("--".into(), |v| v.to_string())
}

fn table(p: &mut ChildSpawnerCommands, c: &mut Ctx, m: &MenuModel, first: usize, tab: usize, focused: bool) {
    panel(p, c, TABLE, "");
    let rows = &m.list(Side::Player).rows;
    let bright = c.bright();
    let query=if m.search_text().is_empty() && !focused { "Ctrl+F: Search".to_string() } else { format!("Search: {}{}",m.search_text(),if focused {"_"} else {""}) };
    c.boxed(p,Rect::new(216.0,53.0,613.0,92.0),if focused { bright } else { amber(110.0) },Some(amber(12.0)));
    label(p,c,&query,Rect::new(224.0,57.0,607.0,88.0),Align::Left,bright);
    let columns = if tab==0 {
        [("ITEM",NativeColumn::Name,234.0,400.0),("WGT",NativeColumn::Weight,404.0,440.0),("VAL",NativeColumn::Value,444.0,488.0),("DMG",NativeColumn::Damage,492.0,528.0),("CND",NativeColumn::Condition,532.0,573.0),("DPS",NativeColumn::Dps,577.0,614.0)]
    } else {
        [("ITEM",NativeColumn::Name,234.0,400.0),("WGT",NativeColumn::Weight,404.0,440.0),("VAL",NativeColumn::Value,444.0,488.0),("QTY",NativeColumn::Quantity,492.0,528.0),("CND",NativeColumn::Condition,532.0,573.0),("V/W",NativeColumn::ValueWeight,577.0,614.0)]
    };
    for (s,column,x,end) in columns {
        let title=if let Some((_,desc))=m.native_order().filter(|(col,_)| *col==column) { format!("{s}{}",if desc {"-"} else {"+"}) } else { s.to_string() };
        label(p,c,&title,Rect::new(x,98.0,end,128.0),if column==NativeColumn::Name { Align::Left } else { Align::Right },bright);
        p.spawn((at(x,96.0,end-x,34.0),SortHeader(column),Pickable::default())).observe(sort_click);
    }
    for &(_, _, x, _) in &columns[1..] {
        c.line(p, x - 2.0, 96.0, 1.0, TOP + LIST_HEIGHT - 96.0, amber(55.0).with_alpha(0.65));
    }
    let mut fit = 0;
    for (i, r) in rows.iter().enumerate().skip(first) {
        let y = TOP + fit as f32 * ROW_HEIGHT;
        if y + ROW_HEIGHT > TOP + LIST_HEIGHT { break; }
        fit += 1;
        let ink = if r.dim { bright.with_alpha(bright.alpha() * 0.5) } else { bright };
        if i == m.selected[Side::Player as usize] {
            c.boxed(p, Rect::new(234.0, y, 614.0, y + ROW_HEIGHT - 2.0), bright, Some(amber(50.0).with_alpha(0.35)));
        } else {
            c.line(p, 234.0, y + ROW_HEIGHT - 2.0, 380.0, 1.0, amber(55.0));
        }
        if r.equipped || r.loaded { c.line(p, 236.0, y + 8.0, 3.0, 40.0, ink); }
        if let Some(icon) = r.ysi.as_ref().and_then(|d| d.icon.as_deref()).or(r.icon.as_deref()) {
            c.image(p, icon, at(242.0, y + 11.0, 32.0, 32.0), ink);
        }
        label(p,c,&r.name,Rect::new(278.0,y+4.0,400.0,y+51.0),Align::Left,ink);
        cell(p,c,&base_weight(r),404.0,440.0,y+14.0,ink);
        cell(p,c,&base_value(r),444.0,488.0,y+14.0,ink);
        let qty = if r.folder.is_some() { "--".into() } else { r.count.to_string() };
        let figures=m.native_weapon_figures(r);
        let fourth=if tab==0 { figures.map_or("--".into(),|v|format!("{:.0}",v.0)) } else { qty };
        cell(p,c,&fourth,492.0,528.0,y+14.0,ink);
        let condition=r.condition.filter(|v| v.is_finite()).map_or("--".into(),|v|format!("{:.0}%",v*100.0));
        cell(p,c,&condition,532.0,573.0,y+14.0,ink);
        let ratio=r.value.zip(r.weight).filter(|(_,w)| w.is_finite() && *w>0.0).map_or("--".into(),|(v,w)|format!("{:.1}",f64::from(v)/f64::from(w)));
        let last=if tab==0 { figures.map_or("--".into(),|v|format!("{:.0}",v.1)) } else { ratio };
        cell(p,c,&last,577.0,614.0,y+14.0,ink);
        // Keep the exact native row index, touch capture, hover and selection observers.
        if let Some(key)=RowKey::at(rows,i) {
            p.spawn((at(234.0, y, 380.0, ROW_HEIGHT), RowButton(i), super::NativeRowKey(key), Pickable::default())).observe(on_row_over).observe(on_touch_row_press).observe(on_row_click);
        }
    }
    if let Some((from, part)) = super::scroll_part(first, fit, rows.len()) {
        let x = 210.0;
        let height = LIST_HEIGHT;
        p.spawn((at(x,TOP,22.0,height), Pickable::IGNORE)).with_children(|b| {
            let (mt,mh) = super::super::data::bar_marker(height,from,part);
            let (tt,tb) = super::super::data::bar_track(height);
            // Stock arrow textures are 32 units wide; draw them within the 22-unit
            // compact hit area instead of overlapping the item-row pick targets.
            let ah = tt - 4.0;
            let ink = amber(160.0);
            c.image(b, "Interface\\Shared\\scrollbar\\arrow_up.dds", at(0.0,0.0,22.0,ah), ink);
            c.image(b, "Interface\\Shared\\scrollbar\\arrow_down.dds", at(0.0,height-ah,22.0,ah), ink);
            c.line(b,10.0,mt,2.0,mh.min(tb-mt).max(0.0),ink);
            super::super::scrollbar::hits(b,Page::Items,tab,Rect::new(0.0,0.0,22.0,height),
                Rect::new(0.0,tt,22.0,tb), Rect::new(0.0,mt,22.0,(mt+mh).min(tb)), Vec2::new(x,TOP));
        });
    }
    if rows.is_empty() {
        label(p,c,"No items",Rect::new(230.0,155.0,610.0,185.0),Align::Centre,bright);
    }
}

fn detail_line(p: &mut ChildSpawnerCommands, c: &mut Ctx, y: f32, name: &str, value: &str) {
    label(p,c,name,Rect::new(637.0,y,748.0,y+27.0),Align::Left,amber(175.0));
    label(p,c,value,Rect::new(753.0,y,896.0,y+27.0),Align::Right,c.bright());
}

/// Fit the image after budgeting space for every native statistic and a
/// bounded text preview. Items without art start their figures immediately.
fn preview_geometry(fields: usize, condition: bool, text_rows: usize, has_art: bool) -> (Rect, f32) {
    let needed = fields as f32 * DETAIL_PITCH + if condition { 9.0 } else { 0.0 };
    let reserve = text_rows.min(3) as f32 * TEXT_PITCH;
    let height = if has_art {
        (DETAIL.max.y - 5.0 - ART_TOP - 6.0 - needed - reserve).clamp(72.0, 142.0)
    } else { 0.0 };
    (Rect::new(637.0, ART_TOP, 896.0, ART_TOP + height), ART_TOP + height + 6.0)
}

fn preview(p: &mut ChildSpawnerCommands,c: &mut Ctx,r: Option<&Row>,i: Option<&Info>,description: &str) {
    panel(p,c,DETAIL,"SELECTED ITEM");
    let (Some(r),Some(i))=(r,i) else { return; };
    label(p,c,&r.name,Rect::new(637.0,87.0,896.0,122.0),Align::Left,c.bright());
    // Quest protection and the equipped state are actual row flags, not inferred from names.
    let state = match (r.quest,r.equipped || r.loaded) {
        (true,true)=>"Quest item / Equipped",
        (true,false)=>"Quest item",
        (false,true)=>"Equipped",
        _=>"",
    };
    if !state.is_empty() {
        label(p,c,state,Rect::new(637.0,122.0,896.0,144.0),Align::Left,amber(175.0));
    }
    // Preserve the item's real icon and its aspect ratio.
    let picture = r.icon.as_deref().and_then(|icon| {
        c.picture_size(icon).filter(|s| s.x > 0.0 && s.y > 0.0).map(|size| (icon, size))
    });
    let condition = i.condition.is_some_and(|v| v.is_finite());
    let fields = [r.folder.is_none(), i.first.is_some(), i.dps.is_some(), i.weight.is_some(),
        i.value.is_some(), i.beside.is_some(), condition, i.strength.is_some(), i.skill_req.is_some()]
        .into_iter().filter(|v| *v).count();
    let text_rows = i.effects.as_deref().map_or(0, |s| s.lines().count()).min(2)
        + usize::from(!description.trim().is_empty());
    let (art, mut y) = preview_geometry(fields, condition, text_rows, picture.is_some());
    if let Some((icon,size))=picture {
        let scale=(art.width()/size.x).min(art.height()/size.y);
        let size=size*scale;
        c.image(p,icon,at(art.center().x-size.x/2.0,art.center().y-size.y/2.0,size.x,size.y),c.bright());
    }
    if r.folder.is_none() { detail_line(p,c,y,"Quantity",&r.count.to_string()); y+=DETAIL_PITCH; }
    if let Some((_,title,value))=&i.first { detail_line(p,c,y,title,value); y+=DETAIL_PITCH; }
    if let Some(dps)=&i.dps { detail_line(p,c,y,"DPS",dps); y+=DETAIL_PITCH; }
    for (title,value) in [("Weight",i.weight.as_deref()),("Value",i.value.as_deref()),("Ammo / Class",i.beside.as_deref())] {
        if let Some(value)=value { detail_line(p,c,y,title,value); y+=DETAIL_PITCH; }
    }
    if let Some(v)=i.condition.filter(|v| v.is_finite()) {
        let value=v.clamp(0.0,1.0);
        detail_line(p,c,y,"Condition",&format!("{:.0}%",value*100.0));
        c.line(p,637.0,y+28.0,259.0,7.0,amber(60.0));
        if value>0.0 { c.line(p,637.0,y+28.0,259.0*value,7.0,c.bright()); }
        y+=DETAIL_PITCH+9.0;
    }
    if let Some(req)=i.strength { detail_line(p,c,y,"Strength req.",&req.to_string()); y+=DETAIL_PITCH; }
    if let Some(req)=i.skill_req { detail_line(p,c,y,"Skill req.",&req.to_string()); y+=DETAIL_PITCH; }
    if let Some(effects)=i.effects.as_deref() {
        for line in effects.lines() {
            if y+TEXT_PITCH>DETAIL.max.y-5.0 { break; }
            label(p,c,line,Rect::new(637.0,y,896.0,y+TEXT_PITCH),Align::Left,c.bright());
            y+=TEXT_PITCH;
        }
    }
    if !description.trim().is_empty() && y+TEXT_PITCH<=DETAIL.max.y-5.0 {
        // Show only a bounded preview, not fabricated description text.
        let mut words=description.split_whitespace().peekable();
        while y+TEXT_PITCH<=DETAIL.max.y-5.0 && words.peek().is_some() {
            let mut line=String::new();
            while let Some(word)=words.peek() {
                if !line.is_empty() && line.chars().count()+1+word.chars().count()>38 { break; }
                if !line.is_empty() { line.push(' '); }
                line.push_str(words.next().unwrap_or_default());
            }
            if y+2.0*TEXT_PITCH>DETAIL.max.y-5.0 && words.peek().is_some() { line.push_str("..."); }
            label(p,c,&line,Rect::new(637.0,y,896.0,y+TEXT_PITCH),Align::Left,amber(180.0));
            y+=TEXT_PITCH;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut ChildSpawnerCommands,c: &mut Ctx,m: &MenuModel,first: usize,tab: usize,r: Option<&Row>,i: Option<&Info>,description: &str,caps: i32,hints: &[Hint],focused: bool) {
    category_rail(p,c,tab,m);
    table(p,c,m,first,tab,focused);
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
    label(p,c,"Unit record values",Rect::new(57.0,558.0,193.0,575.0),Align::Left,amber(170.0));
    label(p,c,if tab==0 {"DMG / DPS: game card"} else {"V/W: value per weight"},Rect::new(57.0,576.0,193.0,592.0),Align::Left,amber(170.0));
}

#[cfg(test)]
#[test]
fn unfiltered_inventory_panels_and_rows_fit() {
    let panels=[RAIL,TABLE,DETAIL];
    assert!(panels.windows(2).all(|p| p[0].max.x<p[1].min.x));
    assert!(TOP+LIST_HEIGHT<=TABLE.max.y);
    assert_eq!((LIST_HEIGHT/ROW_HEIGHT).floor() as usize,8);
    const { assert!(DETAIL.max.x<=super::super::frame::MAIN.max.x); }
}

#[cfg(test)]
#[test]
fn unfiltered_inventory_larger_categories_filters_and_preview_fit() {
    let categories = (0..5).map(category_rect).collect::<Vec<_>>();
    let filters = (0..7).map(filter_rect).collect::<Vec<_>>();
    assert!(categories.windows(2).all(|p| p[0].max.y < p[1].min.y));
    assert!(filters.windows(2).all(|p| p[0].max.y < p[1].min.y));
    assert!(categories[4].max.y < 324.0 && filters[6].max.y < 558.0);
    for r in categories.into_iter().chain(filters) {
        assert!(RAIL.contains(r.min) && RAIL.contains(r.max));
    }
    for fields in 0..=9 {
        for condition in [false, true] {
            for text in 0..=3 {
                for has_art in [false, true] {
                    let (art, start) = preview_geometry(fields, condition, text, has_art);
                    assert!(DETAIL.contains(art.min) && DETAIL.contains(art.max));
                    assert!(start > art.max.y);
                    assert!(start + fields as f32 * DETAIL_PITCH + if condition {9.0} else {0.0} <= DETAIL.max.y - 5.0);
                }
            }
        }
    }
}
