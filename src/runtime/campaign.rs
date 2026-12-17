//! Transitions between route nodes, encounters and inventory decisions.
use super::Campaign;
use crate::battle::Health;
use crate::content::{Enemy, Launch, NodeKind};
use crate::inventory::{Build, Supply};
use crate::model::{FightResult, Offer, Phase, Piece, SPAWN_X, VisitResult, VisitView};
use std::collections::BTreeSet;
impl Campaign {
    pub(super) fn new(
        seed: u64,
        launch: &Launch,
        loadout: &str,
        run_id: &str,
    ) -> Result<Self, String> {
        let content = launch.content.clone();
        if !content.encounters.plans.contains_key(run_id) {
            return Err(format!("unknown expedition '{run_id}'"));
        }
        let kit = content
            .rules
            .loadouts
            .get(loadout)
            .ok_or_else(|| format!("unknown loadout '{loadout}'"))?;
        let deck_id = if launch.is_preview {
            launch.deck.clone()
        } else {
            kit.deck.clone()
        };
        let entries = content.entries(&deck_id);
        let max_hp = content.hero(&kit.hero).hp;
        let mut campaign = Self {
            seed,
            battle: 0,
            phase: Phase::Map,
            tick: 0,
            placed: 0,
            draw_id: 0,
            gravity_in: 0,
            build: Build {
                abilities: content.hero(&kit.hero).abilities.clone(),
                relics: kit.relics.clone(),
            },
            health: Health {
                hero_id: kit.hero.clone(),
                charged: BTreeSet::new(),
                catch_ready: false,
                hp: max_hp,
                max_hp,
                guard: 0,
                enemy_hp: 0,
            },
            next_entry_id: entries.len() as u32 + 1,
            supply: Supply::new(entries, seed, 0),
            preview: None,
            offers: Vec::new(),
            summary: Vec::new(),
            route: launch.route.clone(),
            deck_id,
            loadout: loadout.into(),
            run_id: run_id.into(),
            coins: kit.start_coins,
            dev_preview: launch.is_preview,
            stage_id: None,
            node: None,
            visited: Vec::new(),
            visit_log: Vec::new(),
            content,
        };
        if launch.is_preview {
            let stage = &launch.route[usize::from(launch.battle - 1)];
            campaign.begin_fight(stage, launch.battle);
        }
        Ok(campaign)
    }
    fn stage(&self) -> &crate::content::Stage {
        &self.content.encounters.stages[self.stage_id.as_ref().expect("active fight has a stage")]
    }
    pub(super) fn foe_id(&self) -> &str {
        &self.stage().enemy
    }
    pub(super) fn foe(&self) -> &Enemy {
        &self.content.encounters.enemies[self.foe_id()]
    }
    pub(super) fn interval(&self) -> u32 {
        self.stage().gravity
    }
    fn begin_fight(&mut self, stage: &str, index: u8) {
        self.stage_id = Some(stage.to_owned());
        self.battle = index;
        self.phase = Phase::Playing;
        self.placed = 0;
        self.health.guard = 0;
        self.health.catch_ready = false;
        self.health.charged.clear();
        self.health.enemy_hp = self.foe().hp;
        self.supply = Supply::new(self.supply.entries.clone(), self.seed, index);
        self.preview = None;
    }
    fn return_to_map(&mut self) {
        self.phase = Phase::Map;
        self.stage_id = None;
        self.placed = 0;
        self.gravity_in = 0;
        self.preview = None;
        self.health.guard = 0;
        self.health.catch_ready = false;
        self.health.charged.clear();
        self.health.enemy_hp = 0;
    }
    pub(super) fn map(&self) -> &crate::content::Map {
        &self.content.encounters.maps[&self.content.encounters.plans[&self.run_id].map]
    }

    fn select_stage(&self, pool: &str, node: &str) -> String {
        let difficulty = self.content.encounters.plans[&self.run_id].difficulty;
        let battle = self.battle + 1;
        let eligible: Vec<_> = self.content.encounters.stage_pools[pool]
            .iter()
            .filter(|entry| entry.min_difficulty <= difficulty && entry.min_battle <= battle)
            .collect();
        // Salt each stop independently: visiting a shop never consumes a combat draw.
        let ticket = node.bytes().fold(self.seed, |value, byte| {
            (value ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
        eligible[(crate::inventory::mix(ticket) % eligible.len() as u64) as usize]
            .stage
            .clone()
    }

    pub(super) fn destinations(&self) -> &[String] {
        if self.dev_preview || self.phase != Phase::Map {
            return &[];
        }
        match &self.node {
            None => &self.map().starts,
            Some(id) => &self.map().nodes[id].next,
        }
    }
    pub(super) fn reachable_stops(&self) -> BTreeSet<&str> {
        let mut reachable = BTreeSet::new();
        if self.dev_preview || matches!(self.phase, Phase::Won | Phase::Lost) {
            return reachable;
        }
        let exits = match &self.node {
            Some(id) => &self.map().nodes[id].next,
            None => &self.map().starts,
        };
        let mut pending: Vec<_> = exits.iter().map(String::as_str).collect();
        while let Some(id) = pending.pop() {
            if reachable.insert(id) {
                pending.extend(self.map().nodes[id].next.iter().map(String::as_str));
            }
        }
        reachable
    }
    pub(super) fn choose_node(&mut self, id: &str) -> Result<Option<Piece>, String> {
        if !self.destinations().iter().any(|next| next == id)
            || self.visited.iter().any(|v| v == id)
        {
            return Err("node is not an available destination".into());
        }
        self.node = Some(id.to_owned());
        self.visited.push(id.to_owned());
        match &self.map().nodes[id].kind {
            NodeKind::Battle { pool, .. }
            | NodeKind::Elite { pool, .. }
            | NodeKind::Boss { pool, .. } => {
                let stage = self.select_stage(pool, id);
                self.begin_fight(&stage, self.battle + 1);
                Ok(Some(self.spawn()))
            }
            NodeKind::Shop { .. } => {
                self.phase = Phase::Shop;
                Ok(None)
            }
            NodeKind::Rest { .. } => {
                self.phase = Phase::Rest;
                Ok(None)
            }
            NodeKind::Event { .. } => {
                self.phase = Phase::Event;
                Ok(None)
            }
        }
    }
    pub(super) fn visit_choices(&self) -> Vec<VisitView> {
        if !matches!(self.phase, Phase::Shop | Phase::Rest | Phase::Event) {
            return Vec::new();
        }
        let visit = match &self.map().nodes[self.node.as_ref().unwrap()].kind {
            NodeKind::Shop { visit } | NodeKind::Rest { visit } | NodeKind::Event { visit } => {
                visit
            }
            _ => return Vec::new(),
        };
        self.content.encounters.visits[visit]
            .iter()
            .map(|choice| {
                let offer = choice.reward.as_ref().and_then(|id| {
                    self.supply
                        .offer(id, self.next_entry_id, &self.content, &self.build)
                });
                let payable = self
                    .coins
                    .checked_sub(choice.cost)
                    .and_then(|v| v.checked_add(choice.coins))
                    .is_some()
                    && self.health.hp > choice.hp_cost;
                let heal = choice
                    .heal
                    .min(self.health.max_hp - self.health.hp.saturating_sub(choice.hp_cost));
                let purchased = self.phase == Phase::Shop
                    && self.visit_log.iter().any(|purchase| {
                        self.node.as_ref() == Some(&purchase.node) && purchase.choice == choice.id
                    });
                VisitView {
                    purchased,
                    exit: choice.exit,
                    id: choice.id.clone(),
                    name: self.content.text("choice", &choice.id).into(),
                    description: self
                        .content
                        .text("choice", &format!("{}.description", choice.id))
                        .into(),
                    enabled: !purchased
                        && payable
                        && (choice.reward.is_none() || offer.is_some())
                        && (choice.cost == 0
                            || choice.heal == 0
                            || heal > 0
                            || offer.is_some()
                            || choice.coins > 0),
                    cost: choice.cost,
                    coins: choice.coins,
                    hp_cost: choice.hp_cost,
                    heal,
                    offer,
                }
            })
            .collect()
    }
    pub(super) fn choose_visit(&mut self, node: &str, id: &str) -> Result<(), String> {
        if self.node.as_deref() != Some(node) {
            return Err("visit belongs to a different node".into());
        }
        let choice = self
            .visit_choices()
            .into_iter()
            .find(|v| v.id == id && v.enabled)
            .ok_or("choice is unavailable")?;
        let hp_delta = i64::from(choice.heal) - i64::from(choice.hp_cost);
        let coin_delta = i64::from(choice.coins) - i64::from(choice.cost);
        self.health.hp = self.health.hp - choice.hp_cost + choice.heal;
        self.coins = self.coins - choice.cost + choice.coins;
        let deck_edit = choice.offer.as_ref().map(|offer| offer.description.clone());
        if let Some(offer) = choice.offer {
            self.accept_offer(offer);
        }
        if self.phase == Phase::Shop && choice.exit {
            self.return_to_map();
            return Ok(());
        }
        self.visit_log.push(VisitResult {
            node: node.into(),
            choice: id.into(),
            name: choice.name,
            deck_edit,
            hp_delta,
            coin_delta,
        });
        if self.phase != Phase::Shop {
            self.return_to_map();
        }
        Ok(())
    }
    fn accept_offer(&mut self, offer: Offer) {
        if offer.deck_after.len() > self.supply.entries.len() {
            self.next_entry_id += 1;
        }
        self.supply.entries = offer.deck_after;
        match self.content.rules.rewards.get(&offer.id) {
            Some(crate::content::Edit::Learn { ability }) => {
                self.build.abilities.push(ability.clone())
            }
            Some(crate::content::Edit::Dismantle { relic }) => {
                self.build.dismantle(relic, &self.content)
            }
            _ => {}
        }
        if let Some(grant) = offer.grant {
            self.build.acquire(&grant.id, &self.content);
        }
    }
    pub(super) fn spawn(&mut self) -> Piece {
        let entry = self.preview.take().unwrap_or_else(|| self.supply.draw());
        self.preview = Some(self.supply.draw());
        self.draw_id += 1;
        self.gravity_in = self.interval();
        Piece {
            id: self.draw_id,
            entry_id: entry.id,
            shape: entry.shape,
            power: entry.power,
            x: SPAWN_X,
            y: 0,
            tiles: entry.tiles,
        }
    }

    pub(super) fn finish(&mut self, won: bool) {
        self.summary.push(FightResult {
            battle: self.battle,
            enemy: self.content.text("enemy", self.foe_id()).into(),
            placed: self.placed,
            hp: self.health.hp,
            won,
        });
        let boss = if self.dev_preview {
            usize::from(self.battle) == self.route.len()
        } else {
            matches!(
                self.map().nodes[self.node.as_ref().unwrap()].kind,
                NodeKind::Boss { .. }
            )
        };
        if won && let Some(node) = &self.node {
            self.coins = self
                .coins
                .saturating_add(node_kind(&self.map().nodes[node].kind).1);
        }
        self.phase = if !won {
            Phase::Lost
        } else if boss {
            Phase::Won
        } else {
            Phase::Reward
        };
        self.preview = None;
        self.gravity_in = 0;
        if self.phase == Phase::Reward {
            self.offers =
                self.supply
                    .offers(self.next_entry_id, self.stage(), &self.content, &self.build);
        }
    }
    pub(super) fn choose(&mut self, battle: u8, id: &str) -> Result<Option<Piece>, String> {
        if self.phase != Phase::Reward || self.battle != battle {
            return Err("no reward pending for that battle".into());
        }
        let offer = self
            .offers
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .ok_or("unknown camp offer")?;
        self.accept_offer(offer);
        self.offers.clear();
        if self.dev_preview {
            let stage = self.route[usize::from(battle)].clone();
            self.begin_fight(&stage, battle + 1);
            Ok(Some(self.spawn()))
        } else {
            self.return_to_map();
            Ok(None)
        }
    }
}

pub(super) fn node_kind(kind: &NodeKind) -> (&'static str, u32) {
    match kind {
        NodeKind::Boss { coins, .. } => ("boss", *coins),
        NodeKind::Battle { coins, .. } => ("battle", *coins),
        NodeKind::Elite { coins, .. } => ("elite", *coins),
        NodeKind::Rest { .. } => ("rest", 0),
        NodeKind::Shop { .. } => ("shop", 0),
        NodeKind::Event { .. } => ("event", 0),
    }
}
