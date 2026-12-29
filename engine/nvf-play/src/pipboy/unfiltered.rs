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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Section{Status,Inventory,Data,Map,Radio}
impl Section{
    const ALL:[Self;5]=[Self::Status,Self::Inventory,Self::Data,Self::Map,Self::Radio];
    fn name(self)->&'static str{
        match self{Self::Status=>"STATUS",Self::Inventory=>"INVENTORY",Self::Data=>"DATA",Self::Map=>"MAP",Self::Radio=>"RADIO"}
    }
    fn current(page:Page,tab:usize)->Self{
        match page{
            Page::Stats=>Self::Status,
            Page::Items=>Self::Inventory,
            Page::Data=>match tab{0|1=>Self::Map,4=>Self::Radio,_=>Self::Data},
        }
    }
    fn route(self,pip:&PipBoy)->(Page,usize){
        match self{
            Self::Status=>(Page::Stats,pip.tabs[Page::Stats.index()].min(4)),
            Self::Inventory=>(Page::Items,pip.tabs[Page::Items.index()].min(4)),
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

#[derive(Component)]
struct SectionButton(Section);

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
    if !options.is_some_and(|o|o.enabled) || !pip.open() || pip.live
        || coop.is_some_and(|c|c.on) || prompt.held(&active) || taken.taken()
        || repair.is_open() || mods.is_open() || map.is_some_and(|m|m.has_popup()){
        return;
    }
    if let Ok(button)=buttons.get(event.entity){
        for input in button.0.inputs(&pip).into_iter().flatten(){out.write(input);}
    }
}

/// Fit in the existing top margin, outside the native MAIN rectangle.
/// All native lower subtabs remain visible, including Skills and Notes.
pub(super) fn draw(root:&mut ChildSpawnerCommands,c:&mut Ctx,page:Page,tab:usize){
    let current=Section::current(page,tab);
    let cell=frame::MAIN.width()/5.0;
    let height=40.0;
    let y=4.0;
    let bright=c.bright();
    let ink=crate::interface::pipboy_amber(frame::LINE);
    for (i,section) in Section::ALL.into_iter().enumerate(){
        let x=frame::MAIN.min.x+i as f32*cell;
        let width=cell-4.0;
        let selected=current==section;
        let font=if c.width(2,section.name())<=width-8.0 && c.line_height(2)<=height{2}else{1};
        let text_top=(height-c.line_height(font)).max(0.0)/2.0;
        root.spawn((crate::interface::at(x,y,width,height),SectionButton(section),Pickable::default()))
            .with_children(|b|{
                c.boxed(b,Rect::new(0.0,0.0,width,height),ink,
                    selected.then_some(ink.with_alpha(0.38)));
                if selected { c.line(b, 2.0, height - 4.0, width - 4.0, 2.0, bright); }
                c.text(b,font,section.name(),width/2.0,text_top,Align::Centre,
                    if selected{bright}else{crate::interface::pipboy_amber(frame::DIMMED)});
            }).observe(click);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn unfiltered_pipboy_all_native_tabs_have_exactly_one_section(){
        for page in Page::ALL{
            for tab in 0..5{
                let section=Section::current(page,tab);
                let mut pip=PipBoy{page,..Default::default()};
                pip.tabs[page.index()]=tab;
                assert_eq!(section.route(&pip),(page,tab));
                assert_eq!(section.inputs(&pip),[None,None]);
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
    fn unfiltered_pipboy_falls_back_for_xml_coop_live_and_modal(){
        assert!(available(true,false,false,false,false));
        for gates in [(false,false,false,false,false),(true,true,false,false,false),
            (true,false,true,false,false),(true,false,false,true,false),(true,false,false,false,true)]{
            assert!(!available(gates.0,gates.1,gates.2,gates.3,gates.4));
        }
    }
}
