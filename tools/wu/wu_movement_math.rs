//! Pure WU movement tuning. Values are game-design placeholders, not real-world data.
pub fn crouch_factor(enabled: bool, grounded: bool, swimming: bool, sneaking: bool, factor: f32) -> f32 {
    if enabled && grounded && !swimming && sneaking { finite(factor, 0.1, 1.0, 1.0) } else { 1.0 }
}
/// Additional prone stability, on top of the selected native crouch factor.
/// Disabled or non-grounded prone leaves the base (accepted) stance unchanged.
pub fn prone_factor(base:f32,enabled:bool,grounded:bool,swimming:bool,prone:bool,factor:f32)->f32{
    if enabled&&grounded&&!swimming&&prone {
        base*finite(factor,0.1,1.0,1.0)
    }else{base}
}
fn finite(value: f32, low: f32, high: f32, fallback: f32) -> f32 {
    if value.is_finite() { value.clamp(low, high) } else { fallback }
}
pub fn load_ratio(weight: f64, capacity: f64) -> f32 {
    if !weight.is_finite() || !capacity.is_finite() || capacity <= 0.0 { return 0.0; }
    (weight / capacity).clamp(0.0, 1.0) as f32
}
pub fn load_factors(enabled: bool, ratio: f32, max_slowdown: f32, max_extra_ap: f32) -> (f32, f32) {
    if !enabled { return (1.0, 1.0); }
    let r = finite(ratio, 0.0, 1.0, 0.0);
    (1.0 - r * finite(max_slowdown, 0.0, 0.6, 0.0), 1.0 + r * finite(max_extra_ap, 0.0, 2.0, 0.0))
}
/// Only grounded locomotion is modified. Action sounds (shots, impacts) are
/// deliberately outside this factor. Sprint blends with the native eased share.
pub fn movement_noise(enabled: bool, grounded: bool, swimming: bool, sneaking: bool,
    sprint_share: f32, crouch: f32, sprint: f32) -> f32 {
    if !enabled || !grounded || swimming { return 1.0; }
    let crouch = finite(crouch, 0.1, 1.0, 1.0);
    let sprint = finite(sprint, 1.0, 3.0, 1.0);
    if sneaking { return crouch; }
    1.0 + finite(sprint_share, 0.0, 1.0, 0.0) * (sprint - 1.0)
}
/// Extra acceleration/braking time for a worn powered suit, based on the
/// suit's actual item mass (not its load-order slot or hardcoded FormID).
/// The scale and reference mass are provisional tuning, not original WU balance.
pub fn armor_inertia(enabled:bool,suit_weight:f32,max_extra:f32)->f32{
    if !enabled{return 1.0;}
    let mass=finite(suit_weight,0.0,100.0,0.0)/100.0;
    1.0+mass*finite(max_extra,0.0,1.0,0.0)
}
/// User-defined per-suit motion profile. No hardcoded final balance or load-order
/// dependent FormID: an editor ID and the plugin-local record number form the key.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ArmorProfile{pub pace:f32,pub ap:f32,pub follow:f32,pub inertia:f32}
impl ArmorProfile{
    pub fn valid(self)->bool{
        (0.5..=1.0).contains(&self.pace)&&(0.2..=1.0).contains(&self.ap)
            &&(0.2..=1.0).contains(&self.follow)&&(0.0..=1.0).contains(&self.inertia)
    }
}
pub fn suit_key(id:u32,edid:&str)->Option<String>{
    if !valid_suit_edid(edid){return None}
    Some(format!("{}:{:06x}",edid.to_ascii_lowercase(),id&0x00ff_ffff))
}
fn valid_suit_edid(s:&str)->bool{
    !s.is_empty()&&s.len()<=96&&s.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'_'|b'-'|b'.'))
}
fn valid_suit_key(s:&str)->bool{
    s.split_once(':').is_some_and(|(edid,id)|valid_suit_edid(edid)&&edid==edid.to_ascii_lowercase()
        &&id.len()==6&&id.bytes().all(|c|c.is_ascii_hexdigit()))
}
#[derive(Clone,Debug,Default)]
pub struct ArmorProfiles(std::collections::BTreeMap<String,ArmorProfile>);
impl ArmorProfiles{
    pub fn get(&self,key:&str)->Option<ArmorProfile>{self.0.get(key).copied()}
    pub fn put(&mut self,key:String,p:ArmorProfile)->bool{
        if !valid_suit_key(&key)||!p.valid()||(!self.0.contains_key(&key)&&self.0.len()>=128){return false}
        self.0.insert(key,p);true
    }
    pub fn remove(&mut self,key:&str)->bool{self.0.remove(key).is_some()}
    pub fn encode(&self)->String{
        let mut s=String::from("WU-PA1");
        for (key,p) in &self.0{s.push_str(&format!("|{key},{},{},{},{}",p.pace,p.ap,p.follow,p.inertia));}
        s
    }
    pub fn decode(s:&str)->Option<Self>{
        if s.len()>32768{return None}
        let mut parts=s.split('|');
        if parts.next()!=Some("WU-PA1"){return None}
        let mut result=Self::default();
        for row in parts{
            let mut fields=row.split(',');
            let key=fields.next()?.to_string();
            let p=ArmorProfile{pace:fields.next()?.parse().ok()?,ap:fields.next()?.parse().ok()?,
                follow:fields.next()?.parse().ok()?,inertia:fields.next()?.parse().ok()?};
            if fields.next().is_some()||result.get(&key).is_some()||!result.put(key,p){return None}
        }
        Some(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn crouch_is_contextual() {
        assert_eq!(crouch_factor(true,true,false,true,0.75),0.75);
        for (on,ground,swim,sneak) in [(false,true,false,true),(true,false,false,true),(true,true,true,true),(true,true,false,false)] {
            assert_eq!(crouch_factor(on,ground,swim,sneak,0.75),1.0);
        }
        assert_eq!(crouch_factor(true,true,false,true,f32::NAN),1.0);
    }
    #[test] fn prone_stability_never_changes_other_stances(){
        assert!((prone_factor(0.75,true,true,false,true,0.7)-0.525).abs()<1e-6);
        for (on,g,sw,p) in [(false,true,false,true),(true,false,false,true),(true,true,true,true),(true,true,false,false)]{
            assert_eq!(prone_factor(0.75,on,g,sw,p,0.7),0.75);
        }
        assert_eq!(prone_factor(0.75,true,true,false,true,f32::NAN),0.75);
    }
    #[test] fn noise_is_opt_in_contextual_and_bounded() {
        let factor = |on, ground, swim, sneak, share| movement_noise(on,ground,swim,sneak,share,0.65,1.4);
        assert_eq!(factor(false,true,false,true,1.0),1.0);
        assert_eq!(factor(true,false,false,true,1.0),1.0);
        assert_eq!(factor(true,true,true,true,1.0),1.0);
        assert_eq!(factor(true,true,false,true,1.0),0.65);
        assert_eq!(factor(true,true,false,false,0.0),1.0);
        assert!((factor(true,true,false,false,0.5)-1.2).abs()<1e-5);
        assert_eq!(factor(true,true,false,false,f32::NAN),1.0);
        assert_eq!(movement_noise(true,true,false,true,0.0,f32::NAN,1.0),1.0);
    }
    #[test] fn armor_inertia_uses_real_mass_and_safe_fallback(){
        assert_eq!(armor_inertia(false,100.0,0.5),1.0);
        assert_eq!(armor_inertia(true,50.0,0.5),1.25);
        assert_eq!(armor_inertia(true,100.0,0.5),1.5);
        assert_eq!(armor_inertia(true,200.0,0.5),1.5);
        assert_eq!(armor_inertia(true,f32::NAN,0.5),1.0);
        assert_eq!(armor_inertia(true,50.0,f32::NAN),1.0);
    }
    #[test] fn suit_profiles_are_stable_bounded_and_roundtrip(){
        let a=suit_key(0x03001234,"ArmorT51b").unwrap();
        assert_eq!(a,suit_key(0x07001234,"armort51b").unwrap());
        assert_ne!(a,suit_key(0x03001235,"ArmorT51b").unwrap());
        assert!(suit_key(1,"bad|key").is_none());
        let p=ArmorProfile{pace:0.91,ap:0.72,follow:0.83,inertia:0.46};
        let mut bank=ArmorProfiles::default();
        assert!(bank.put(a.clone(),p));
        assert_eq!(ArmorProfiles::decode(&bank.encode()).unwrap().get(&a),Some(p));
        assert!(!bank.put(a.clone(),ArmorProfile{pace:f32::NAN,..p}));
        assert_eq!(bank.get(&a),Some(p));
        assert!(ArmorProfiles::decode("WU-PA1|bad,0.9,0.8,0.8,0.5").is_none());
        assert!(ArmorProfiles::decode("WU-PA1|armort51b:001234,NaN,0.8,0.8,0.5").is_none());
        assert!(bank.remove(&a));assert!(bank.get(&a).is_none());
    }
    #[test] fn load_is_bounded_and_opt_in() {
        assert_eq!(load_ratio(50.0,100.0),0.5);
        assert_eq!(load_ratio(200.0,100.0),1.0);
        assert_eq!(load_ratio(10.0,0.0),0.0);
        assert_eq!(load_ratio(f64::NAN,100.0),0.0);
        assert_eq!(load_factors(false,1.0,0.3,0.5),(1.0,1.0));
        assert_eq!(load_factors(true,0.0,0.3,0.5),(1.0,1.0));
        assert_eq!(load_factors(true,1.0,0.3,0.5),(0.7,1.5));
        assert_eq!(load_factors(true,f32::NAN,0.3,0.5),(1.0,1.0));
    }
}
