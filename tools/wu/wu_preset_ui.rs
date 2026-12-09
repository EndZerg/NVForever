//! Native setting list with save/load/delete of three snapshots; stored with the
//! other native settings, so MO2 module assets are never written.
use bevy::prelude::*;
use nvf_play::settings::{add_choice_list, ChoiceList, Setting};
use crate::{player_body::PlayerBody,tactical_bodycam::Config,wu_preset_core::Presets};
#[derive(Resource, Default)]
struct Bank(Presets);
fn names(w:&World)->Vec<String>{
    let mut v=vec!["Manage presets".to_string(),"Restore v0.2 default".to_string()];
    for (i,s) in w.resource::<Bank>().0.slots.iter().enumerate(){
        v.push(format!("Save slot {}",i+1));
        if s.is_some(){v.push(format!("Load slot {}",i+1));v.push(format!("Delete slot {}",i+1));}
    }
    v
}
fn snapshot(w:&World)->Config {
    let b=w.resource::<PlayerBody>();let mut c=b.bodycam_config;
    c.enabled=b.tactical_bodycam; c.pitch=c.pitch.min(5.0_f32.to_radians());c
}
fn apply(w:&mut World,c:Config){
    let mut b=w.resource_mut::<PlayerBody>(); b.bodycam_config=c; b.tactical_bodycam=b.tactical_bodycam_installed && c.enabled;
}
fn pick(w:&mut World,name:&str)->bool{
    if name=="Restore v0.2 default"{apply(w,Config::default());return true}
    let Some((action,index))=name.rsplit_once(" slot ") else{return false};
    let Some(i)=index.parse::<usize>().ok().and_then(|i|i.checked_sub(1)).filter(|&i|i<3) else{return false};
    match action {
        "Save"=>{let c=snapshot(w);w.resource_mut::<Bank>().0.slots[i]=Some(c);true}
        "Load"=>{let c=w.resource::<Bank>().0.slots[i];if let Some(c)=c{apply(w,c);true}else{false}}
        "Delete"=>w.resource_mut::<Bank>().0.slots[i].take().is_some(),
        _=>false,
    }
}
pub fn register(app:&mut App){
    app.init_resource::<Bank>();
    add_choice_list(app,Setting{key:"wu-presets",group:"Display",label:"Bodycam presets",note:"Save, load or delete three custom snapshots; restore the original v0.2 camera.",switches:"",get:|_|false,set:|_,_|{},slider:None},
        ChoiceList{names,chosen:|_|"Manage presets".to_string(),pick,save:|w|w.resource::<Bank>().0.encode(),
        load:|w,t|{if let Some(p)=Presets::decode(t){w.resource_mut::<Bank>().0=p;true}else{false}},ask_keep:false});
}
