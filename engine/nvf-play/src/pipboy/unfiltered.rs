//! Opt-in five-section navigation on the existing native Pip-Boy texture.
//! The existing page models own every gameplay action and item instance.
use super::{frame::{self,Align,Ctx},Page,PipBoy,PipBoyInput};
use bevy::prelude::*;

#[derive(Resource,Debug,Clone,Copy)]
pub struct Options {
    pub(super) enabled:bool,
}
impl Default for Options{
    fn default()->Self{
        Self{enabled:std::env::var("NVF_UNFILTERED_PIPBOY_PREVIEW").as_deref()==Ok("1")}
    }
}
pub(super) fn register(app:&mut App){
    app.init_resource::<Options>();
    crate::settings::add_setting(app,crate::settings::Setting{
        key:"unfiltered-pipboy-v1",group:"Unfiltered",label:"Pip-Boy interface preview",
        note:"Five native sections and STATUS overview on hand-built pages. XML and stock gameplay actions are preserved.",
        switches:"",
        get:|w|w.resource::<Options>().enabled,
        set:|w,on|w.resource_mut::<Options>().enabled=on,
        slider:None,
    });
}

pub(super) const TITLE_FONT: usize = 8;

/// Original compact 7×7 interface pictograms, rendered with native UI fills.
/// These are not copied textures or substitute gameplay data.
#[derive(Clone, Copy)]
pub(super) enum Glyph { Status, Inventory, Data, Map, Radio, Heart, Bolt, Radiation, Bars, Gear, Faction, Clock, Terminal, Load, Move, Shield, Armour }
impl Glyph {
    fn rows(self) -> [u8; 7] {
        match self {
            Self::Status => [0, 0b0010000, 0b0010000, 0b1110111, 0b0001010, 0b0001000, 0],
            Self::Inventory => [0b0011100, 0b0010100, 0b1111111, 0b1000001, 0b1111111, 0b1000001, 0b1111111],
            Self::Data => [0b1111110, 0b1000010, 0b1011010, 0b1000010, 0b1011010, 0b1000010, 0b1111110],
            Self::Map => [0b0011100, 0b0111110, 0b0110110, 0b0111110, 0b0011100, 0b0001000, 0b0001000],
            Self::Radio => [0b1001001, 0b0101010, 0b0011100, 0b0001000, 0b0011100, 0b0010100, 0b0100010],
            Self::Heart => [0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000, 0],
            Self::Bolt => [0b0001100, 0b0011000, 0b0111110, 0b0001100, 0b0011000, 0b0110000, 0b0100000],
            Self::Radiation => [0b0011100, 0b0100010, 0b0101010, 0b0011100, 0b0101010, 0b0100010, 0b0011100],
            Self::Bars => [0b0000001, 0b0000001, 0b0001001, 0b0001001, 0b0101001, 0b0101001, 0b1111111],
            Self::Gear => [0b0010100, 0b0111110, 0b1100011, 0b0101010, 0b1100011, 0b0111110, 0b0010100],
            Self::Faction => [0b0101010, 0b0101010, 0b0000000, 0b1111111, 0b1111111, 0b1010101, 0b1010101],
            Self::Clock => [0b0011100, 0b0101010, 0b1001001, 0b1001101, 0b1000001, 0b0100010, 0b0011100],
            Self::Terminal => [0b0011100, 0b0100010, 0b1101011, 0b1101011, 0b1101011, 0b0100010, 0b0011100],
            Self::Load => [0b0011100, 0b0010100, 0b0011100, 0b0111110, 0b0111110, 0b1111111, 0b1111111],
            Self::Move => [0b0001000, 0b0000000, 0b0111100, 0b1010111, 0b0011000, 0b0100100, 0b1000100],
            Self::Shield => [0b1111111, 0b1000001, 0b1000001, 0b1000001, 0b0100010, 0b0010100, 0b0001000],
            Self::Armour => [0b1100011, 0b1101011, 0b1101011, 0b1111111, 0b0111110, 0b0111110, 0b0111110],
        }
    }
}

pub(super) fn glyph(p: &mut ChildSpawnerCommands, c: &mut Ctx, icon: Glyph, origin: Vec2, size: f32, color: Color) {
    let pitch = size / 7.0;
    // Merge adjacent filled pixels in each row into a single rectangle.
    for (y, bits) in icon.rows().into_iter().enumerate() {
        let mut x = 0;
        while x < 7 {
            if bits & (1 << (6 - x)) == 0 { x += 1; continue; }
            let start = x;
            while x < 7 && bits & (1 << (6 - x)) != 0 { x += 1; }
            c.line(p, origin.x + start as f32 * pitch, origin.y + y as f32 * pitch, (x - start) as f32 * pitch, pitch, color);
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Section{Status,Inventory,Data,Map,Radio}
impl Section{
    const ALL:[Self;5]=[Self::Status,Self::Inventory,Self::Data,Self::Map,Self::Radio];
    fn name(self)->&'static str{
        match self{Self::Status=>"STATUS",Self::Inventory=>"INVENTORY",Self::Data=>"DATA",Self::Map=>"MAP",Self::Radio=>"RADIO"}
    }
    fn icon(self)->Glyph {
        match self { Self::Status=>Glyph::Status, Self::Inventory=>Glyph::Inventory, Self::Data=>Glyph::Data, Self::Map=>Glyph::Map, Self::Radio=>Glyph::Radio }
    }
    fn current(page:Page,tab:usize)->Self{
        match page{
            Page::Stats if tab==4=>Self::Data,
            Page::Stats=>Self::Status,
            Page::Items=>Self::Inventory,
            Page::Data=>match tab{0|1=>Self::Map,4=>Self::Radio,_=>Self::Data},
        }
    }
    fn route(self,pip:&PipBoy)->(Page,usize){
        match self{
            Self::Status=>(Page::Stats,if pip.tabs[Page::Stats.index()]==4 {0} else {pip.tabs[Page::Stats.index()].min(4)}),
            Self::Inventory=>(Page::Items,pip.tabs[Page::Items.index()].min(4)),
            Self::Data if pip.page==Page::Stats && pip.tab()==4=>(Page::Stats,4),
            Self::Data=>(Page::Data,if pip.tabs[Page::Data.index()]==3{3}else{2}),
            Self::Map=>(Page::Data,if pip.tabs[Page::Data.index()]==0{0}else{1}),
            Self::Radio=>(Page::Data,4),
        }
    }
    /// Do not send Tab when only Page changes to its existing remembered tab:
    /// the native repeated inventory-tab click can otherwise cycle sorting.
    fn inputs(self,pip:&PipBoy)->[Option<PipBoyInput>;2]{
        let (page,tab)=self.route(pip);
        [(page!=pip.page).then_some(PipBoyInput::Page(page)),
         (tab!=pip.tabs[page.index()]).then_some(PipBoyInput::Tab(tab))]
    }
}

/// Marks the native body only when the existing preview/fallback gates allow it.
#[derive(Component)]
pub struct StatusOverview;

/// Opt-in native inventory presentation; the existing MenuModel remains authoritative.
#[derive(Component)]
pub struct InventoryOverview;

/// Opt-in quest, notes and radio presentation over the original native model.
#[derive(Component)]
pub struct DataOverview;

/// Opt-in map layout over the original native map model.
#[derive(Component)]
pub struct MapOverview;

#[derive(Component)]
struct SectionButton(Section);

/// Presentation-only quality profile. Does not select a page implementation:
/// XML pages keep their original layout and input even when the preview is on.
pub(super) fn sharp_rendering(enabled: bool, coop: bool, live: bool) -> bool {
    enabled && !coop && !live
}

pub(super) fn available(enabled:bool,tiled:bool,coop:bool,live:bool,modal:bool)->bool{
    enabled && !tiled && !coop && !live && !modal
}

#[allow(clippy::too_many_arguments)]
fn click(
    event:On<PointerClick>,buttons:Query<&SectionButton>,pip:Res<PipBoy>,
    options:Option<Res<Options>>,active:Res<crate::menu::ActiveMenu>,
    prompt:Res<crate::menu::PromptKeys>,taken:Res<super::KeysTaken>,
    repair:Res<super::repair::PipRepair>,mods:Res<super::item_mod::PipItemMod>,
    map:Option<Res<super::data::DataState>>,coop:Option<Res<crate::lobby::CoopSwitch>>,
    mut out:MessageWriter<PipBoyInput>,
){
    if event.button!=PointerButton::Primary || !options.is_some_and(|o|o.enabled) || !pip.open() || pip.live
        || coop.is_some_and(|c|c.on) || prompt.held(&active) || taken.taken()
        || active.0.as_ref().is_some_and(|m|m.quantity.is_some())
        || repair.is_open() || mods.is_open() || map.is_some_and(|m|m.has_popup()){
        return;
    }
    if let Ok(button)=buttons.get(event.entity){
        for input in button.0.inputs(&pip).into_iter().flatten(){out.write(input);}
    }
}

/// Keep the navigation within the existing top margin. Device edges have
/// extra clearance for the physical bezel; the flat screen uses the full width.
fn navigation_rects(screen: bool) -> [Rect; 5] {
    let (top, height, inset) = if screen { (2.0, 46.0, 0.0) } else { (12.0, 36.0, 16.0) };
    let cell = (frame::MAIN.width() - 2.0 * inset) / 5.0;
    std::array::from_fn(|i| {
        let x = frame::MAIN.min.x + inset + i as f32 * cell;
        Rect::new(x, top, x + cell - 3.0, top + height)
    })
}

/// Icon and text use the same local coordinates as the button hit area.
fn navigation_content(width: f32, height: f32) -> (Rect, Rect) {
    let icon_size = (height - 10.0).min(26.0);
    let icon = Rect::from_corners(Vec2::new(6.0, (height - icon_size) / 2.0),
        Vec2::new(6.0 + icon_size, (height + icon_size) / 2.0));
    let label = Rect::new(icon.max.x + 5.0, 3.0, width - 5.0, height - 3.0);
    (icon, label)
}

/// All native lower subtabs remain visible until their replacement preserves
/// access to every original function, including Skills and Notes.
pub(super) fn draw(root:&mut ChildSpawnerCommands,c:&mut Ctx,page:Page,tab:usize){
    let current=Section::current(page,tab);
    let rects = navigation_rects(c.kit.screen);
    let bright=c.bright();
    let ink=crate::interface::pipboy_amber(frame::LINE);
    c.line(root, rects[0].min.x, rects[0].max.y, rects[4].max.x - rects[0].min.x, 2.0, ink);
    for (i,(section,r)) in Section::ALL.into_iter().zip(rects).enumerate(){
        let (width,height) = (r.width(),r.height());
        let (icon,label) = navigation_content(width,height);
        let selected=current==section;
        let color = if selected { bright } else { crate::interface::pipboy_amber(frame::DIMMED) };
        root.spawn((crate::interface::at(r.min.x,r.min.y,width,height),SectionButton(section),Pickable::default()))
            .with_children(|b|{
                if selected {
                    c.boxed(b, Rect::new(0.0, 0.0, width, height), bright, Some(ink.with_alpha(0.29)));
                } else if i > 0 {
                    c.line(b, 0.0, 3.0, 1.0, height - 6.0, ink.with_alpha(0.7));
                }
                glyph(b, c, section.icon(), icon.min, icon.width(), color);
                c.compact_text(b, TITLE_FONT, section.name(), label, Align::Centre, color);
            }).observe(click);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn unfiltered_navigation_larger_targets_fit_without_overlapping_page() {
        for screen in [false, true] {
            let rects = navigation_rects(screen);
            for r in rects {
                assert!(r.min.x >= frame::MAIN.min.x && r.max.x <= frame::MAIN.max.x);
                assert!(r.min.y >= 0.0 && r.max.y + 2.0 <= frame::MAIN.min.y);
                assert!(r.height() >= if screen { 46.0 } else { 36.0 });
                let (icon,label) = navigation_content(r.width(),r.height());
                assert!(icon.max.x < label.min.x);
                assert!(icon.min.y >= 0.0 && icon.max.y <= r.height());
                assert!(label.max.x <= r.width() && label.max.y <= r.height());
                assert!(label.width() > 100.0 && label.height() > 20.0);
            }
            assert!(rects.windows(2).all(|pair| pair[0].max.x < pair[1].min.x));
        }
    }

    #[test]
    fn unfiltered_pipboy_all_native_tabs_have_exactly_one_section(){
        for page in Page::ALL{
            for tab in 0..5{
                let section=Section::current(page,tab);
                let mut pip=PipBoy{page,..Default::default()};
                pip.tabs[page.index()]=tab;
                if page==Page::Stats && tab==4 {
                    assert!(matches!(section,Section::Data));
                    assert_eq!(section.inputs(&pip),[None,None]);
                    assert_eq!(Section::Status.route(&pip),(Page::Stats,0));
                } else {
                    assert_eq!(section.route(&pip),(page,tab));
                    assert_eq!(section.inputs(&pip),[None,None]);
                }
            }
        }
    }
    #[test]
    fn unfiltered_pipboy_navigation_preserves_native_inventory_sort_and_tabs(){
        let mut pip=PipBoy{page:Page::Data,tabs:[3,4,4],..Default::default()};
        assert_eq!(Section::Inventory.inputs(&pip),[Some(PipBoyInput::Page(Page::Items)),None]);
        assert_eq!(Section::Status.inputs(&pip),[Some(PipBoyInput::Page(Page::Stats)),None]);
        assert_eq!(Section::Map.inputs(&pip),[None,Some(PipBoyInput::Tab(1))]);
        pip.tabs[2]=0;
        assert_eq!(Section::Map.inputs(&pip),[None,None]);
        assert_eq!(Section::Data.inputs(&pip),[None,Some(PipBoyInput::Tab(2))]);
        pip.tabs[2]=3;
        assert_eq!(Section::Data.inputs(&pip),[None,None]);
        assert_eq!(Section::Radio.inputs(&pip),[None,Some(PipBoyInput::Tab(4))]);
    }
    #[test]
    fn unfiltered_pipboy_all_section_transitions_preserve_other_native_tabs(){
        // All 3 pages, every combination of remembered subtabs, all five destinations.
        for page in Page::ALL {
            for stats in 0..5 {
                for items in 0..5 {
                    for data in 0..5 {
                        let start=[stats,items,data];
                        for destination in Section::ALL {
                            let mut pip=PipBoy{page,tabs:start,..Default::default()};
                            let (target,tab)=destination.route(&pip);
                            let inputs=destination.inputs(&pip);
                            if start[target.index()]==tab {
                                assert!(inputs[1].is_none(),"no repeated native Tab event");
                            }
                            for input in inputs.into_iter().flatten(){pip.apply(input);}
                            assert_eq!((pip.page,pip.tab()),(target,tab));
                            assert_eq!(Section::current(pip.page,pip.tab()),destination);
                            for other in Page::ALL {
                                if other!=target {assert_eq!(pip.tabs[other.index()],start[other.index()]);}
                            }
                            assert_eq!(destination.inputs(&pip),[None,None],"selecting active section is idempotent");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn unfiltered_pipboy_falls_back_for_xml_coop_live_and_modal(){
        assert!(available(true,false,false,false,false));
        for gates in [(false,false,false,false,false),(true,true,false,false,false),
            (true,false,true,false,false),(true,false,false,true,false),(true,false,false,false,true)]{
            assert!(!available(gates.0,gates.1,gates.2,gates.3,gates.4));
        }
    }
}
