//! Shared rule values, events and public observations.

use serde::{Deserialize, Serialize};

pub const WIDTH: usize = 6;
pub const HEIGHT: usize = 12;
pub const SPAWN_X: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Left,
    Right,
    Flip,
    SoftDrop,
    HardDrop,
    Wait,
}

impl Action {
    pub const ALL: [Self; 6] = [
        Self::Left,
        Self::Right,
        Self::Flip,
        Self::SoftDrop,
        Self::HardDrop,
        Self::Wait,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Map,
    Shop,
    Rest,
    Event,
    Playing,
    Reward,
    Won,
    Lost,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Column,
    Row,
}

impl Shape {
    pub(crate) fn offset(self) -> (i32, i32) {
        match self {
            Self::Column => (0, 1),
            Self::Row => (1, 0),
        }
    }
}

/// An inventory ID identifies the same entry across repeated draws or a rebind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub pattern: String,
    pub shape: Shape,
    pub power: u8,
    pub id: u32,
    pub tiles: [u8; 2],
}

/// The pair's top tile is at (x,y). Its draw ID is unique within the campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub shape: Shape,
    pub power: u8,
    pub id: u64,
    pub entry_id: u32,
    pub x: i32,
    pub y: i32,
    pub tiles: [u8; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub id: String,
    pub name: String,
    pub damage: u32,
    pub cut_interrupt: bool,
    pub in_pairs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub grant: Option<RelicView>,
    pub icon: String,
    pub id: String,
    pub name: String,
    pub description: String,
    pub deck_after: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightResult {
    pub battle: u8,
    pub enemy: String,
    pub placed: u64,
    pub hp: u32,
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityView {
    pub banks_catch: bool,
    pub id: String,
    pub name: String,
    pub description: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelicView {
    pub style: String,
    pub requires: Option<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub bank: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileView {
    pub effect: TileEffect,
    pub id: String,
    pub code: u8,
    pub name: String,
    pub verb: String,
    pub icon: String,
    pub color: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadoutView {
    pub hero_unlock_after_runs: u32,
    pub puzzle_name: String,
    pub match_size: u8,
    pub unlock_after_runs: u32,
    pub relics: Vec<RelicView>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub hero_id: String,
    pub hero_name: String,
    pub hero_actor: String,
    pub hero_tint: String,
    pub deck_id: String,
    pub deck_name: String,
    pub max_hp: u32,
    pub guard_cap: u32,
    pub start_coins: u32,
    pub deck: Vec<Entry>,
    pub abilities: Vec<AbilityView>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunView {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeView {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub description: String,
    pub next: Vec<String>,
    pub visited: bool,
    pub reachable: bool,
    pub available: bool,
    pub coins: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: u32,
    pub hp_cost: u32,
    pub heal: u32,
    pub coins: u32,
    pub enabled: bool,
    pub purchased: bool,
    pub exit: bool,
    pub offer: Option<Offer>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitResult {
    pub node: String,
    pub choice: String,
    pub name: String,
    pub deck_edit: Option<String>,
    pub hp_delta: i64,
    pub coin_delta: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub puzzle_name: String,
    pub match_size: u8,
    pub loadout_id: String,
    pub loadouts: Vec<LoadoutView>,
    pub coins: u32,
    pub map_nodes: Vec<NodeView>,
    pub node_id: Option<String>,
    pub visit_choices: Vec<VisitView>,
    pub visit_log: Vec<VisitResult>,
    pub runs: Vec<RunView>,
    pub run_id: String,
    pub run_name: String,
    pub deck_name: String,
    pub hero_tint: String,
    pub deck_id: String,
    pub front_count: u8,
    pub stage_id: String,
    pub stage_name: String,
    pub hero_id: String,
    pub hero_name: String,
    pub hero_actor: String,
    pub enemy_id: String,
    pub enemy_actor: String,
    pub enemy_tint: String,
    pub tiles: Vec<TileView>,
    pub abilities: Vec<AbilityView>,
    pub cues: std::collections::BTreeMap<String, String>,
    pub board: Vec<Vec<u8>>,
    pub active: Option<Piece>,
    pub next: Option<Entry>,
    pub landing_y: Option<i32>,
    pub tick: u64,
    pub placed: u64,
    pub interval: u32,
    pub gravity_in: u32,
    pub battle: u8,
    pub phase: Phase,
    pub hp: u32,
    pub max_hp: u32,
    pub guard: u32,
    pub catch_ready: bool,
    pub charged_relics: Vec<String>,
    pub relics: Vec<RelicView>,
    pub enemy: String,
    pub enemy_hp: u32,
    pub enemy_max_hp: u32,
    pub intent: Intent,
    pub deck: Vec<Entry>,
    pub remaining: u32,
    pub offers: Vec<Offer>,
    pub summary: Vec<FightResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Locked {
        id: u64,
        entry_id: u32,
        shape: Shape,
        x: i32,
        y: i32,
        tiles: [u8; 2],
    },
    Clear {
        wave: u32,
        cells: Vec<[usize; 2]>,
        tiles: Vec<u8>,
    },
    Effect {
        source: String,
        target: String,
        kind: String,
        wave: u32,
        amount: u32,
    },
    Spawned {
        id: u64,
    },
    BattleEnd {
        won: bool,
        reason: String,
    },
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Ord,
    PartialOrd,
    serde::Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum TileEffect {
    Strike,
    Guard,
    Heal,
}
