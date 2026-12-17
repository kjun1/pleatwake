//! Project the world into an owned observation without advancing the run.
use super::campaign::node_kind;
use super::{Campaign, Game, Loom};
use crate::content::Content;
use crate::model::{AbilityView, Intent, LoadoutView, NodeView, Snapshot, TileView};
fn ability_views(content: &Content, abilities: &[String]) -> Vec<AbilityView> {
    abilities
        .iter()
        .map(|id| AbilityView {
            banks_catch: matches!(
                content.rules.abilities[id],
                crate::content::Ability::FoldCornerCatch {}
            ),
            id: id.clone(),
            name: content.text("ability", id).into(),
            description: content.rules.abilities[id]
                .description(content.text("ability", &format!("{id}.description"))),
        })
        .collect()
}

impl Game {
    pub fn snapshot(&self) -> Snapshot {
        let c = self.world.resource::<Campaign>();
        let board = &self.world.resource::<Loom>().0;
        let active = self.active();
        let cdata = &c.content;
        let stage_id = c.stage_id.as_deref().unwrap_or("");
        let foe_id = if stage_id.is_empty() { "" } else { c.foe_id() };
        let hero_id = &c.health.hero_id;
        let mut tiles: Vec<_> = cdata
            .rules
            .tiles
            .iter()
            .map(|(id, t)| {
                let view = &cdata.presentation.tiles[id];
                TileView {
                    effect: t.effect,
                    id: id.clone(),
                    code: t.code,
                    name: cdata.text("tile", id).into(),
                    verb: cdata.text("tile", &format!("{id}.verb")).into(),
                    icon: view.icon.clone(),
                    color: view.color.clone(),
                }
            })
            .collect();
        tiles.sort_by_key(|t| t.code);
        let puzzle_id = &cdata.hero(hero_id).puzzle;
        let reachable = c.reachable_stops();
        Snapshot {
            puzzle_name: cdata.text("puzzle", puzzle_id).into(),
            match_size: cdata.rules.puzzles[puzzle_id].match_size,
            loadout_id: c.loadout.clone(),
            coins: c.coins,
            node_id: c.node.clone(),
            visit_choices: c.visit_choices(),
            visit_log: c.visit_log.clone(),
            map_nodes: c
                .map()
                .nodes
                .iter()
                .map(|(id, node)| {
                    let (kind, coins) = node_kind(&node.kind);
                    NodeView {
                        id: id.clone(),
                        name: cdata.text("node", id).into(),
                        description: cdata.text("node", &format!("{id}.description")).into(),
                        kind: kind.into(),
                        coins,
                        next: node.next.clone(),
                        visited: c.visited.contains(id),
                        reachable: reachable.contains(id.as_str()),
                        available: c.destinations().contains(id) && !c.visited.contains(id),
                    }
                })
                .collect(),
            loadouts: cdata
                .rules
                .loadouts
                .iter()
                .map(|(id, kit)| LoadoutView {
                    id: id.clone(),
                    name: cdata.text("loadout", id).into(),
                    description: cdata.text("loadout", &format!("{id}.description")).into(),
                    hero_id: kit.hero.clone(),
                    hero_name: cdata.text("hero", &kit.hero).into(),
                    hero_actor: cdata.presentation.actors[&kit.hero].rig.clone(),
                    hero_tint: cdata.presentation.actors[&kit.hero].tint.clone(),
                    deck_id: kit.deck.clone(),
                    deck_name: cdata.text("deck", &kit.deck).into(),
                    max_hp: cdata.hero(&kit.hero).hp,
                    guard_cap: cdata.hero(&kit.hero).guard_cap,
                    start_coins: kit.start_coins,
                    deck: cdata.entries(&kit.deck),
                    abilities: ability_views(cdata, &cdata.hero(&kit.hero).abilities),
                    puzzle_name: cdata.text("puzzle", &cdata.hero(&kit.hero).puzzle).into(),
                    match_size: cdata.rules.puzzles[&cdata.hero(&kit.hero).puzzle].match_size,
                    hero_unlock_after_runs: cdata.hero(&kit.hero).unlock_after_runs,
                    unlock_after_runs: kit.unlock_after_runs,
                    relics: kit.relics.iter().map(|id| cdata.relic_view(id)).collect(),
                })
                .collect(),
            charged_relics: c.health.charged.iter().cloned().collect(),
            relics: c
                .build
                .relics
                .iter()
                .map(|id| cdata.relic_view(id))
                .collect(),
            runs: cdata
                .rules
                .run
                .plans
                .iter()
                .map(|id| crate::model::RunView {
                    id: id.clone(),
                    name: cdata.text("run", id).into(),
                })
                .collect(),
            run_id: c.run_id.clone(),
            run_name: cdata.text("run", &c.run_id).into(),
            deck_name: cdata.text("deck", &c.deck_id).into(),
            hero_tint: cdata.presentation.actors[hero_id].tint.clone(),
            deck_id: c.deck_id.clone(),
            front_count: if c.dev_preview {
                c.route.len() as u8
            } else {
                cdata.front_count(&cdata.encounters.plans[&c.run_id].map)
            },
            stage_id: stage_id.into(),
            stage_name: if stage_id.is_empty() {
                String::new()
            } else {
                cdata.text("stage", stage_id).into()
            },
            hero_id: hero_id.clone(),
            hero_name: cdata.text("hero", hero_id).into(),
            hero_actor: cdata.presentation.actors[hero_id].rig.clone(),
            enemy_id: foe_id.into(),
            enemy_actor: cdata
                .presentation
                .actors
                .get(foe_id)
                .map(|a| a.rig.clone())
                .unwrap_or_default(),
            enemy_tint: cdata
                .presentation
                .actors
                .get(foe_id)
                .map(|a| a.tint.clone())
                .unwrap_or_else(|| "#ffffff".into()),
            tiles,
            abilities: ability_views(cdata, &c.build.abilities),
            cues: cdata.presentation.cues.clone(),
            board: board.rows(),
            active,
            next: c.preview.clone(),
            landing_y: active.map(|p| board.landing(p)),
            tick: c.tick,
            placed: c.placed,
            interval: if stage_id.is_empty() { 0 } else { c.interval() },
            gravity_in: c.gravity_in,
            battle: c.battle,
            phase: c.phase,
            hp: c.health.hp,
            max_hp: c.health.max_hp,
            guard: c.health.guard,
            catch_ready: c.health.catch_ready,
            enemy: if foe_id.is_empty() {
                String::new()
            } else {
                cdata.text("enemy", foe_id).into()
            },
            enemy_hp: c.health.enemy_hp,
            enemy_max_hp: cdata.encounters.enemies.get(foe_id).map_or(0, |e| e.hp),
            intent: if foe_id.is_empty() {
                Intent {
                    id: String::new(),
                    name: String::new(),
                    damage: 0,
                    in_pairs: 0,
                    cut_interrupt: false,
                }
            } else {
                c.foe().intent(c.placed, &c.content)
            },
            deck: c.supply.entries.clone(),
            remaining: c.supply.remaining(),
            offers: c.offers.clone(),
            summary: c.summary.clone(),
        }
    }
}
