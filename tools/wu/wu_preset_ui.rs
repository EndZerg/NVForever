//! Native named Bodycam snapshots. Names are taken from the clipboard only when
//! the player explicitly selects Rename. Import/export uses Windows file dialogs.
use bevy::prelude::*;
use nvf_play::settings::{add_choice_list, ChoiceList, Setting};
use crate::{player_body::PlayerBody,tactical_bodycam::Config,wu_preset_core::Presets};
#[derive(Resource,Default)]
struct Bank(Presets);
fn names(w:&World)->Vec<String>{
    let mut v=vec!["Manage presets".to_string(),"Restore v0.2 default".to_string()];
    for (i,s) in w.resource::<Bank>().0.slots.iter().enumerate(){
        let occupied=s.is_some();
        v.push(format!("{} slot {}",if occupied{"Overwrite"}else{"Save"},i+1));
        if occupied{
            for action in ["Load","Rename from clipboard","Delete"] {v.push(format!("{action} slot {}",i+1));}
            #[cfg(windows)]
            v.push(format!("Export slot {}",i+1));
        }
        #[cfg(windows)]
        v.push(format!("Import slot {}",i+1));
    }
    v
}
fn label(w:&World,choice:&str)->String {
    let Some((_,index))=choice.rsplit_once(" slot ")else{return choice.to_string()};
    let Some(i)=index.parse::<usize>().ok().and_then(|i|i.checked_sub(1)).filter(|&i|i<3)else{return choice.to_string()};
    let name=w.resource::<Bank>().0.name(i).map(str::to_string).unwrap_or_else(||"Empty".to_string());
    format!("{choice} - {name}")
}
fn snapshot(w:&World)->Config {
    let b=w.resource::<PlayerBody>();let mut c=b.bodycam_config;
    c.enabled=b.tactical_bodycam; c.pitch=c.pitch.min(5.0_f32.to_radians());c
}
fn apply(w:&mut World,c:Config){
    let mut b=w.resource_mut::<PlayerBody>(); b.bodycam_config=c; b.tactical_bodycam=b.tactical_bodycam_installed && c.enabled;
}
#[cfg(windows)]
fn export_file(w:&World,i:usize)->bool {
    use std::io::Write;
    let Some(text)=w.resource::<Bank>().0.export_slot(i)else{return false};
    let filename=format!("{}.wupreset",w.resource::<Bank>().0.name(i).unwrap_or("WU preset"));
    let Some(path)=rfd::FileDialog::new().add_filter("WU preset",&["wupreset"]).set_file_name(filename).save_file()else{return false};
    // Export only to a new file. Never silently replace an existing user's file.
    match std::fs::OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut f)=>f.write_all(text.as_bytes()).is_ok(),
        Err(_)=>false,
    }
}
#[cfg(windows)]
fn import_file(w:&mut World,i:usize)->bool {
    use std::io::Read;
    let Some(path)=rfd::FileDialog::new().add_filter("WU preset",&["wupreset"]).pick_file()else{return false};
    let Ok(f)=std::fs::File::open(path)else{return false};
    let mut text=String::new();
    if f.take(4097).read_to_string(&mut text).is_err()||text.len()>4096{return false}
    w.resource_mut::<Bank>().0.import_slot(i,&text)
}
fn pick(w:&mut World,name:&str)->bool{
    if name=="Restore v0.2 default"{apply(w,Config::default());return true}
    let Some((action,index))=name.rsplit_once(" slot ") else{return false};
    let Some(i)=index.parse::<usize>().ok().and_then(|i|i.checked_sub(1)).filter(|&i|i<3) else{return false};
    match action {
        "Save"|"Overwrite"=>{let c=snapshot(w);w.resource_mut::<Bank>().0.save_slot(i,c)}
        "Load"=>{let c=w.resource::<Bank>().0.slots[i];if let Some(c)=c{apply(w,c);true}else{false}}
        "Rename from clipboard"=>{
            let Some(name)=nvf_play::clipboard::read_text()else{return false};
            // No clipboard content is logged. A name is a single, bounded ASCII line.
            w.resource_mut::<Bank>().0.rename(i,name.trim())
        }
        "Delete"=>w.resource_mut::<Bank>().0.remove(i),
        #[cfg(windows)]
        "Export"=>export_file(w,i),
        #[cfg(windows)]
        "Import"=>import_file(w,i),
        _=>false,
    }
}
pub fn register(app:&mut App){
    app.init_resource::<Bank>();
    add_choice_list(app,Setting{key:"wu-presets",group:"Display",label:"Bodycam presets",note:"Save, overwrite, load, rename or delete three custom snapshots; restore the original v0.2 camera.",switches:"",get:|_|false,set:|_,_|{},slider:None},
        ChoiceList{names,chosen:|_|"Manage presets".to_string(),pick,save:|w|w.resource::<Bank>().0.encode(),
        load:|w,t|{if let Some(p)=Presets::decode(t){w.resource_mut::<Bank>().0=p;true}else{false}},ask_keep:false});
    nvf_play::settings::set_choice_labels(app,"wu-presets",label);
    nvf_play::settings::set_note_now(app,"wu-presets",|_|Some("Copy a name (1-32 letters, numbers, spaces, _ or -), then choose Rename. On Windows export/import .wupreset files. Import replaces its selected slot; export requires a new file.".into()));
    nvf_play::settings::set_choice_action(app,"wu-presets",|n|n.starts_with("Export slot "));
}
