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
