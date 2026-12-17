//! Owned equipment, finite draw bags and eligible inventory edits.
use crate::content::{Content, Edit, Relic};
use crate::model::{Entry, Offer};
/// Run-owned equipment and techniques. Acquisition order breaks ties between effects.
#[derive(Default)]
pub(crate) struct Build {
    pub relics: Vec<String>,
    pub abilities: Vec<String>,
}
impl Build {
    pub fn acquire(&mut self, id: &str, content: &Content) {
        debug_assert!(content.rules.permits(&self.relics, id));
        self.relics.push(id.into());
    }
    pub fn dismantle(&mut self, id: &str, content: &Content) {
        self.relics.retain(|r| r != id && !matches!(&content.rules.relics[r], Relic::Upgrade { requires } if requires == id));
    }
    pub fn extended(&self, id: &str, content: &Content) -> bool {
        self.relics.iter().any(
            |r| matches!(&content.rules.relics[r], Relic::Upgrade { requires } if requires == id),
        )
    }
}

#[derive(Clone)]
pub(crate) struct Supply {
    pub entries: Vec<Entry>,
    bag: Vec<Entry>,
    random: u64,
}

pub(crate) fn mix(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

impl Supply {
    pub fn new(entries: Vec<Entry>, seed: u64, battle: u8) -> Self {
        let random = mix(seed ^ (u64::from(battle).wrapping_mul(0xd1b5_4a32_d192_ed03)));
        Self {
            entries,
            bag: Vec::new(),
            random,
        }
    }

    pub fn draw(&mut self) -> Entry {
        if self.bag.is_empty() {
            self.bag.clone_from(&self.entries);
            for i in (1..self.bag.len()).rev() {
                self.random = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let j = ((u128::from(mix(self.random)) * (i as u128 + 1)) >> 64) as usize;
                self.bag.swap(i, j);
            }
        }
        self.bag.pop().expect("supply contains at least one entry")
    }

    pub fn remaining(&self) -> u32 {
        self.bag.len() as u32
    }

    pub fn offer(&self, id: &str, next_id: u32, content: &Content, build: &Build) -> Option<Offer> {
        let edit = &content.rules.rewards[id];
        let grant = match edit {
            Edit::Add { grant, .. } => grant.as_deref(),
            Edit::Upgrade { grant } => Some(grant.as_str()),
            _ => None,
        };
        if grant.is_some_and(|id| !content.rules.permits(&build.relics, id)) {
            return None;
        }
        let mut after = self.entries.clone();
        let (entry_id, pattern) = match edit {
            Edit::Upgrade { .. } => (None, None),
            Edit::Learn { ability } => {
                if build.abilities.contains(ability) {
                    return None;
                }
                (None, None)
            }
            Edit::Dismantle { relic } => {
                if !build.relics.contains(relic) {
                    return None;
                }
                (None, None)
            }
            Edit::Add { pattern, .. } => {
                after.push(content.entry(next_id, pattern));
                (Some(next_id), Some(pattern))
            }
            Edit::Remove { prefer } => {
                if after.len() < 2 {
                    return None;
                }
                let code = content.rules.tiles[prefer].code;
                let i = after
                    .iter()
                    .position(|e| e.tiles == [code; 2])
                    .or_else(|| after.iter().position(|e| e.tiles.contains(&code)))?;
                (Some(after.remove(i).id), None)
            }
            Edit::Rebind { prefer, pattern } => {
                let code = content.rules.tiles[prefer].code;
                let entry = after
                    .iter_mut()
                    .find(|e| e.tiles.contains(&code) && &e.pattern != pattern)?;
                *entry = content.entry(entry.id, pattern);
                (Some(entry.id), Some(pattern))
            }
            Edit::Hone { prefer, power } => {
                let code = content.rules.tiles[prefer].code;
                let entry = after
                    .iter_mut()
                    .find(|e| e.tiles.contains(&code) && e.power.checked_add(*power).is_some())?;
                entry.power += power;
                (Some(entry.id), None)
            }
        };
        let mut description = content
            .text("reward", &format!("{id}.description"))
            .to_owned();
        if let Some(n) = entry_id {
            description = description.replace("{entry}", &n.to_string());
        }
        if let Some(pattern) = pattern {
            let ids = &content.rules.patterns[pattern].tiles;
            description = description.replace(
                "{pair}",
                &format!(
                    "{} / {}",
                    content.text("tile", &ids[0]),
                    content.text("tile", &ids[1])
                ),
            );
        }
        Some(Offer {
            grant: grant.map(|id| content.relic_view(id)),
            id: id.to_owned(),
            name: content.text("reward", id).into(),
            icon: content.presentation.rewards[id].clone(),
            description,
            deck_after: after,
        })
    }

    pub fn offers(
        &self,
        next_id: u32,
        stage: &crate::content::Stage,
        content: &Content,
        build: &Build,
    ) -> Vec<Offer> {
        let mut offers: Vec<_> = stage
            .reward_pool
            .iter()
            .flat_map(|pool| &content.encounters.reward_pools[pool])
            .filter_map(|id| self.offer(id, next_id, content, build))
            .collect();

        if offers.is_empty() {
            // Custom stages may offer only inapplicable edits or another family's
            // upgrades. Keep the *actual* deck intact instead of stranding a run.
            offers.push(Offer {
                id: "keep_pattern".into(),
                name: content.text("camp", "keep_pattern").into(),
                description: content.text("camp", "keep_pattern.description").into(),
                grant: None,
                icon: "keep".into(),
                deck_after: self.entries.clone(),
            });
        }
        offers
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::BUNDLED;
    #[test]
    fn each_bag_contains_each_owned_id_once_and_edits_persist() {
        let supply = Supply::new(BUNDLED.entries("migration"), 4, 1);
        for offer in supply.offers(
            7,
            &BUNDLED.encounters.stages["shoal"],
            &BUNDLED,
            &Build::default(),
        ) {
            let entries = offer.deck_after;
            let mut bag = Supply::new(entries.clone(), 4, 2);
            let mut target: Vec<_> = entries.iter().map(|e| e.id).collect();
            target.sort();
            for _ in 0..4 {
                let mut drawn = Vec::new();
                for _ in 0..entries.len() {
                    let item = bag.draw();
                    assert!(entries.contains(&item));
                    drawn.push(item.id);
                }
                drawn.sort();
                assert_eq!(drawn, target);
                assert_eq!(bag.remaining(), 0);
            }
        }
    }
}
