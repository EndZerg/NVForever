//! Paths inspected in user-provided original archives. No animation bytes are bundled.
//! These are diagnostic candidates; finding a clip does not authorize or enable a pose.
pub const PRONE_ROOT:&str=r"meshes\AnimGroupOverride\EM_Prone\_male";
pub const PRONE_MOVE_ROOT:&str=r"meshes\AnimGroupOverride\EM_Prone_Move\_male";
pub const MANTLE_BASE:&str=r"meshes\characters\_male\idleanims\Mantle\Base\SpecialIdle_ClimbUp.kf";
pub const MANTLE_LOW:&str=r"meshes\characters\_male\idleanims\Mantle\Low Obstacle\SpecialIdle_ClimbUp.kf";
pub const MANTLE_SPRINT:&str=r"meshes\characters\_male\idleanims\Mantle\Sprint\SpecialIdle_ClimbUp.kf";
pub const CLIMB_ALT:&str=r"meshes\characters\_male\idleanims\Climbing\SpecialIdle_ClimbUp.kf";

pub fn prone_path(clip:&str, locomotion:bool)->Option<String>{
    // Only a single leaf file, not a path, may come from the native clip selector.
    if !clip.to_ascii_lowercase().ends_with(".kf") || clip.len()>100 ||
        !clip.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'||c==b'.') ||
        clip.contains("..") || !clip.to_ascii_lowercase().starts_with("sneak") {return None}
    Some(format!(r"{}\{}",if locomotion{PRONE_MOVE_ROOT}else{PRONE_ROOT},clip))
}
pub fn staged_path(original:&str)->String{
    match original.strip_prefix("meshes\\"){
        Some(tail)=>format!(r"meshes\wu\movement\{}",tail),
        None=>original.to_string(),
    }
}
pub fn candidates()->Vec<(&'static str,String)>{
    let mut v=vec![
        ("vault",MANTLE_LOW.to_string()),("climb",MANTLE_BASE.to_string()),
        ("sprint-vault",MANTLE_SPRINT.to_string()),("climb-alt",CLIMB_ALT.to_string())];
    for clip in ["sneakmtidle.kf","sneak1hpaim.kf","sneak2haaim.kf","sneak2hraim.kf","sneak1hpattackright.kf","sneak1hpreloada.kf"]{
        v.push(("prone",prone_path(clip,false).unwrap()));
    }
    for clip in ["sneakmtforward.kf","sneakmtbackward.kf","sneakmtleft.kf","sneakmtright.kf"]{
        v.push(("crawl",prone_path(clip,true).unwrap()));
    }
    v
}
pub fn coverage<'a>(tracks:impl IntoIterator<Item=&'a str>,mut has:impl FnMut(&str)->bool)->(usize,usize){
    let mut total=0;let mut matched=0;
    for t in tracks {total+=1;if has(t){matched+=1;}}
    (matched,total)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn exact_paths_and_safe_leaf(){
        assert_eq!(prone_path("sneakmtidle.kf",false).unwrap(),r"meshes\AnimGroupOverride\EM_Prone\_male\sneakmtidle.kf");
        assert_eq!(candidates().len(),14);
        assert_eq!(staged_path(MANTLE_LOW),r"meshes\wu\movement\characters\_male\idleanims\Mantle\Low Obstacle\SpecialIdle_ClimbUp.kf");
        for bad in ["../sneakmtidle.kf","sneak\\file.kf","sneak..kf","mtidle.kf","sneak.txt"]{assert!(prone_path(bad,false).is_none());}
    }
    #[test] fn coverage_counts_actual_tracks(){
        assert_eq!(coverage(["Camera1st","Bip01 Pelvis","missing"],|t|t!="missing"),(2,3));
        assert_eq!(coverage(std::iter::empty(),|_|true),(0,0));
    }
}
