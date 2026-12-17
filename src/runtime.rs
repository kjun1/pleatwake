//! The sole owner of a campaign: one deterministic Bevy World with no renderer or wall clock.

mod campaign;
mod snapshot;
use crate::battle::Health;
use crate::content::{BUNDLED, Content, Launch};
use crate::inventory::{Build, Supply};
use crate::model::VisitResult;
use crate::model::{Action, Entry, Event, FightResult, Offer, Phase, Piece, SPAWN_X};
use crate::puzzle::Board;
use bevy_ecs::{prelude::*, schedule::ExecutorKind};
use std::sync::Arc;

#[derive(Component)]
struct Chute(Option<Piece>);

#[derive(Resource, Default)]
struct Loom(Board);

#[derive(Resource)]
struct Campaign {
    content: Arc<Content>,
    route: Arc<[String]>,
    deck_id: String,
    next_entry_id: u32,
    loadout: String,
    run_id: String,
    dev_preview: bool,
    stage_id: Option<String>,
    node: Option<String>,
    visited: Vec<String>,
    visit_log: Vec<VisitResult>,
    coins: u32,
    seed: u64,
    battle: u8,
    phase: Phase,
    tick: u64,
    placed: u64,
    draw_id: u64,
    gravity_in: u32,
    health: Health,
    build: Build,
    supply: Supply,
    preview: Option<Entry>,
    offers: Vec<Offer>,
    summary: Vec<FightResult>,
}

#[derive(Resource)]
struct Turn {
    action: Action,
    lock: bool,
    events: Vec<Event>,
}

pub struct Game {
    world: World,
    chute: Entity,
    schedule: Schedule,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self::start(seed, &Launch::normal(BUNDLED.clone()))
    }

    pub fn start(seed: u64, launch: &Launch) -> Self {
        Self::start_with_loadout(
            seed,
            launch,
            &launch.content.rules.run.default_loadout,
            launch.plan_for(seed),
        )
        .expect("validated default loadout")
    }

    pub fn start_with_loadout(
        seed: u64,
        launch: &Launch,
        loadout: &str,
        run: &str,
    ) -> Result<Self, String> {
        let mut world = World::new();
        let mut run = Campaign::new(seed, launch, loadout, run)?;
        let piece = if launch.reward {
            run.health.enemy_hp = 0;
            run.finish(true);
            None
        } else if launch.is_preview {
            Some(run.spawn())
        } else {
            None
        };
        let chute = world.spawn(Chute(piece)).id();
        world.insert_resource(run);
        world.insert_resource(Loom::default());
        world.insert_resource(Turn {
            action: Action::Wait,
            lock: false,
            events: Vec::new(),
        });
        let mut schedule = Schedule::default();
        schedule.set_executor_kind(ExecutorKind::SingleThreaded);
        schedule.add_systems((advance, settle).chain());
        Ok(Self {
            world,
            chute,
            schedule,
        })
    }

    fn active(&self) -> Option<Piece> {
        self.world
            .get::<Chute>(self.chute)
            .expect("permanent chute")
            .0
    }

    pub fn legal(&self) -> Vec<Action> {
        let Some(piece) = self.active() else {
            return Vec::new();
        };
        let board = &self.world.resource::<Loom>().0;
        Action::ALL
            .into_iter()
            .filter(|&a| board.legal(piece, a))
            .collect()
    }

    pub fn step(&mut self, action: Action) -> Result<Vec<Event>, String> {
        let piece = self
            .active()
            .ok_or("battle is not accepting puzzle actions")?;
        if !self.world.resource::<Loom>().0.legal(piece, action) {
            return Err("action is not legal at this position".into());
        }
        self.world.resource_mut::<Turn>().action = action;
        self.schedule.run(&mut self.world);
        Ok(std::mem::take(
            &mut self.world.resource_mut::<Turn>().events,
        ))
    }

    pub fn choose(&mut self, battle: u8, reward: &str) -> Result<(), String> {
        let piece = self
            .world
            .resource_mut::<Campaign>()
            .choose(battle, reward)?;
        self.reset_loom(piece);
        Ok(())
    }

    pub fn choose_node(&mut self, node: &str) -> Result<(), String> {
        let piece = self.world.resource_mut::<Campaign>().choose_node(node)?;
        self.reset_loom(piece);
        Ok(())
    }

    pub fn choose_visit(&mut self, node: &str, choice: &str) -> Result<(), String> {
        self.world
            .resource_mut::<Campaign>()
            .choose_visit(node, choice)
    }

    fn reset_loom(&mut self, piece: Option<Piece>) {
        self.world.insert_resource(Loom::default());
        self.world
            .get_mut::<Chute>(self.chute)
            .expect("permanent chute")
            .0 = piece;
    }
}

fn advance(
    mut chute: Single<&mut Chute>,
    loom: Res<Loom>,
    mut c: ResMut<Campaign>,
    mut turn: ResMut<Turn>,
) {
    let p = chute.0.as_mut().expect("accepted input has an active pair");
    match turn.action {
        Action::Left => p.x -= 1,
        Action::Right => p.x += 1,
        Action::Flip => p.tiles.swap(0, 1),
        Action::HardDrop => {
            p.y = loom.0.landing(*p);
            turn.lock = true;
        }
        Action::SoftDrop | Action::Wait => {
            if turn.action == Action::Wait {
                c.tick += 1;
                c.gravity_in -= 1;
                if c.gravity_in > 0 {
                    return;
                }
                c.gravity_in = c.interval();
            }
            if loom.0.fits(p.x, p.y + 1, p.shape) {
                p.y += 1;
            } else {
                turn.lock = true;
            }
        }
    }
}

fn settle(
    mut chute: Single<&mut Chute>,
    mut loom: ResMut<Loom>,
    mut c: ResMut<Campaign>,
    mut turn: ResMut<Turn>,
) {
    if !turn.lock {
        return;
    }
    turn.lock = false;
    let p = chute.0.take().expect("only active pairs lock");
    let intent = c.foe().intent(c.placed, &c.content);
    c.placed += 1;
    let c = &mut *c;
    c.health.resolve(
        &mut loom.0,
        p,
        &intent,
        &c.content,
        &c.build,
        &mut turn.events,
    );
    let reason = if c.health.enemy_hp == 0 {
        Some("foe_defeated")
    } else if c.health.hp == 0 {
        Some("hero_down")
    } else if !loom.0.fits(
        SPAWN_X,
        0,
        c.preview.as_ref().expect("playing has a preview").shape,
    ) {
        Some("entrance_blocked")
    } else {
        None
    };
    if let Some(reason) = reason {
        let won = c.health.enemy_hp == 0;
        c.finish(won);
        turn.events.push(Event::BattleEnd {
            won,
            reason: reason.into(),
        });
    } else {
        let next = c.spawn();
        chute.0 = Some(next);
        turn.events.push(Event::Spawned { id: next.id });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Snapshot;

    #[test]
    fn elapsed_time_and_immediate_inputs_are_independent() {
        let mut g = Game::new(0);
        g.choose_node("shoal").unwrap();
        for _ in 0..11 {
            g.step(Action::Wait).unwrap();
        }
        g.step(Action::SoftDrop).unwrap();
        assert_eq!(g.active().unwrap().y, 1);
        g.step(Action::Left).unwrap();
        g.step(Action::Left).unwrap();
        let snapshot = g.snapshot();
        assert!(g.step(Action::Left).is_err());
        assert!(g.choose(1, "add_cut").is_err());
        assert_eq!(g.snapshot(), snapshot);
        assert_eq!(snapshot.tick, 11);
        assert_eq!(snapshot.gravity_in, 1);
        g.step(Action::Wait).unwrap();
        assert_eq!(g.snapshot().tick, 12);
        assert_eq!(g.active().unwrap().y, 2);
        assert_eq!(snapshot.intent.in_pairs, 4);
    }

    #[test]
    fn victory_precedes_a_blocked_entrance_and_edits_are_applied_only_once() {
        for edit in ["seam_ripper", "remove_entry", "dew_spindle"] {
            let mut game = Game::new(80);
            game.choose_node("shoal").unwrap();
            // A solid alternating column reaches the lip without any connected triple.
            for y in 2..crate::model::HEIGHT {
                let row = &mut game.world.resource_mut::<Loom>().0.0[y];
                row[SPAWN_X as usize] = 2 - (y % 2) as u8;
                row[SPAWN_X as usize + 1] = 1 + (y % 2) as u8;
            }
            game.world.resource_mut::<Loom>().0.0[1][SPAWN_X as usize + 1] = 1;
            game.world
                .get_mut::<Chute>(game.chute)
                .unwrap()
                .0
                .as_mut()
                .unwrap()
                .tiles = [3, 1];
            {
                let mut campaign = game.world.resource_mut::<Campaign>();
                campaign.health.enemy_hp = 1;
                campaign.health.catch_ready = true;
            }
            let events = game.step(Action::HardDrop).unwrap();
            assert!(matches!(
                events.last(),
                Some(Event::BattleEnd { won: true, .. })
            ));
            let pending = game.snapshot();
            assert_eq!(pending.phase, Phase::Reward);
            assert!(pending.catch_ready);
            assert!(pending.active.is_none());
            assert!(game.legal().is_empty());
            assert_eq!(pending.board[1][SPAWN_X as usize], 3);
            let deck = pending
                .offers
                .iter()
                .find(|o| o.id == edit)
                .unwrap()
                .deck_after
                .clone();
            assert!(game.choose(2, edit).is_err());
            assert!(game.choose(1, "missing").is_err());
            assert!(game.step(Action::Wait).is_err());
            assert_eq!(game.snapshot(), pending);
            game.choose(1, edit).unwrap();
            assert_eq!(game.snapshot().phase, Phase::Map);
            game.choose_node("reach").unwrap();
            let fresh = game.snapshot();
            assert_eq!(fresh.battle, 2);
            assert!(!fresh.catch_ready);
            assert_eq!(fresh.hp, pending.hp);
            assert_eq!(fresh.deck, deck);
            assert!(fresh.board.iter().flatten().all(|&t| t == 0));
            assert!(game.choose(1, edit).is_err());
            assert_eq!(game.snapshot(), fresh);
        }
    }

    #[test]
    fn same_inputs_preserve_geometry_and_reproduce_every_observation_and_effect() {
        for seed in 0..24 {
            let mut game = Game::new(seed);
            let mut copy = Game::new(seed);
            for turn in 0..120 {
                let seen = game.snapshot();
                assert_eq!(seen, copy.snapshot());
                if seen.phase == Phase::Reward {
                    let choice = &seen.offers[(turn + seed as usize) % seen.offers.len()];
                    game.choose(seen.battle, &choice.id).unwrap();
                    copy.choose(seen.battle, &choice.id).unwrap();
                    assert_eq!(game.snapshot().deck, choice.deck_after);
                    assert_eq!(game.snapshot().hp, seen.hp);
                    assert_eq!(game.snapshot().guard, 0);
                    assert_eq!(game.snapshot().placed, 0);
                    continue;
                }
                if seen.phase == Phase::Map {
                    let next = seen.map_nodes.iter().find(|n| n.available).unwrap();
                    game.choose_node(&next.id).unwrap();
                    copy.choose_node(&next.id).unwrap();
                    continue;
                }
                if matches!(seen.phase, Phase::Shop | Phase::Rest | Phase::Event) {
                    let pick = seen.visit_choices.iter().find(|c| c.enabled).unwrap();
                    let site = seen.node_id.as_ref().unwrap();
                    game.choose_visit(site, &pick.id).unwrap();
                    copy.choose_visit(site, &pick.id).unwrap();
                    continue;
                }
                if seen.active.is_none() {
                    assert!(game.legal().is_empty());
                    break;
                };
                let lateral = if turn % 2 == 0 {
                    Action::Left
                } else {
                    Action::Right
                };
                if game.legal().contains(&lateral) {
                    assert_eq!(game.step(lateral), copy.step(lateral));
                }
                let before = game.snapshot();
                let events = game.step(Action::HardDrop).unwrap();
                assert_eq!(copy.step(Action::HardDrop).unwrap(), events);
                let after = game.snapshot();
                let mut hp = before.hp;
                let mut guard = before.guard;
                let mut enemy_hp = before.enemy_hp;
                for event in &events {
                    if let Event::Effect {
                        kind,
                        target,
                        amount,
                        ..
                    } = event
                    {
                        match (target.as_str(), kind.as_str()) {
                            ("enemy", "damage") => enemy_hp -= amount,
                            ("hero", "damage") => hp -= amount,
                            ("hero", "heal") => hp += amount,
                            ("hero", "guard") => guard += amount,
                            ("hero", "block") => guard -= amount,
                            ("enemy", "interrupt" | "parry") | ("hero", "prime" | "charge") => {}
                            event => panic!("unknown combat effect: {event:?}"),
                        }
                    }
                }
                assert_eq!(
                    (hp, guard, enemy_hp),
                    (after.hp, after.guard, after.enemy_hp)
                );
                let cleared: usize = events
                    .iter()
                    .filter_map(|e| {
                        if let Event::Clear { cells, .. } = e {
                            Some(cells.len())
                        } else {
                            None
                        }
                    })
                    .sum();
                let count = |s: &Snapshot| s.board.iter().flatten().filter(|&&v| v != 0).count();
                assert_eq!(count(&before) + 2, count(&after) + cleared);
                for x in 0..after.board[0].len() {
                    let mut filled = false;
                    for row in &after.board {
                        let tile = row[x];
                        assert!(!filled || tile != 0);
                        filled |= tile != 0;
                    }
                }
            }
        }
    }
}
