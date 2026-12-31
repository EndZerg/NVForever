//! DATA preview: presentation only, over the native DataState and its record-keyed acts.
use super::*;
use super::super::{PipBoyInput, stats::StatsView};

pub(in crate::pipboy) const RAIL: Rect = Rect { min: Vec2::new(50.0,50.0), max: Vec2::new(176.0,595.0) };
pub(in crate::pipboy) const RECORDS: Rect = Rect { min: Vec2::new(184.0,50.0), max: Vec2::new(465.0,595.0) };
pub(in crate::pipboy) const DETAIL: Rect = Rect { min: Vec2::new(473.0,50.0), max: Vec2::new(905.0,595.0) };
const LIST_TOP: f32 = 91.0;
const LIST_HEIGHT: f32 = 490.0;
const PITCH: f32 = 60.0;
const ACTION_TOP: f32 = 123.0;
const ACTION_HEIGHT: f32 = 36.0;
const ACTION_GAP: f32 = 5.0;

fn action_rect(index: usize) -> Rect {
    let y = ACTION_TOP + index as f32 * (ACTION_HEIGHT + ACTION_GAP);
    Rect::new(481.0, y, 897.0, y + ACTION_HEIGHT)
}

fn detail_layout(actions: usize) -> (Rect, Rect) {
    let top = if actions == 0 { ACTION_TOP } else { action_rect(actions - 1).max.y + 10.0 };
    (Rect::new(481.0, top, 897.0, top + 32.0), Rect::new(481.0, top + 36.0, 897.0, 587.0))
}
const ROW_CAPACITY:usize=(LIST_HEIGHT/PITCH) as usize;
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

pub(in crate::pipboy) fn label(p: &mut ChildSpawnerCommands,c:&mut Ctx,s:&str,r:Rect,align:Align,color:Color) {
    c.compact_text(p,FONT,s,r,align,color);
}

pub(in crate::pipboy) fn panel(p:&mut ChildSpawnerCommands,c:&mut Ctx,r:Rect,title:&str) {
    c.boxed(p,r,amber(LINE),Some(amber(22.0).with_alpha(0.32)));
    c.line(p,r.min.x+2.0,r.min.y+2.0,r.width()-4.0,29.0,amber(55.0).with_alpha(0.32));
    c.compact_text(p,super::super::unfiltered::TITLE_FONT,title,Rect::new(r.min.x+8.0,r.min.y+3.0,r.max.x-8.0,r.min.y+30.0),Align::Left,c.bright());
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(in crate::pipboy) enum Destination { Quests, Notes, Reputation, Stats }

#[allow(clippy::too_many_arguments)]
fn navigate(event: On<PointerClick>, links: Query<&Destination>, pip: Res<PipBoy>, state: Res<DataState>, taken: Res<super::super::KeysTaken>, options: Option<Res<super::super::unfiltered::Options>>, mut stats: Option<ResMut<StatsView>>, mut out: MessageWriter<PipBoyInput>) {
    let in_data = pip.page==Page::Data && matches!(pip.tab(),QUESTS|NOTES);
    let in_general = pip.page==Page::Stats && pip.tab()==4;
    if event.button!=PointerButton::Primary || !pip.open() || pip.live || !(in_data || in_general)
        || state.has_popup() || taken.taken() || !options.is_some_and(|o|o.enabled) { return; }
    let Ok(dest)=links.get(event.entity) else { return; };
    let (page,tab)=match dest {
        Destination::Quests=>(Page::Data,QUESTS),
        Destination::Notes=>(Page::Data,NOTES),
        Destination::Reputation|Destination::Stats=>{
            if let Some(stats)=stats.as_deref_mut() {
                let reputation=matches!(dest,Destination::Reputation);
                if stats.reputation!=reputation { stats.switch(); }
            }
            (Page::Stats,4)
        },
    };
    if pip.page!=page { out.write(PipBoyInput::Page(page)); }
    if pip.tabs[page.index()]!=tab { out.write(PipBoyInput::Tab(tab)); }
}

pub(in crate::pipboy) fn rail(p:&mut ChildSpawnerCommands,c:&mut Ctx,current:Destination) {
    panel(p,c,RAIL,"DATA");
    for (i,(name,dest)) in [("Quests",Destination::Quests),("Notes",Destination::Notes),("Reputation",Destination::Reputation),("Stats",Destination::Stats)].into_iter().enumerate() {
        let y=91.0+i as f32*46.0;
        let r=Rect::new(56.0,y,170.0,y+40.0);
        let selected=dest==current;
        if selected { c.boxed(p,r,c.bright(),Some(amber(65.0).with_alpha(0.38))); }
        label(p,c,name,Rect::new(r.min.x+5.0,r.min.y+3.0,r.max.x-5.0,r.max.y-3.0),Align::Left,c.bright());
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),dest,Pickable::default())).observe(navigate);
    }
    if matches!(current,Destination::Quests|Destination::Notes) {
        label(p,c,"Enter: select / use",Rect::new(55.0,518.0,171.0,540.0),Align::Left,amber(175.0));
        label(p,c,"PgUp/PgDn: detail",Rect::new(55.0,544.0,171.0,566.0),Align::Left,amber(175.0));
    } else {
        label(p,c,"Up / Down: select",Rect::new(55.0,518.0,171.0,540.0),Align::Left,amber(175.0));
        label(p,c,"R: switch list",Rect::new(55.0,544.0,171.0,566.0),Align::Left,amber(175.0));
    }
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

pub(super) fn record_hit(p:&mut ChildSpawnerCommands,rect:Rect,tab:usize,id:u32) {
    p.spawn((at(rect.min.x,rect.min.y,rect.width(),rect.height()),RecordHit(tab,id),Pickable::default())).observe(record_over).observe(record_out).observe(record_click);
}

fn visible_rows(len:usize,first:usize)->usize {len.saturating_sub(first).min(ROW_CAPACITY)}

fn records(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View,rows:&[Row],first:usize) {
    panel(p,c,RECORDS,if v.tab==QUESTS {"QUEST LOG"} else if st.challenges {"CHALLENGES"} else {"NOTES"});
    let fit=visible_rows(rows.len(),first);
    st.fit[v.tab]=ROW_CAPACITY;
    let bright=c.bright();
    for (i,r) in rows.iter().enumerate().skip(first).take(fit) {
        let y=LIST_TOP+(i-first) as f32*PITCH;
        let box_=Rect::new(219.0,y,459.0,y+PITCH-2.0);
        if st.sel[v.tab]==i { c.boxed(p,box_,bright,Some(amber(50.0).with_alpha(0.4))); }
        else { c.line(p,219.0,y+PITCH-2.0,240.0,1.0,amber(55.0)); }
        let color=if r.done { bright.with_alpha(DONE_ALPHA) } else { bright };
        if matches!(r.mark,Mark::Filled) { c.line(p,222.0,y+5.0,3.0,PITCH-12.0,bright); }
        label(p,c,&r.text,Rect::new(231.0,y+3.0,455.0,y+33.0),Align::Left,color);
        if let Some(&(id,status))=st.native_rows.get(i) {
            let status=if v.tab==QUESTS && matches!(r.mark,Mark::Filled) && !r.done {"Tracked"} else {status};
            label(p,c,status,Rect::new(231.0,y+34.0,455.0,y+54.0),Align::Left,amber(175.0));
            record_hit(p,box_,v.tab,id);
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

fn actions(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View,selected:Option<&Row>,right:&Right) -> usize {
    let mut buttons=v.buttons.clone();
    if v.tab==QUESTS && selected.is_some_and(|r|!r.done) && !buttons.iter().any(|b|matches!(b.kind,ButtonKind::MakeActive)) {
        buttons.insert(0,Button{hint:Hint::new("Track quest",a_key(),false),kind:ButtonKind::MakeActive});
    }
    if v.tab==NOTES && matches!(right,Right::Audio{..}) && !buttons.iter().any(|b|matches!(b.kind,ButtonKind::PlayAudio)) {
        buttons.insert(0,Button{hint:Hint::new("Play / Stop",a_key(),false),kind:ButtonKind::PlayAudio});
    }
    let mut rects=Vec::new();
    for (i,b) in buttons.iter().enumerate() {
        let r=action_rect(i);
        c.boxed(p,r,amber(LINE),None);
        label(p,c,&b.hint.text(),Rect::new(r.min.x+8.0,r.min.y+4.0,r.max.x-8.0,r.max.y-4.0),Align::Centre,b.hint.color(c.kit.text()));
        p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),ButtonHit(b.kind),Pickable::default())).observe(on_button_click);
        rects.push(r);
    }
    let count = rects.len();
    st.button_rects=(v.tab,rects);
    count
}

// Wrap at the real text width. Use native bitmap lines and a clipped window, so
// longer quest descriptions and notes remain readable without shrinking to one line.
struct DetailLine { line: Option<fnv_font::Line>, mark: Mark, done: bool }
fn objective_lines(c:&Ctx,rows:&[Row],width:f32)->Vec<DetailLine> {
    let mut out=Vec::new();
    for row in rows {
        for (i,line) in c.lines(1,&row.text,Some(width)).into_iter().enumerate() {
            out.push(DetailLine{line:Some(line),mark:if i==0 {row.mark} else {Mark::None},done:row.done});
        }
        out.push(DetailLine{line:None,mark:Mark::None,done:false});
    }
    out
}
fn text_lines(c:&Ctx,text:&str,width:f32)->Vec<DetailLine> {
    let mut out=Vec::new();
    for para in text.lines() {
        let lines=c.lines(1,para,Some(width));
        if lines.is_empty() { out.push(DetailLine{line:None,mark:Mark::None,done:false}); }
        else { out.extend(lines.into_iter().map(|line|DetailLine{line:Some(line),mark:Mark::None,done:false})); }
    }
    out
}
fn scroll_extent(total:f32,height:f32)->f32 { (total-height).max(0.0) }
fn detail_lines(p:&mut ChildSpawnerCommands,c:&mut Ctx,bounds:Rect,lines:&[DetailLine],first:f32)->f32 {
    let pitch=c.line_height(1)+4.0;
    let total=pitch*lines.len() as f32;
    let height=bounds.height();
    let max=scroll_extent(total,height);
    let first=first.clamp(0.0,max);
    p.spawn((Node{overflow:Overflow::clip(),..at(bounds.min.x,bounds.min.y,bounds.width(),height)},Pickable::IGNORE)).with_children(|p|{
        for (i,l) in lines.iter().enumerate() {
            let y=i as f32*pitch-first;
            if y+pitch<=0.0 || y>=height { continue; }
            let ink=if l.done {c.bright().with_alpha(DONE_ALPHA)} else {c.bright()};
            if !matches!(l.mark,Mark::None) {
                c.boxed(p,Rect::new(4.0,y+5.0,17.0,y+18.0),ink,matches!(l.mark,Mark::Filled).then_some(ink));
            }
            if let Some(line)=&l.line { c.set(p,1,line,24.0,y,Align::Left,ink); }
        }
        if max>0.0 {
            let x=bounds.width()-SCROLLBAR;
            scroll_bar(p,c,x,height,first/total,height/total);
            bar_hits(p,bar_spots(x,height,first/total,height/total,total/bar_run(height)));
        }
    });
    max
}

pub(super) fn show(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View) {
    let Body::List{rows,first,right,..}=&v.body else { return; };
    rail(p,c,if v.tab==QUESTS {Destination::Quests} else {Destination::Notes});
    records(p,c,st,v,rows,*first);
    panel(p,c,DETAIL,if v.tab==QUESTS {"QUEST DETAIL"} else {"RECORD DETAIL"});
    let selected=rows.get(st.sel[v.tab]);
    if let Some(r)=selected { label(p,c,&r.text,Rect::new(481.0,85.0,897.0,119.0),Align::Left,c.bright()); }
    let action_count = actions(p,c,st,v,selected,right);
    st.text_max=0.0;
    st.pane_rect=None;
    st.pane_page=None;
    let (heading_rect, bounds) = detail_layout(action_count);
    let heading=match right { Right::Objectives{..}=>"OBJECTIVES / LOG",Right::Text{..}=>"TEXT",Right::Image(_)=>"IMAGE",Right::Audio{..}=>"HOLOTAPE",_=>"" };
    label(p,c,heading,heading_rect,Align::Left,c.bright());
    match right {
        Right::Objectives{rows,first}=>{
            let lines=objective_lines(c,rows,bounds.width()-SCROLLBAR-32.0);
            st.text_max=detail_lines(p,c,bounds,&lines,*first);
            st.pane_rect=Some(bounds);
            st.pane_page=Some(bounds.height());
        },
        Right::Text{text,first}=>{
            let lines=text_lines(c,text,bounds.width()-SCROLLBAR-32.0);
            st.text_max=detail_lines(p,c,bounds,&lines,*first);
            st.pane_rect=Some(bounds);
            st.pane_page=Some(bounds.height());
        },
        Right::Image(path)=>{
            if let Some(size)=c.picture_size(path).filter(|s|s.x>0.0 && s.y>0.0) {
                let size=size*(bounds.width()/size.x).min(bounds.height()/size.y);
                let r=Rect::from_center_size(bounds.center(),size);
                c.image(p,path,at(r.min.x,r.min.y,r.width(),r.height()),c.bright());
            }
        },
        Right::Audio{left,played}=>audio_meter(p,c,bounds.min,*left,*played),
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
    fn unfiltered_data_detail_scroll_extent() {
        assert_eq!(scroll_extent(900.0,370.0),530.0);
        assert_eq!(scroll_extent(100.0,370.0),0.0);
    }
    #[test]
    fn unfiltered_data_last_page_keeps_full_scroll_capacity() {
        assert_eq!(ROW_CAPACITY,8);
        assert_eq!(visible_rows(13,11),2);
        assert_eq!(visible_rows(13,5),ROW_CAPACITY);
        assert_eq!(visible_rows(0,0),0);
    }
    #[test]
    fn unfiltered_data_action_rects_and_detail_do_not_overlap() {
        for count in 0..=4 {
            let (heading, detail) = detail_layout(count);
            for i in 0..count {
                let button = action_rect(i);
                assert!(button.max.y < heading.min.y);
                assert!(button.min.x >= DETAIL.min.x && button.max.x <= DETAIL.max.x);
                if i > 0 { assert!(action_rect(i - 1).max.y < button.min.y); }
            }
            assert!(heading.max.y < detail.min.y);
            assert!(detail.height() > 0.0 && detail.max.y < DETAIL.max.y);
        }
        assert_eq!(action_rect(0).height(), 36.0);
    }
    #[test]
    fn unfiltered_data_panels_fit() {
        let panels=[RAIL,RECORDS,DETAIL];
        assert!(panels.windows(2).all(|p| p[0].max.x<p[1].min.x));
        const { assert!(LIST_TOP+LIST_HEIGHT<=RECORDS.max.y); }
    }
}
