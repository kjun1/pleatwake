//! Cross-fragment constraints checked before a launch.
use super::{Ability, Content, Edit, Relic, reference, valid_id};
use std::collections::BTreeSet;
impl Content {
    pub(super) fn require_text(&self, kind: &str, id: &str) -> Result<(), String> {
        let key = format!("{kind}.{id}");
        if self
            .english
            .text
            .get(&key)
            .is_none_or(|text| text.trim().is_empty())
        {
            return Err(format!("en: missing text '{key}'"));
        }
        Ok(())
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        let r = &self.rules;
        let e = &self.encounters;
        let p = &self.presentation;
        let lookup_tile = |owner: &str, id: &str| reference(&r.tiles, owner, id);
        let unique = |name: &str, values: &[String]| -> Result<(), String> {
            if values.iter().collect::<BTreeSet<_>>().len() != values.len() {
                return Err(format!("{name}: duplicate reference"));
            }
            Ok(())
        };
        for (kind, ids) in [
            ("stage", e.stages.keys().collect::<Vec<_>>()),
            ("enemy", e.enemies.keys().collect()),
            ("intent", e.intents.keys().collect()),
            ("hero", r.heroes.keys().collect()),
            ("loadout", r.loadouts.keys().collect()),
            ("run", e.plans.keys().collect()),
            ("deck", r.decks.keys().collect()),
            ("tile", r.tiles.keys().collect()),
            ("puzzle", r.puzzles.keys().collect()),
            ("ability", r.abilities.keys().collect()),
            ("reward", r.rewards.keys().collect()),
            ("relic", r.relics.keys().collect()),
        ] {
            for id in ids {
                if !valid_id(id) {
                    return Err(format!("{kind}: invalid ID '{id}'"));
                }
                self.require_text(kind, id)?;
            }
        }
        self.require_text("camp", "keep_pattern")?;
        self.require_text("camp", "keep_pattern.description")?;
        if r.rewards.contains_key("keep_pattern") {
            return Err("reward.keep_pattern is reserved for an unavailable camp selection".into());
        }
        reference(&r.loadouts, "run.default_loadout", &r.run.default_loadout)?;
        if r.run.plans.is_empty() {
            return Err("run.plans needs at least one expedition".into());
        }
        unique("run.plans", &r.run.plans)?;
        for id in &r.run.plans {
            reference(&e.plans, "run.plans", id)?;
        }
        for (id, plan) in &e.plans {
            reference(&e.maps, &format!("plan.{id}.map"), &plan.map)?;
            if !r.run.plans.contains(id) {
                return Err(format!("plan.{id} is absent from run.plans"));
            }
        }
        for (id, pool) in &e.reward_pools {
            if !valid_id(id) || pool.is_empty() {
                return Err(format!(
                    "reward_pool.{id}: expected a valid ID and nonempty pool"
                ));
            }
            unique(&format!("reward_pool.{id}"), pool)?;
            for key in pool {
                reference(&r.rewards, &format!("reward_pool.{id}"), key)?;
            }
        }
        for (id, loadout) in &r.loadouts {
            let owner = format!("loadout.{id}");
            reference(&r.heroes, &owner, &loadout.hero)?;
            reference(&r.decks, &owner, &loadout.deck)?;
            self.require_text("loadout", &format!("{id}.description"))?;
            for (index, relic) in loadout.relics.iter().enumerate() {
                reference(&r.relics, &owner, relic)?;
                if !r.permits(&loadout.relics[..index], relic) {
                    return Err(format!("{owner}: ineligible starting relic '{relic}'"));
                }
            }
        }
        for (id, stage) in &e.stages {
            reference(&e.enemies, &format!("stage.{id}.enemy"), &stage.enemy)?;
            if stage.gravity == 0 {
                return Err(format!("stage.{id}: gravity must be positive"));
            }
            if let Some(pool) = &stage.reward_pool {
                reference(&e.reward_pools, &format!("stage.{id}.reward_pool"), pool)?;
            }
        }
        for (id, enemy) in &e.enemies {
            if enemy.hp == 0 || enemy.intents.is_empty() {
                return Err(format!(
                    "enemy.{id}: expected positive HP and an intent cycle"
                ));
            }
            for key in &enemy.intents {
                reference(&e.intents, &format!("enemy.{id}.intents"), key)?;
            }
        }
        for (id, attack) in &e.intents {
            if attack.delay == 0 || attack.damage == 0 {
                return Err(format!("intent.{id}: delay and damage must be positive"));
            }
        }
        if !r
            .loadouts
            .values()
            .any(|kit| kit.unlock_after_runs == 0 && r.heroes[&kit.hero].unlock_after_runs == 0)
        {
            return Err("loadouts: a new profile needs an unlocked crew and kit".into());
        }
        for (id, hero) in &r.heroes {
            reference(&r.puzzles, &format!("hero.{id}.puzzle"), &hero.puzzle)?;
            if hero.hp == 0 {
                return Err(format!("hero.{id}: HP must be positive"));
            }
            unique(&format!("hero.{id}.abilities"), &hero.abilities)?;
            for key in &hero.abilities {
                reference(&r.abilities, &format!("hero.{id}.abilities"), key)?;
            }
        }
        for (id, ability) in &r.abilities {
            if let Ability::FoldOnDueIntent { power } | Ability::CutOnFirstWave { power } = *ability
                && (power == 0 || power > u32::MAX / 72)
            {
                return Err(format!("ability.{id}: power out of range"));
            }
            let label = format!("{id}.description");
            self.require_text("ability", &label)?;
            if ability
                .description(self.text("ability", &label))
                .contains(['{', '}'])
            {
                return Err(format!("ability.{id}: invalid localization placeholder"));
            }
        }
        let codes: BTreeSet<_> = r.tiles.values().map(|t| t.code).collect();
        if codes.is_empty() || codes.contains(&0) || codes.len() != r.tiles.len() {
            return Err("tiles: expected unique codes other than zero (empty cell)".into());
        }
        for id in r.tiles.keys() {
            self.require_text("tile", &format!("{id}.verb"))?;
        }
        for (id, puzzle) in &r.puzzles {
            if !(2..=crate::model::WIDTH * crate::model::HEIGHT)
                .contains(&usize::from(puzzle.match_size))
            {
                return Err(format!("puzzle.{id}: group size outside board capacity"));
            }
        }
        for (id, pattern) in &r.patterns {
            if !valid_id(id) {
                return Err(format!("pattern: invalid ID '{id}'"));
            }
            for tile in &pattern.tiles {
                lookup_tile(&format!("pattern.{id}"), tile)?;
            }
        }
        for (id, deck) in &r.decks {
            if deck.patterns.is_empty() || deck.patterns.len() > u16::MAX.into() {
                return Err(format!("deck.{id}: invalid starting size"));
            }
            for pattern in &deck.patterns {
                reference(&r.patterns, &format!("deck.{id}"), pattern)?;
            }
        }
        for pair in &r.equipment.conflicts {
            for relic in pair {
                reference(&r.relics, "equipment.conflicts", relic)?;
            }
        }
        for (id, style) in &p.relics {
            reference(&r.relics, "presentation.relics", id)?;
            if !valid_id(style) {
                return Err(format!("presentation.relics.{id}: invalid style '{style}'"));
            }
        }
        for (id, def) in &r.relics {
            self.require_text("relic", &format!("{id}.description"))?;
            match def {
                Relic::Edge { damage } | Relic::Dew { damage } => {
                    if *damage == 0 {
                        return Err(format!("relic.{id}: damage must be positive"));
                    }
                    self.require_text("relic", &format!("{id}.bank"))?;
                }
                Relic::Upgrade { requires } => {
                    reference(&r.relics, &format!("relic.{id}.requires"), requires)?;
                    if matches!(r.relics[requires], Relic::Upgrade { .. }) {
                        return Err(format!("relic.{id} requires a base relic"));
                    }
                }
            }
            if self
                .text("relic", &format!("{id}.description"))
                .replace("{damage}", "")
                .contains(['{', '}'])
            {
                return Err(format!("relic.{id}: invalid localization placeholder"));
            }
        }
        for (id, edit) in &r.rewards {
            self.require_text("reward", &format!("{id}.description"))?;
            let owner = format!("reward.{id}");
            match edit {
                Edit::Upgrade { grant } => {
                    reference(&r.relics, &owner, grant)?;
                    if !matches!(r.relics[grant], Relic::Upgrade { .. }) {
                        return Err(format!("{owner}: expected an upgrade relic"));
                    }
                }
                Edit::Add { pattern, grant } => {
                    if let Some(id) = grant {
                        reference(&r.relics, &owner, id)?;
                        if matches!(r.relics[id], Relic::Upgrade { .. }) {
                            return Err(format!("{owner}: kit needs a base relic"));
                        }
                    }
                    reference(&r.patterns, &owner, pattern)?;
                }
                Edit::Remove { prefer } => lookup_tile(&owner, prefer)?,
                Edit::Rebind { prefer, pattern } => {
                    lookup_tile(&owner, prefer)?;
                    reference(&r.patterns, &owner, pattern)?;
                }
                Edit::Hone { prefer, power } => {
                    lookup_tile(&owner, prefer)?;
                    if *power == 0 {
                        return Err(format!("{owner}: hone power must be positive"));
                    }
                }
                Edit::Learn { ability } => reference(&r.abilities, &owner, ability)?,
                Edit::Dismantle { relic } => reference(&r.relics, &owner, relic)?,
            }
            let template = self.text("reward", &format!("{id}.description"));
            let rest = match edit {
                Edit::Upgrade { .. } | Edit::Learn { .. } | Edit::Dismantle { .. } => {
                    template.to_owned()
                }
                Edit::Remove { .. } | Edit::Hone { .. } => template.replace("{entry}", ""),
                Edit::Add { .. } | Edit::Rebind { .. } => {
                    template.replace("{entry}", "").replace("{pair}", "")
                }
            };
            if rest.contains(['{', '}']) {
                return Err(format!("{owner}: invalid localization placeholder"));
            }
        }
        let color = |v: &str| {
            v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
        };
        for id in e.enemies.keys().chain(r.heroes.keys()) {
            reference(&p.actors, "presentation.actors", id)?;
        }
        for (id, a) in &p.actors {
            if !(e.enemies.contains_key(id) || r.heroes.contains_key(id))
                || !valid_id(&a.rig)
                || !color(&a.tint)
            {
                return Err(format!(
                    "presentation.actors.{id}: invalid actor, rig or tint"
                ));
            }
        }
        for id in r.tiles.keys() {
            reference(&p.tiles, "presentation.tiles", id)?;
        }
        for (id, tile) in &p.tiles {
            reference(&r.tiles, "presentation.tiles", id)?;
            if !color(&tile.color)
                || !["slash", "chevron", "rosette", "diamond"].contains(&tile.icon.as_str())
            {
                return Err(format!("presentation.tiles.{id}: invalid icon or color"));
            }
        }
        for id in r.rewards.keys() {
            reference(&p.rewards, "presentation.rewards", id)?;
        }
        for (id, icon) in &p.rewards {
            reference(&r.rewards, "presentation.rewards", id)?;
            if !["add", "remove", "rebind", "upgrade"].contains(&icon.as_str()) {
                return Err(format!("presentation.rewards.{id}: invalid icon '{icon}'"));
            }
        }
        let sound_ids = [
            "cut",
            "fold",
            "bloom",
            "hit",
            "lock",
            "reward",
            "flip",
            "bank",
            "parry",
            "warning",
            "defeat",
            "victory",
            "edge_bank",
            "edge_spend",
            "dew_bank",
            "dew_spend",
        ];
        for cue in sound_ids.into_iter().chain(["technique", "interrupt"]) {
            reference(&p.cues, "presentation.cues", cue)?;
        }
        for (id, sound) in &p.cues {
            if !valid_id(id) {
                return Err(format!("presentation.cues: invalid cue id '{id}'"));
            }
            if !valid_id(sound) {
                return Err(format!(
                    "presentation.cues.{id}: invalid sound id '{sound}'"
                ));
            }
        }
        Ok(())
    }
}
