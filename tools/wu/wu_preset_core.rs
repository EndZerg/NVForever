//! Named user snapshot slots. Versioned, strict, finite, single-line encoding.
//! WU1 snapshots migrate to WU2, with no change to the immutable default.
use crate::tactical_bodycam::Config;
#[derive(Clone,Debug,Default)]
pub struct Presets {
    pub slots: [Option<Config>;3],
    names: [Option<String>;3],
}
pub fn valid_name(text:&str)->bool {
    !text.is_empty() && text.len()<=32 && text.trim()==text
        && text.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b' '|b'_'|b'-'))
}
fn default_name(i:usize)->String { format!("Preset {}",i+1) }
fn encode_config(c:Config)->String {
    format!("{},{},{},{},{},{},{},{},{}",u8::from(c.enabled),u8::from(c.directional),
        c.yaw.to_degrees(),c.pitch.to_degrees(),c.roll.to_degrees(),c.follow,c.return_scale,c.ads_enter,c.ads_exit)
}
fn decode_config(text:&str)->Option<Config> {
    let v=text.split(',').map(str::parse::<f32>).collect::<Result<Vec<_>,_>>().ok()?;
    if v.len()!=9 || !v.iter().all(|n|n.is_finite()) {return None}
    let ranges=[(0.0,1.0),(0.0,1.0),(0.0,20.0),(0.0,5.0001),(0.0,8.0001),(0.1,2.0),(0.1,3.0),(0.05,1.5),(0.05,1.5)];
    if v.iter().zip(ranges).any(|(n,(lo,hi))|*n<lo||*n>hi) || ![0.0,1.0].contains(&v[0]) || ![0.0,1.0].contains(&v[1]) {return None}
    Some(Config{enabled:v[0]==1.0,directional:v[1]==1.0,yaw:v[2].to_radians(),pitch:v[3].min(5.0).to_radians(),roll:v[4].min(8.0).to_radians(),follow:v[5],return_scale:v[6],ads_enter:v[7],ads_exit:v[8]})
}
impl Presets {
    pub fn name(&self,i:usize)->Option<&str> {
        self.names.get(i)?.as_deref()
    }
    pub fn save_slot(&mut self,i:usize,c:Config)->bool {
        if i>=3 || decode_config(&encode_config(c)).is_none(){return false}
        self.slots[i]=Some(c);
        if self.names[i].is_none(){self.names[i]=Some(default_name(i));}
        true
    }
    pub fn rename(&mut self,i:usize,name:&str)->bool {
        if i>=3 || self.slots[i].is_none() || !valid_name(name){return false}
        self.names[i]=Some(name.to_string());true
    }
    pub fn remove(&mut self,i:usize)->bool {
        if i>=3 || self.slots[i].take().is_none(){return false}
        self.names[i]=None;true
    }
    pub fn export_slot(&self,i:usize)->Option<String> {
        let c=(*self.slots.get(i)?)?;
        let name=self.name(i).map(str::to_string).unwrap_or_else(||default_name(i));
        if !valid_name(&name) || decode_config(&encode_config(c)).is_none(){return None}
        Some(format!("WU-PRESET1|{}|{}",name,encode_config(c)))
    }
    // Parse the whole record before mutating a slot. Invalid imports preserve it.
    pub fn import_slot(&mut self,i:usize,text:&str)->bool {
        if i>=3 || text.len()>4096{return false}
        let mut v=text.trim().split('|');
        if v.next()!=Some("WU-PRESET1"){return false}
        let Some(name)=v.next().filter(|n|valid_name(n))else{return false};
        let Some(c)=v.next().and_then(decode_config)else{return false};
        if v.next().is_some(){return false}
        self.slots[i]=Some(c);self.names[i]=Some(name.to_string());true
    }
    pub fn encode(&self)->String {
        let slot=|i:usize|self.slots[i].map(|c|format!("{}~{}",self.name(i).map(str::to_string).unwrap_or_else(||default_name(i)),encode_config(c))).unwrap_or_default();
        format!("WU2|{}|{}|{}",slot(0),slot(1),slot(2))
    }
    pub fn decode(text:&str)->Option<Self> {
        if text.len()>4096{return None}
        let mut p=text.split('|');
        let old=match p.next()? {"WU1"=>true,"WU2"=>false,_=>return None};
        let mut result=Self::default();
        for i in 0..3 {
            let t=p.next()?;
            if t.is_empty(){continue}
            let (name,encoded)=if old {(default_name(i),t)}else{
                let (name,encoded)=t.split_once('~')?;
                if !valid_name(name){return None}
                (name.to_string(),encoded)
            };
            result.slots[i]=Some(decode_config(encoded)?);
            result.names[i]=Some(name);
        }
        if p.next().is_some(){return None}
        Some(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip_and_empty(){
        let mut p=Presets::default(); p.slots[1]=Some(Config::default());
        let q=Presets::decode(&p.encode()).unwrap();
        assert!(q.slots[0].is_none()&&q.slots[2].is_none());
        let c=q.slots[1].unwrap();
        assert!((c.pitch.to_degrees()-5.0).abs()<0.001 && c.enabled && c.directional);
        assert_eq!(Presets::default().encode(),"WU2|||");
    }
    #[test] fn names_migrate_and_exports_roundtrip_without_overwriting_on_failure(){
        let mut bank=Presets::decode("WU1|1,1,12,5,4,1,1,0.32,0.4||").unwrap();
        assert_eq!(bank.name(0),Some("Preset 1"));
        assert!(bank.rename(0,"Wasteland Scout"));
        assert!(!bank.rename(0,"invalid|name"));
        assert_eq!(bank.name(0),Some("Wasteland Scout"));
        let export=bank.export_slot(0).unwrap();
        assert!(bank.import_slot(2,&export));
        assert_eq!(bank.name(2),Some("Wasteland Scout"));
        assert!(!bank.import_slot(2,"WU-PRESET1|bad|NaN"));
        assert_eq!(bank.name(2),Some("Wasteland Scout"));
        assert!(bank.save_slot(2,Config::default()));
        assert_eq!(bank.name(2),Some("Wasteland Scout"));
        let mut restored=Presets::decode(&bank.encode()).unwrap();
        assert_eq!(restored.name(2),Some("Wasteland Scout"));
        assert!(restored.remove(2));
        assert!(restored.name(2).is_none());
    }
    #[test] fn invalid_data_rejected(){
        for x in ["WU3|||","WU1|NaN||","WU1||||","WU2|bad;name~1,1,12,5,4,1,1,0.32,0.4||","WU1|1,1,12,10,4,1,1,0.32,0.4||","WU1|1,1,12,5,4,1,1,NaN,0.4||"]{assert!(Presets::decode(x).is_none());}
    }
}
