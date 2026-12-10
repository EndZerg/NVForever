//! WU ammunition-owned health damage. Game units only; no weapon statistics,
 //! shooter attributes, skill, perk, critical or level multipliers enter this core.
 //! Until the approved full ammo table and shot snapshot integration exist, this
 //! module is not selected by the live combat system.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmmoProfile {
    /// Total nominal health damage of one round/shell before its pellet split.
    pub round_damage: f32,
    /// Explicit reduction of DT in game points. Provisional policy input,
    /// not a conversion from the earlier 1–10 caliber rating.
    pub dt_reduction: f32,
}
impl AmmoProfile {
    pub fn valid(self)->bool {
        self.round_damage.is_finite() && self.round_damage>=0.0 &&
        self.dt_reduction.is_finite() && self.dt_reduction>=0.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {InvalidProfile, InvalidTarget, InvalidProjectileCount}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedRound {
    /// Copy at launch; later ammo or weapon changes must not change this shot.
    profile: AmmoProfile,
    projectiles: u32,
}
impl ResolvedRound {
    pub fn new(profile:AmmoProfile,projectiles:u32)->Result<Self,Refusal> {
        if !profile.valid(){return Err(Refusal::InvalidProfile)}
        if projectiles==0{return Err(Refusal::InvalidProjectileCount)}
        Ok(Self{profile,projectiles})
    }
    pub fn damage_per_projectile(self)->f32{
        self.profile.round_damage/self.projectiles as f32
    }
    pub fn impact(self,dt:f32,dr:f32,resist:f32,part_mult:f32,max_resist:f32,immune:bool)->Result<Impact,Refusal>{
        if ![dt,dr,resist,part_mult,max_resist].into_iter().all(f32::is_finite)
            || part_mult<0.0 || !(0.0..=100.0).contains(&max_resist) {
            return Err(Refusal::InvalidTarget)
        }
        let raw=self.damage_per_projectile();
        let dt=(dt.max(0.0)-self.profile.dt_reduction).max(0.0);
        let dr=dr.clamp(0.0,max_resist);
        let resist=resist.clamp(0.0,max_resist);
        let through=(raw-dt).max(0.0)*(1.0-dr/100.0)*(1.0-resist/100.0);
        let dealt=if immune{0.0}else{through*part_mult};
        if !dealt.is_finite(){return Err(Refusal::InvalidTarget)}
        Ok(Impact{raw,dt,dr,dealt,penetrated:!immune&&through>0.0})
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub raw:f32,pub dt:f32,pub dr:f32,pub dealt:f32,pub penetrated:bool,
}
/// Stable editor IDs rather than load-order-dependent numeric form IDs.
/// Ambiguous/duplicate IDs must be rejected during native record reconciliation.
#[derive(Clone, Debug, Default)]
pub struct AmmoTable(BTreeMap<String,AmmoProfile>);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableError {InvalidRow(usize), DuplicateId(usize), InvalidProfile(usize)}
impl AmmoTable {
    /// Explicit authored records only: EDID TAB round HP damage TAB DT reduction.
    /// Empty/comment lines are allowed. No inferred or weapon-based fallback.
    pub fn parse(text:&str)->Result<Self,TableError>{
        let mut table=Self::default();
        for (i,line) in text.lines().enumerate(){
            let row=i+1;let line=line.trim();
            if line.is_empty()||line.starts_with('#'){continue}
            let v:Vec<_>=line.split('\t').map(str::trim).collect();
            if v.len()!=3||v[0].is_empty()||!v[0].bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'){
                return Err(TableError::InvalidRow(row))
            }
            let damage=v[1].parse::<f32>().map_err(|_|TableError::InvalidRow(row))?;
            let reduction=v[2].parse::<f32>().map_err(|_|TableError::InvalidRow(row))?;
            let p=AmmoProfile{round_damage:damage,dt_reduction:reduction};
            if !p.valid(){return Err(TableError::InvalidProfile(row))}
            if table.0.insert(v[0].to_ascii_lowercase(),p).is_some(){return Err(TableError::DuplicateId(row))}
        }
        Ok(table)
    }
    pub fn get(&self,edid:&str)->Option<AmmoProfile>{self.0.get(&edid.to_ascii_lowercase()).copied()}
    /// Resolve all required ammo records before enabling the policy. Empty
    /// IDs and missing profiles block admission rather than falling back.
    pub fn validate_coverage<'a>(&self, ids: impl IntoIterator<Item=&'a str>) -> Result<(),Vec<String>> {
        let missing=self.missing(ids);
        if missing.is_empty(){Ok(())}else{Err(missing)}
    }
    pub fn resolve(&self, edid:&str, projectiles:u32)->Option<ResolvedRound>{
        ResolvedRound::new(self.get(edid)?,projectiles).ok()
    }
    pub fn missing<'a>(&self,ids:impl IntoIterator<Item=&'a str>)->Vec<String>{
        let mut v:Vec<_>=ids.into_iter().filter(|id|self.get(id).is_none()).map(str::to_ascii_lowercase).collect();
        v.sort();v.dedup();v
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn round(damage:f32,pen:f32,pellets:u32)->ResolvedRound{
        ResolvedRound::new(AmmoProfile{round_damage:damage,dt_reduction:pen},pellets).unwrap()
    }
    // Synthetic numerical fixtures, NOT the WU balance table.
    #[test] fn identical_ammo_and_pellet_split(){
        let a=round(80.0,0.0,8);
        assert_eq!(a.damage_per_projectile(),10.0);
        assert_eq!(a.impact(0.0,0.0,0.0,1.0,85.0,false).unwrap().dealt*8.0,80.0);
        assert_eq!(round(80.0,0.0,1).damage_per_projectile(),80.0);
    }
    #[test] fn dt_stops_and_dr_scales_residual(){
        let a=round(40.0,0.0,1);
        assert_eq!(a.impact(40.0,0.0,0.0,2.0,85.0,false).unwrap().dealt,0.0);
        assert!(!a.impact(50.0,0.0,0.0,1.0,85.0,false).unwrap().penetrated);
        assert_eq!(round(40.0,10.0,1).impact(20.0,50.0,0.0,2.0,85.0,false).unwrap().dealt,30.0);
        assert_eq!(a.impact(0.0,0.0,0.0,1.0,85.0,true).unwrap().dealt,0.0);
    }
    #[test] fn invalid_or_missing_never_falls_back(){
        assert_eq!(AmmoTable::parse("Foo\tNaN\t0").unwrap_err(),TableError::InvalidProfile(1));
        assert_eq!(AmmoTable::parse("Foo\t20\t0\nfoo\t30\t0").unwrap_err(),TableError::DuplicateId(2));
        let table=AmmoTable::parse("Foo\t20\t0").unwrap();
        assert_eq!(table.get("FOO").unwrap().round_damage,20.0);
        assert!(table.get("Bar").is_none());
        assert_eq!(table.missing(["Foo","Bar","BAR"]),vec!["bar".to_string()]);
        assert_eq!(ResolvedRound::new(table.get("Foo").unwrap(),0),Err(Refusal::InvalidProjectileCount));
        assert_eq!(round(20.0,0.0,1).impact(f32::NAN,0.0,0.0,1.0,85.0,false),Err(Refusal::InvalidTarget));
    }
    #[test] fn snapshot_is_immutable(){
        let table=AmmoTable::parse("Foo\t20\t0").unwrap();
        let launched=ResolvedRound::new(table.get("Foo").unwrap(),1).unwrap();
        let replacement=AmmoTable::parse("Foo\t90\t0").unwrap();
        assert_eq!(launched.damage_per_projectile(),20.0);
        assert_eq!(replacement.get("Foo").unwrap().round_damage,90.0);
    }
}
