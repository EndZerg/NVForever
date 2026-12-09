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
/// Resolve only a verified, user-local prone namespace. No standing/crouch
/// fallback for body or weapon actions. Locomotion and action clips differ.
pub fn prone_candidates(clip:&str,moving:bool,armed:bool)->Vec<String>{
    let Some(main)=prone_path(clip,false)else{return Vec::new()};
    if !moving{return vec![staged_path(&main)]}
    if armed{
        // EM_Prone includes directional weapon motion; the alternative
        // weapon 360 set is also present in the inspected source archive.
        vec![staged_path(&main),staged_path(&format!(r"meshes\AnimGroupOverride\EM_Prone_Move360Weap\_male\{}",clip))]
    }else{
        vec![staged_path(&prone_path(clip,true).unwrap()),staged_path(&main)]
    }
}
pub fn supported_prone_weapon(prefix:&str)->bool{
    matches!(prefix,"1hp"|"2hr"|"2ha")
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
    #[test] fn weapon_paths_never_fall_back_to_standing(){
        assert_eq!(prone_candidates("sneak1hpaimis.kf",false,true),
            vec![staged_path(&prone_path("sneak1hpaimis.kf",false).unwrap())]);
        assert!(prone_candidates("1hpaim.kf",false,true).is_empty());
        let p=prone_candidates("sneak2hrforward.kf",true,true);
        assert_eq!(p.len(),2);
        assert!(p[1].contains("EM_Prone_Move360Weap"));
        assert!(supported_prone_weapon("1hp"));
        assert!(!supported_prone_weapon("2hh"));
    }
    #[test] fn coverage_counts_actual_tracks(){
        assert_eq!(coverage(["Camera1st","Bip01 Pelvis","missing"],|t|t!="missing"),(2,3));
        assert_eq!(coverage(std::iter::empty(),|_|true),(0,0));
    }
}
