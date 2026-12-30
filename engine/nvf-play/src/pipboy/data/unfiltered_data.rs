//! DATA preview: presentation only, over the native DataState and its record-keyed acts.
use super::*;
use super::super::{PipBoyInput, stats::StatsView};

const RAIL: Rect = Rect { min: Vec2::new(50.0,50.0), max: Vec2::new(176.0,595.0) };
const RECORDS: Rect = Rect { min: Vec2::new(184.0,50.0), max: Vec2::new(465.0,595.0) };
const DETAIL: Rect = Rect { min: Vec2::new(473.0,50.0), max: Vec2::new(905.0,595.0) };
const LIST_TOP: f32 = 91.0;
const LIST_HEIGHT: f32 = 490.0;
const PITCH: f32 = 49.0;
const FONT: usize = 3;

pub(super) fn metadata(tab: usize, lists: &Lists, game: &Game) -> Vec<(u32, &'static str)> {
    if tab != QUESTS && tab != NOTES { return Vec::new(); }
    if tab == QUESTS {
        let runtime=game.script.as_ref().and_then(|s|s.rt.as_ref());
        lists.quests.iter().map(|q| {
            let state=runtime.and_then(|rt|rt.game.quests.get(&FormId(q.form)));
            let label=if let Some(s)=state {
                quest_status(s.failed,s.completed,q.done)
            } else { quest_status(false,false,q.done) };
            (q.form,label)
        }).collect()
    } else {
        row_keys(tab,lists).into_iter().map(|id|(id,"")).collect()
    }
}

fn quest_status(failed: bool, completed: bool, done: bool) -> &'static str {
    if failed { "Failed" } else if completed { "Completed" } else if done { "Ended" } else { "In progress" }
}

fn label(p: &mut ChildSpawnerCommands,c:&mut Ctx,s:&str,r:Rect,align:Align,color:Color) {
    c.compact_text(p,FONT,s,r,align,color);
}

fn panel(p:&mut ChildSpawnerCommands,c:&mut Ctx,r:Rect,title:&str) {
    c.boxed(p,r,amber(LINE),Some(amber(22.0).with_alpha(0.32)));
    c.line(p,r.min.x+2.0,r.min.y+2.0,r.width()-4.0,29.0,amber(55.0).with_alpha(0.32));
    c.compact_text(p,super::super::unfiltered::TITLE_FONT,title,Rect::new(r.min.x+8.0,r.min.y+3.0,r.max.x-8.0,r.min.y+30.0),Align::Left,c.bright());
}

#[derive(Component, Clone, Copy)]
enum Destination { Quests, Notes, Reputation, Stats }

#[allow(clippy::too_many_arguments)]
fn navigate(event: On<PointerClick>, links: Query<&Destination>, pip: Res<PipBoy>, state: Res<DataState>, taken: Res<super::super::KeysTaken>, options: Option<Res<super::super::unfiltered::Options>>, mut stats: Option<ResMut<StatsView>>, mut out: MessageWriter<PipBoyInput>) {
    if event.button!=PointerButton::Primary || !pip.open() || pip.live || pip.page!=Page::Data
        || !matches!(pip.tab(),QUESTS|NOTES) || state.has_popup() || taken.taken()
        || !options.is_some_and(|o|o.enabled) { return; }
    let Ok(dest)=links.get(event.entity) else { return; };
    let (page,tab)=match dest {
        Destination::Quests=>(Page::Data,QUESTS),
        Destination::Notes=>(Page::Data,NOTES),
        Destination::Reputation|Destination::Stats=>{
            if let Some(stats)=stats.as_deref_mut() { stats.reputation=matches!(dest,Destination::Reputation); }
            (Page::Stats,4)
        },
    };
    if pip.page!=page { out.write(PipBoyInput::Page(page)); }
    if pip.tabs[page.index()]!=tab { out.write(PipBoyInput::Tab(tab)); }
}

fn rail(p:&mut ChildSpawnerCommands,c:&mut Ctx,tab:usize) {
    panel(p,c,RAIL,"DATA");
    for (i,(name,dest)) in [("Quests",Destination::Quests),("Notes",Destination::Notes),("Reputation",Destination::Reputation),("Stats",Destination::Stats)].into_iter().enumerate() {
        let y=91.0+i as f32*46.0;
        let r=Rect::new(56.0,y,170.0,y+40.0);
        let selected=matches!((dest,tab),(Destination::Quests,QUESTS)|(Destination::Notes,NOTES));
        if selected { c.boxed(p,r,c.bright(),Some(amber(65.0).with_alpha(0.38))); }
        label(p,c,name,Rect::new(r.min.x+5.0,r.min.y+3.0,r.max.x-5.0,r.max.y-3.0),Align::Left,c.bright());
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),dest,Pickable::default())).observe(navigate);
    }
    label(p,c,"Enter: select / use",Rect::new(55.0,518.0,171.0,540.0),Align::Left,amber(175.0));
    label(p,c,"PgUp/PgDn: detail",Rect::new(55.0,544.0,171.0,566.0),Align::Left,amber(175.0));
}

#[derive(Component)]
struct RecordHit(usize,u32);
fn record_over(e:On<PointerOver>, hits:Query<&RecordHit>, state:Option<ResMut<DataState>>, moved:Option<Res<super::super::PointerMoved>>) {
    if !super::super::hover_takes(moved.as_deref()) { return; }
    if let (Ok(r),Some(mut state))=(hits.get(e.entity),state) { state.acts.push(Act::HoverRecord(r.0,r.1)); }
}
fn record_out(e:On<PointerOut>, hits:Query<&RecordHit>, state:Option<ResMut<DataState>>) {
    if let (Ok(r),Some(mut state))=(hits.get(e.entity),state) { state.acts.push(Act::LeaveRecord(r.0,r.1)); }
}
fn record_click(e:On<PointerClick>, hits:Query<&RecordHit>, state:Option<ResMut<DataState>>) {
    if e.button!=PointerButton::Primary { return; }
    if let (Ok(r),Some(mut state))=(hits.get(e.entity),state) { state.acts.push(Act::UseRecord(r.0,r.1)); }
}

fn records(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View,rows:&[Row],first:usize) {
    panel(p,c,RECORDS,if v.tab==QUESTS {"QUEST LOG"} else if st.challenges {"CHALLENGES"} else {"NOTES"});
    let fit=rows.len().saturating_sub(first).min((LIST_HEIGHT/PITCH) as usize);
    st.fit[v.tab]=fit.max(1);
    let bright=c.bright();
    for (i,r) in rows.iter().enumerate().skip(first).take(fit) {
        let y=LIST_TOP+(i-first) as f32*PITCH;
        let box_=Rect::new(219.0,y,459.0,y+PITCH-2.0);
        if st.sel[v.tab]==i { c.boxed(p,box_,bright,Some(amber(50.0).with_alpha(0.4))); }
        else { c.line(p,219.0,y+PITCH-2.0,240.0,1.0,amber(55.0)); }
        let color=if r.done { bright.with_alpha(DONE_ALPHA) } else { bright };
        if matches!(r.mark,Mark::Filled) { c.line(p,222.0,y+5.0,3.0,PITCH-12.0,bright); }
        label(p,c,&r.text,Rect::new(231.0,y+2.0,455.0,y+25.0),Align::Left,color);
        if let Some(&(id,status))=st.native_rows.get(i) {
            let status=if v.tab==QUESTS && matches!(r.mark,Mark::Filled) && !r.done {"Tracked"} else {status};
            label(p,c,status,Rect::new(231.0,y+26.0,455.0,y+43.0),Align::Left,amber(175.0));
            p.spawn((at(box_.min.x,box_.min.y,box_.width(),box_.height()),RecordHit(v.tab,id),Pickable::default())).observe(record_over).observe(record_out).observe(record_click);
        }
    }
    if !rows.is_empty() && (first>0 || first+fit<rows.len()) {
        let from=first as f32/rows.len() as f32;
        let part=fit as f32/rows.len() as f32;
        let origin=Vec2::new(185.0,LIST_TOP);
        p.spawn((at(origin.x,origin.y,SCROLLBAR,LIST_HEIGHT),Pickable::IGNORE)).with_children(|b|{
            scroll_bar(b,c,0.0,LIST_HEIGHT,from,part);
            let (top,h)=bar_marker(LIST_HEIGHT,from,part);
            let (tt,tb)=bar_track(LIST_HEIGHT);
            super::super::scrollbar::hits(b,Page::Data,v.tab,Rect::new(0.0,0.0,SCROLLBAR,LIST_HEIGHT),Rect::new(0.0,tt,SCROLLBAR,tb),Rect::new(0.0,top,SCROLLBAR,(top+h).min(tb)),origin);
        });
    }
    if rows.is_empty() { label(p,c,"No records",Rect::new(196.0,135.0,455.0,164.0),Align::Centre,bright); }
}

fn actions(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View,selected:Option<&Row>,right:&Right) {
    let mut buttons=v.buttons.clone();
    if v.tab==QUESTS && selected.is_some_and(|r|!r.done) && !buttons.iter().any(|b|matches!(b.kind,ButtonKind::MakeActive)) {
        buttons.insert(0,Button{hint:Hint::new("Track quest".into(),a_key(),false),kind:ButtonKind::MakeActive});
    }
    if v.tab==NOTES && matches!(right,Right::Audio{..}) && !buttons.iter().any(|b|matches!(b.kind,ButtonKind::PlayAudio)) {
        buttons.insert(0,Button{hint:Hint::new("Play / Stop".into(),a_key(),false),kind:ButtonKind::PlayAudio});
    }
    let mut rects=Vec::new();
    for (i,b) in buttons.iter().enumerate() {
        let y=115.0+i as f32*23.0;
        let r=Rect::new(481.0,y,897.0,y+21.0);
        c.boxed(p,r,amber(LINE),None);
        label(p,c,&b.hint.text(),Rect::new(r.min.x+5.0,r.min.y+1.0,r.max.x-5.0,r.max.y-1.0),Align::Left,b.hint.color(c.kit.text()));
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),ButtonHit(b.kind),Pickable::default())).observe(on_button_click);
        rects.push(r);
    }
    st.button_rects=(v.tab,rects);
}

pub(super) fn show(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View) {
    let Body::List{rows,first,right,..}=&v.body else { return; };
    rail(p,c,v.tab);
    records(p,c,st,v,rows,*first);
    panel(p,c,DETAIL,if v.tab==QUESTS {"QUEST DETAIL"} else {"RECORD DETAIL"});
    let selected=rows.get(st.sel[v.tab]);
    if let Some(r)=selected { label(p,c,&r.text,Rect::new(481.0,85.0,897.0,111.0),Align::Left,c.bright()); }
    actions(p,c,st,v,selected,right);
    st.text_max=0.0;
    st.pane_rect=None;
    st.pane_page=None;
    let data=Vec2::new(505.0,187.0);
    match right {
        Right::Objectives{rows,first}=>{
            st.text_max=objectives_pane(p,c,data,rows,*first);
            st.pane_rect=Some(objectives_rect(data));
        },
        Right::Text{text,first}=>st.text_max=note_text(p,c,Vec2::new(473.0,197.0),text,*first),
        Right::Image(path)=>{ c.image(p,path,at(509.0,194.0,360.0,360.0),c.bright()); },
        Right::Audio{left,played}=>audio_meter(p,c,data,*left,*played),
        _=>{},
    }
    c.line(p,50.0,601.0,855.0,1.0,amber(LINE));
    label(p,c,&v.when,Rect::new(50.0,605.0,440.0,631.0),Align::Left,c.bright());
    label(p,c,&v.place,Rect::new(510.0,605.0,905.0,631.0),Align::Right,c.bright());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unfiltered_data_quest_labels_do_not_guess_ended_state() {
        assert_eq!(quest_status(true,true,true),"Failed");
        assert_eq!(quest_status(false,true,true),"Completed");
        assert_eq!(quest_status(false,false,true),"Ended");
        assert_eq!(quest_status(false,false,false),"In progress");
    }
    #[test]
    fn unfiltered_data_record_action_follows_id_not_index() {
        assert_eq!(by_record(Act::UseRecord(QUESTS,42),QUESTS,&[11,42]),Some(Act::Use(QUESTS,1)));
        assert_eq!(by_record(Act::UseRecord(QUESTS,42),QUESTS,&[42,11]),Some(Act::Use(QUESTS,0)));
        assert_eq!(by_record(Act::UseRecord(QUESTS,42),QUESTS,&[11]),None);
    }
    #[test]
    fn unfiltered_data_panels_fit() {
        let panels=[RAIL,RECORDS,DETAIL];
        assert!(panels.windows(2).all(|p| p[0].max.x<p[1].min.x));
        const { assert!(LIST_TOP+LIST_HEIGHT<=RECORDS.max.y); }
    }
}
