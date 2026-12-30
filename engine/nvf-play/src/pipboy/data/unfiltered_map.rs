//! Opt-in World/Local map layout. Rendering and input share the native MapView;
//! the only new data is the position of the viewport and existing quest title.
use super::*;
use super::super::{PipBoyInput,KeysTaken,unfiltered::Options};
use super::unfiltered_data::{panel,label};

const MAP_PANEL:Rect=Rect{min:Vec2::new(50.0,50.0),max:Vec2::new(670.0,595.0)};
pub(super) const WINDOW:Rect=Rect{min:Vec2::new(56.0,90.0),max:Vec2::new(664.0,589.0)};
const SIDE:Rect=Rect{min:Vec2::new(678.0,50.0),max:Vec2::new(905.0,595.0)};

// A change of viewport invalidates cursor/press coordinates, not game state,
// quest targets, map centres, discovered markers or the saved custom waypoint.
pub(super) fn set_mode(st:&mut DataState,on:bool) {
    if st.native_map==on { return; }
    st.native_map=on;
    st.cursor=[None,None];
    st.press=None;
    st.drag_from=None;
    st.map_click=None;
    st.pointer_held=None;
    st.button_rects=(usize::MAX,Vec::new());
    st.map_window=None;
    st.shown=None;
}

#[derive(Component)]
struct MapTab(usize);
fn switch_tab(e:On<PointerClick>, tabs:Query<&MapTab>,pip:Res<PipBoy>,st:Res<DataState>,keys:Res<KeysTaken>,opts:Option<Res<Options>>,mut out:MessageWriter<PipBoyInput>) {
    if e.button!=PointerButton::Primary || !st.native_map || st.has_popup() || !pip.open() || pip.live || pip.page!=Page::Data || !matches!(pip.tab(),LOCAL|WORLD) || keys.taken() || !opts.is_some_and(|o|o.enabled) { return; }
    if let Ok(tab)=tabs.get(e.entity) {
        if tab.0!=pip.tab() { out.write(PipBoyInput::Tab(tab.0)); }
    }
}

fn section(p:&mut ChildSpawnerCommands,c:&mut Ctx,text:&str,y:f32) {
    c.line(p,686.0,y,211.0,1.0,amber(LINE));
    label(p,c,text,Rect::new(686.0,y+3.0,897.0,y+25.0),Align::Left,amber(175.0));
}

// Short wrapped native text in the sidebar. No fabricated locations, distances or quests.
fn text_block(p:&mut ChildSpawnerCommands,c:&mut Ctx,text:&str,rect:Rect) {
    let pitch=c.line_height(3)+3.0;
    let lines=c.lines(3,text,Some(rect.width()));
    p.spawn((Node{overflow:Overflow::clip(),..at(rect.min.x,rect.min.y,rect.width(),rect.height())},Pickable::IGNORE)).with_children(|p|{
        for (i,line) in lines.iter().enumerate() {
            let y=i as f32*pitch;
            if y+pitch>rect.height() { break; }
            c.set(p,3,line,0.0,y,Align::Left,c.bright());
        }
    });
}

pub(super) fn show(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View) {
    let Body::Map(m)=&v.body else { return; };
    panel(p,c,MAP_PANEL,if v.tab==WORLD {"WORLD MAP"} else {"LOCAL MAP"});
    panel(p,c,SIDE,"MAP");
    map(p,c,m,WINDOW,false);
    let bright=c.bright();
    for (i,(name,tab)) in [("World",WORLD),("Local",LOCAL)].into_iter().enumerate() {
        let x=686.0+i as f32*106.0;
        let r=Rect::new(x,86.0,x+101.0,119.0);
        c.boxed(p,r,if tab==v.tab {bright} else {amber(LINE)},(tab==v.tab).then_some(amber(65.0).with_alpha(0.38)));
        label(p,c,name,r,Align::Centre,bright);
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),MapTab(tab),Pickable::default())).observe(switch_tab);
    }
    section(p,c,"SELECTED LOCATION",131.0);
    text_block(p,c,m.label.as_deref().unwrap_or("No location selected"),Rect::new(686.0,159.0,897.0,239.0));
    if let Some(detail)=m.detail.as_deref() { text_block(p,c,detail,Rect::new(686.0,242.0,897.0,302.0)); }
    section(p,c,"TRACKED QUEST",311.0);
    let quest=if st.native_map_quest.is_empty() {"--"} else {st.native_map_quest.as_str()};
    text_block(p,c,quest,Rect::new(686.0,338.0,897.0,408.0));
    section(p,c,"CONTROLS",415.0);
    let mut rects=Vec::new();
    for (i,b) in v.buttons.iter().enumerate() {
        let y=443.0+i as f32*32.0;
        let r=Rect::new(686.0,y,897.0,y+29.0);
        c.boxed(p,r,amber(LINE),None);
        label(p,c,&b.hint.text(),Rect::new(r.min.x+4.0,r.min.y+2.0,r.max.x-4.0,r.max.y-2.0),Align::Left,b.hint.color(c.kit.text()));
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),ButtonHit(b.kind),Pickable::default())).observe(on_button_click);
        rects.push(r);
    }
    st.button_rects=(v.tab,rects);
    label(p,c,&format!("Zoom {:.2}x",st.magnify[v.tab].clamp(ZOOM.0,ZOOM.1)),Rect::new(686.0,515.0,897.0,540.0),Align::Left,bright);
    label(p,c,"Wheel: zoom / drag: pan",Rect::new(686.0,545.0,897.0,572.0),Align::Left,amber(175.0));
    c.line(p,50.0,601.0,855.0,1.0,amber(LINE));
    label(p,c,&v.when,Rect::new(50.0,605.0,440.0,631.0),Align::Left,bright);
    label(p,c,&v.place,Rect::new(510.0,605.0,905.0,631.0),Align::Right,bright);
    if let Some(q)=&v.popup { popup(p,c,q,WINDOW.center()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unfiltered_map_viewport_matches_pointer_and_projection() {
        let mut st=DataState::default();
        set_mode(&mut st,true);
        assert_eq!(map_window(&st,WORLD),WINDOW);
        assert_eq!(map_window(&st,LOCAL),WINDOW);
        assert_eq!(in_window(WINDOW,Some(WINDOW.center())),Some(WINDOW.size()/2.0));
        assert_eq!(in_window(WINDOW,Some(SIDE.center())),None);
        let view=MapView::world(WINDOW,[0.25,0.75],Vec2::splat(2048.0),2.0);
        let uv=[0.25,0.75];
        let back=view.to_uv(view.pointer(Some(view.to_canvas(view.to_window(uv)))).unwrap());
        assert!((back[0]-uv[0]).abs()<1e-5 && (back[1]-uv[1]).abs()<1e-5);
        set_mode(&mut st,false);
        assert_eq!(map_window(&st,WORLD),hand_built_window());
    }
    #[test]
    fn unfiltered_map_mode_keeps_game_waypoints_and_centres() {
        let mut st=DataState{centre:[Some([12.0,34.0]),Some([0.25,0.75])],cursor:[Some(Vec2::ONE),Some(Vec2::ONE)],custom:Some(CustomMarker{space:1,pos:[1.0,2.0,3.0]}),..default()};
        let before=(st.centre,st.custom);
        set_mode(&mut st,true);
        assert_eq!((st.centre,st.custom),before);
        assert_eq!(st.cursor,[None,None]);
        let at=local_quest_corner(Vec2::splat(10000.0),WINDOW.size());
        assert!(at.x+QUEST_MARKER<=WINDOW.width());
        assert!(at.y<=WINDOW.height());
    }
    #[test]
    fn unfiltered_map_panel_geometry() {
        const { assert!(MAP_PANEL.max.x<SIDE.min.x && WINDOW.max.x<MAP_PANEL.max.x && WINDOW.max.y<MAP_PANEL.max.y); }
    }
}
