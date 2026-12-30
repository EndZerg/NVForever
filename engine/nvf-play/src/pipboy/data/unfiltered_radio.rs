//! Native RADIO UI over the original receiver and station list. No alternate tuner.
use super::*;
use super::unfiltered_data::{label,panel,record_hit};

const LIST_PANEL:Rect=Rect{min:Vec2::new(50.0,50.0),max:Vec2::new(418.0,595.0)};
const INFO:Rect=Rect{min:Vec2::new(426.0,50.0),max:Vec2::new(905.0,595.0)};
const SLIDER:Rect=Rect{min:Vec2::new(490.0,419.0),max:Vec2::new(841.0,449.0)};
const TOP:f32=91.0;
const PITCH:f32=48.0;
const ROWS:usize=10;

#[derive(Default,Clone,PartialEq,Eq)]
pub(super) struct Snapshot {
    stations:Vec<(u32,Option<bool>)>,
    playing:Option<u32>,
    on:bool,
    pub(super) volume:Option<(u8,bool)>,
}
pub(super) fn snapshot(l:&Lists,game:&Game)->Snapshot {
    let radio=game.radio.as_deref();
    let on=radio.is_some_and(|r|r.tuned_codemod_station.is_some()) ||
        game.script.as_ref().and_then(|s|s.rt.as_ref()).is_some_and(|r|r.game.radio.pipboy.on);
    Snapshot {stations:l.stations.iter().map(|(id,_)|(*id,radio.and_then(|r|r.pipboy_receives(*id)))).collect(),
        playing:l.playing,on,volume:None}
}
pub(super) fn power_off(game:&mut Game) {
    if let Some(r)=game.radio.as_deref_mut() {r.tune_codemod_station(None);}
    if let Some(rt)=game.script.as_mut().and_then(|s|s.rt.as_mut()) {rt.game.radio.pipboy.on=false;}
}

#[derive(Component,Clone,Copy)]
enum StationAction {Tune(u32),Off}
fn station_click(e:On<PointerClick>,q:Query<&StationAction>,mut state:ResMut<DataState>,pip:Res<PipBoy>,keys:Res<super::super::KeysTaken>) {
    if e.button!=PointerButton::Primary || !state.native_radio || state.has_popup() || !pip.open() || pip.live || pip.page!=Page::Data || pip.tab()!=RADIO || keys.taken() {return;}
    if let Ok(action)=q.get(e.entity) {
        match *action {
            StationAction::Tune(id)=>state.acts.push(Act::UseRecord(RADIO,id)),
            StationAction::Off=>state.acts.push(Act::RadioOff),
        }
    }
}

#[derive(Component,Clone,Copy)]
enum VolumeEdit {Set(u8),Step(i32),Mute}
impl VolumeEdit {
    fn apply(self,world:&mut World) {
        let permitted=world.get_resource::<PipBoy>().is_some_and(|p|p.open() && !p.live && p.page==Page::Data && p.tab()==RADIO)
            && world.get_resource::<DataState>().is_some_and(|s|s.native_radio && !s.has_popup())
            && world.get_resource::<super::super::unfiltered::Options>().is_some_and(|o|o.enabled)
            && !world.get_resource::<super::super::KeysTaken>().is_some_and(|k|k.taken())
            && !world.get_resource::<crate::pause::Paused>().is_some_and(|p|p.0)
            && !world.get_resource::<crate::lobby::CoopSwitch>().is_some_and(|c|c.on);
        if !permitted || !world.contains_resource::<crate::audio_out::SoundVolumes>() {return;}
        let key=if matches!(self,Self::Mute) {"pipboy-radio-muted"} else {"volume-pipboy-radio"};
        let Some(i)=world.get_resource::<crate::settings::Settings>().and_then(|s|s.index(key)) else {return;};
        match self {
            Self::Set(n)=>{crate::settings::set_slider(world,i,f32::from(n)/100.0);}
            Self::Step(n)=>{crate::settings::step_slider(world,i,n);}
            Self::Mute=>{crate::settings::flip(world,i);}
        }
    }
}
fn volume_click(e:On<PointerClick>,q:Query<&VolumeEdit>,mut commands:Commands) {
    if e.button!=PointerButton::Primary {return;}
    if let Ok(&edit)=q.get(e.entity) {commands.queue(move |world:&mut World|edit.apply(world));}
}
fn slider_step(x:f32)->u8 {
    (((x-SLIDER.min.x)/SLIDER.width()).clamp(0.0,1.0)*20.0).round() as u8*5
}
// Capture mouse movement in canvas units instead of a Bevy entity drag: redraw
// replaces the slider's nodes. Settings write only on a changed, quantized step.
pub(super) fn drag_volume(st:&mut DataState,pointer:Option<Vec2>,pressed:bool,held:bool,available:bool,commands:&mut Commands) {
    if !available || st.has_popup() || !held {st.radio_drag=None;return;}
    if pressed {
        st.radio_drag=pointer.filter(|p|SLIDER.contains(*p)).map(|_|255);
    }
    if let Some((old,p))=st.radio_drag.zip(pointer) {
        let next=slider_step(p.x);
        if next!=old {
            st.radio_drag=Some(next);
            commands.queue(move |world:&mut World|VolumeEdit::Set(next).apply(world));
        }
    }
}
fn control(p:&mut ChildSpawnerCommands,c:&mut Ctx,r:Rect,text:&str,edit:VolumeEdit) {
    let bright=c.bright();
    c.boxed(p,r,amber(LINE),Some(amber(40.0).with_alpha(0.35)));
    label(p,c,text,r,Align::Centre,bright);
    p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),edit,Pickable::default())).observe(volume_click);
}
fn station_control(p:&mut ChildSpawnerCommands,c:&mut Ctx,r:Rect,text:&str,action:StationAction) {
    let bright=c.bright();
    c.boxed(p,r,amber(LINE),Some(amber(40.0).with_alpha(0.35)));
    label(p,c,text,r,Align::Centre,bright);
    p.spawn((at(r.min.x,r.min.y,r.width(),r.height()),action,Pickable::default())).observe(station_click);
}
fn reception(v:Option<bool>)->&'static str {
    match v {Some(true)=>"In range",Some(false)=>"Out of range",None=>"Signal unknown"}
}
pub(super) fn show(p:&mut ChildSpawnerCommands,c:&mut Ctx,st:&mut DataState,v:&View) {
    let Body::List{rows,first,..}=&v.body else {return;};
    let snap=&st.radio_snapshot;
    let bright=c.bright();
    panel(p,c,LIST_PANEL,"STATIONS");
    panel(p,c,INFO,"RADIO");
    st.fit[RADIO]=ROWS;
    let fit=rows.len().saturating_sub(*first).min(ROWS);
    for (i,row) in rows.iter().enumerate().skip(*first).take(ROWS) {
        let y=TOP+(i-*first) as f32*PITCH;
        let r=Rect::new(85.0,y,412.0,y+PITCH-2.0);
        if i==st.sel[RADIO] {c.boxed(p,r,bright,Some(amber(50.0).with_alpha(0.4)));}
        else {c.line(p,r.min.x,r.max.y,r.width(),1.0,amber(55.0));}
        let Some(&(id,signal))=snap.stations.get(i) else {continue;};
        if snap.playing==Some(id) {c.line(p,88.0,y+5.0,3.0,PITCH-12.0,bright);}
        label(p,c,&row.text,Rect::new(97.0,y+2.0,407.0,y+24.0),Align::Left,bright);
        label(p,c,reception(signal),Rect::new(97.0,y+25.0,407.0,y+43.0),Align::Left,amber(175.0));
        record_hit(p,r,RADIO,id);
    }
    if rows.is_empty(){label(p,c,"No stations listed",Rect::new(58.0,132.0,410.0,166.0),Align::Centre,bright);}
    if !rows.is_empty() && (*first>0 || *first+fit<rows.len()) {
        let origin=Vec2::new(51.0,TOP);
        let height=ROWS as f32*PITCH;
        let from=*first as f32/rows.len() as f32;
        let part=fit as f32/rows.len() as f32;
        p.spawn((at(origin.x,origin.y,SCROLLBAR,height),Pickable::IGNORE)).with_children(|p|{
            scroll_bar(p,c,0.0,height,from,part);
            let (top,h)=bar_marker(height,from,part);
            let (tt,tb)=bar_track(height);
            super::super::scrollbar::hits(p,Page::Data,RADIO,Rect::new(0.0,0.0,SCROLLBAR,height),Rect::new(0.0,tt,SCROLLBAR,tb),Rect::new(0.0,top,SCROLLBAR,(top+h).min(tb)),origin);
        });
    }
    label(p,c,if snap.on {"RADIO ON"} else {"RADIO OFF"},Rect::new(439.0,88.0,891.0,120.0),Align::Left,bright);
    let tuned=snap.playing.and_then(|id|snap.stations.iter().position(|s|s.0==id)).and_then(|i|rows.get(i));
    if let Some(row)=tuned {label(p,c,&format!("Tuned: {}",row.text),Rect::new(439.0,123.0,891.0,153.0),Align::Left,bright);}
    else if snap.on {label(p,c,"Tuned station not listed",Rect::new(439.0,123.0,891.0,153.0),Align::Left,amber(175.0));}
    c.line(p,439.0,164.0,452.0,1.0,amber(LINE));
    label(p,c,"SELECTED STATION",Rect::new(439.0,174.0,891.0,200.0),Align::Left,amber(175.0));
    if let Some((row,&(id,signal)))=rows.get(st.sel[RADIO]).zip(snap.stations.get(st.sel[RADIO])) {
        label(p,c,&row.text,Rect::new(439.0,203.0,891.0,240.0),Align::Left,bright);
        label(p,c,reception(signal),Rect::new(439.0,243.0,891.0,271.0),Align::Left,bright);
        if snap.playing!=Some(id) {station_control(p,c,Rect::new(439.0,283.0,660.0,322.0),"TUNE",StationAction::Tune(id));}
        else {label(p,c,"CURRENT STATION",Rect::new(439.0,283.0,660.0,322.0),Align::Centre,amber(175.0));}
    }
    if snap.on {station_control(p,c,Rect::new(670.0,283.0,891.0,322.0),"RADIO OFF",StationAction::Off);}
    c.line(p,439.0,344.0,452.0,1.0,amber(LINE));
    label(p,c,"PIP-BOY VOLUME",Rect::new(439.0,355.0,891.0,383.0),Align::Left,bright);
    if let Some((volume,muted))=snap.volume {
        label(p,c,&format!("{volume}%{}",if muted {"  MUTED"} else {""}),Rect::new(439.0,385.0,891.0,412.0),Align::Centre,bright);
        control(p,c,Rect::new(439.0,419.0,484.0,449.0),"-",VolumeEdit::Step(-1));
        control(p,c,Rect::new(847.0,419.0,891.0,449.0),"+",VolumeEdit::Step(1));
        c.boxed(p,SLIDER,amber(LINE),None);
        for i in 0..20 {
            let x=SLIDER.min.x+2.0+i as f32*(SLIDER.width()-4.0)/20.0;
            let w=(SLIDER.width()-4.0)/20.0-2.0;
            c.line(p,x,SLIDER.min.y+3.0,w,SLIDER.height()-6.0,if (i+1)*5<=usize::from(volume) {bright} else {amber(55.0)});
        }
        // Click/touch targets use the same rounded quantization as mouse drag.
        for i in 0..=20 {
            let step=SLIDER.width()/20.0;
            let x=SLIDER.min.x+i as f32*step;
            let left=(x-step/2.0).max(SLIDER.min.x);
            let right=(x+step/2.0).min(SLIDER.max.x);
            p.spawn((at(left,SLIDER.min.y,right-left,SLIDER.height()),VolumeEdit::Set(i*5),Pickable::default())).observe(volume_click);
        }
        control(p,c,Rect::new(439.0,465.0,891.0,505.0),if muted {"UNMUTE"} else {"MUTE"},VolumeEdit::Mute);
        label(p,c,"Personal receiver only",Rect::new(439.0,518.0,891.0,546.0),Align::Centre,amber(175.0));
    } else {label(p,c,"Volume settings unavailable",Rect::new(439.0,385.0,891.0,415.0),Align::Left,amber(175.0));}
    // Native row selection and keyboard/controller tuning still use take_input.
    st.button_rects=(RADIO,Vec::new());
    c.line(p,50.0,601.0,855.0,1.0,amber(LINE));
    label(p,c,&v.when,Rect::new(50.0,605.0,440.0,631.0),Align::Left,bright);
    label(p,c,&v.place,Rect::new(510.0,605.0,905.0,631.0),Align::Right,bright);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unfiltered_radio_slider_quantizes_and_clamps() {
        assert_eq!(slider_step(SLIDER.min.x-100.0),0);
        assert_eq!(slider_step(SLIDER.center().x),50);
        assert_eq!(slider_step(SLIDER.max.x+100.0),100);
    }
    #[test]
    fn unfiltered_radio_record_guard_and_reception() {
        assert_eq!(by_record(Act::UseRecord(RADIO,42),RADIO,&[9,42]),Some(Act::Use(RADIO,1)));
        assert_eq!(by_record(Act::UseRecord(RADIO,42),RADIO,&[9]),None);
        assert_eq!(reception(None),"Signal unknown");
        assert_eq!(reception(Some(false)),"Out of range");
    }
}
