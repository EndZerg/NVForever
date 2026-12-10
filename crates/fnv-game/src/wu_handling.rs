//! Optional WU specialization effects on handling. This never changes damage or recoil.

use crate::{Game, GameData};
use fnv_sim::FormId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Specializations(BTreeMap<(FormId, FormId), f32>);

impl Specializations {
    fn load(data: &GameData) -> Option<Self> {
        let path = std::env::var_os("WU_SPECIALIZATION_TABLE")?;
        let result = std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|source| {
                let records = data
                    .edid_of
                    .iter()
                    .filter_map(|(&id, edid)| Some((id, data.sig(id)?, edid.as_str())));
                Self::resolve(&source, records)
            });
        match result {
            Ok(profiles) => Some(profiles),
            Err(error) => {
                tracing::warn!("WU specialization disabled: {error}");
                None
            }
        }
    }

    fn resolve<'a>(
        source: &str,
        records: impl IntoIterator<Item = (FormId, [u8; 4], &'a str)>,
    ) -> Result<Self, String> {
        let mut rows = Vec::new();
        let mut wanted = BTreeSet::new();
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let row = index + 1;
            let mut fields = line.split('\t').map(str::trim);
            let actor = fields
                .next()
                .filter(|edid| !edid.is_empty())
                .ok_or_else(|| format!("missing actor at row {row}"))?;
            let weapon = fields
                .next()
                .filter(|edid| !edid.is_empty())
                .ok_or_else(|| format!("missing weapon at row {row}"))?;
            let factor = fields
                .next()
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|&value| value.is_finite() && value > 0.0 && value <= 1.0)
                .ok_or_else(|| format!("invalid spread factor at row {row}"))?;
            if fields.next().is_some() {
                return Err(format!("extra field at row {row}"));
            }
            let actor = (false, actor.to_ascii_lowercase());
            let weapon = (true, weapon.to_ascii_lowercase());
            wanted.extend([actor.clone(), weapon.clone()]);
            rows.push((row, actor, weapon, factor));
        }
        let mut ids = BTreeMap::new();
        for (form, signature, edid) in records {
            let weapon = match &signature {
                b"WEAP" => true,
                b"NPC_" | b"CREA" => false,
                _ => continue,
            };
            let key = (weapon, edid.to_ascii_lowercase());
            if wanted.contains(&key) && ids.insert(key, form).is_some() {
                return Err(format!("ambiguous record {edid}"));
            }
        }
        let mut profiles = Self::default();
        for (row, actor, weapon, factor) in rows {
            let &actor_id = ids
                .get(&actor)
                .ok_or_else(|| format!("unresolved actor {} at row {row}", actor.1))?;
            let &weapon_id = ids
                .get(&weapon)
                .ok_or_else(|| format!("unresolved weapon {} at row {row}", weapon.1))?;
            if profiles.0.insert((actor_id, weapon_id), factor).is_some() {
                return Err(format!("duplicate specialization at row {row}"));
            }
        }
        Ok(profiles)
    }

    fn factor(&self, actor: FormId, weapon: FormId) -> f32 {
        self.0.get(&(actor, weapon)).copied().unwrap_or(1.0)
    }
}

impl Game<'_> {
    /// Scale only the actor's spread contribution. The weapon's minimum cone and
    /// the native recoil, aim and hit calculations keep their existing inputs.
    pub fn wu_specialized_spread(&self, actor: FormId, weapon: FormId, spread: f32) -> f32 {
        let profiles = self
            .data
            .wu_specializations
            .get_or_init(|| Specializations::load(self.data))
            .as_ref();
        let factor = profiles
            .and_then(|profiles| {
                self.source_following(actor, |_| false)
                    .map(|(base, _)| profiles.factor(base, weapon))
            })
            .unwrap_or(1.0);
        spread * factor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wu_specialization_requires_an_exact_actor_weapon_pair() {
        let records = [
            (FormId(2), *b"NPC_", "ExampleActor"),
            (FormId(3), *b"WEAP", "ExamplePistol"),
            (FormId(4), *b"WEAP", "ExampleRifle"),
        ];
        let input = "ExampleActor\tExamplePistol\t0.5";
        let profile = Specializations::resolve(input, records).unwrap();
        assert_eq!(profile.factor(FormId(2), FormId(3)), 0.5);
        assert_eq!(profile.factor(FormId(2), FormId(4)), 1.0);
        assert_eq!(profile.factor(FormId(1), FormId(3)), 1.0);
        let duplicate = records
            .into_iter()
            .chain([(FormId(5), *b"NPC_", "exampleACTOR")]);
        assert!(Specializations::resolve(input, duplicate).is_err());
        assert!(Specializations::resolve("ExampleActor\tExamplePistol\tNaN", records).is_err());
        assert!(Specializations::resolve("ExampleActor\tMissingWeapon\t0.5", records).is_err());
    }
}
