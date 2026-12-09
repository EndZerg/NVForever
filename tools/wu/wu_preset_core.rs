//! Three user snapshot slots. Versioned, strict, finite, single-line encoding for the
//! native INI. No arbitrary file paths, and no default profile mutation.
use crate::tactical_bodycam::Config;
#[derive(Clone,Copy,Debug,Default)]
pub struct Presets { pub slots: [Option<Config>;3] }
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
    pub fn encode(&self)->String {
        format!("WU1|{}|{}|{}",self.slots[0].map(encode_config).unwrap_or_default(),self.slots[1].map(encode_config).unwrap_or_default(),self.slots[2].map(encode_config).unwrap_or_default())
    }
    pub fn decode(text:&str)->Option<Self> {
        if text.len()>1024 {return None}
        let mut p=text.split('|');
        if p.next()? != "WU1" {return None}
        let mut slots=[None;3];
        for s in &mut slots {
            let t=p.next()?;
            if !t.is_empty(){*s=Some(decode_config(t)?);}
        }
        if p.next().is_some(){return None}
        Some(Self{slots})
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
        assert_eq!(Presets::default().encode(),"WU1|||");
    }
    #[test] fn invalid_data_rejected(){
        for x in ["WU2|||","WU1|NaN||","WU1||||","WU1|1,1,12,10,4,1,1,0.32,0.4||","WU1|1,1,12,5,4,1,1,NaN,0.4||"]{assert!(Presets::decode(x).is_none());}
    }
}
