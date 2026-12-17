//! One request contract for the game window and CLI. Checkpoints contain only
//! accepted commands; restoring reconstructs a candidate before replacing a run.

use crate::content::{BUNDLED, Launch};
use crate::{
    model::{Action, Event},
    runtime::Game,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub const VERSION: &str = "pleatwake/3";
mod checkpoint;
use checkpoint::Group;
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    New {
        seed: Option<u64>,
        loadout: Option<String>,
        run: Option<String>,
    },
    Snapshot,
    Step {
        action: Action,
    },
    ChooseReward {
        battle: u8,
        reward: String,
    },
    ChooseNode {
        node: String,
    },
    ChooseVisit {
        node: String,
        choice: String,
    },
    Save,
    Load {
        checkpoint: String,
    },
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Input {
    Step { action: Action },
    ChooseReward { battle: u8, reward: String },
    ChooseNode { node: String },
    ChooseVisit { node: String, choice: String },
}
impl Input {
    fn apply(&self, game: &mut Game) -> Result<Vec<Event>, String> {
        match self {
            Self::Step { action } => return game.step(*action),
            Self::ChooseReward { battle, reward } => game.choose(*battle, reward)?,
            Self::ChooseNode { node } => game.choose_node(node)?,
            Self::ChooseVisit { node, choice } => game.choose_visit(node, choice)?,
        }
        Ok(Vec::new())
    }
}

pub struct Session {
    launch: Launch,
    seed: u64,
    loadout: String,
    run: String,
    game: Game,
    groups: Vec<Group>,
    commands: usize,
    too_long: bool,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self::start(seed, Launch::normal(BUNDLED.clone()))
    }
    pub fn start(seed: u64, launch: Launch) -> Self {
        let loadout = launch.content.rules.run.default_loadout.clone();
        let run = launch.plan_for(seed).to_owned();
        Self::from_loadout(seed, launch, loadout, run).expect("validated default loadout")
    }
    fn from_loadout(
        seed: u64,
        launch: Launch,
        loadout: String,
        run: String,
    ) -> Result<Self, String> {
        let game = Game::start_with_loadout(seed, &launch, &loadout, &run)?;
        Ok(Self {
            launch,
            seed,
            loadout,
            run,
            game,
            groups: Vec::new(),
            commands: 0,
            too_long: false,
        })
    }
    pub fn handle(&mut self, line: &str) -> Value {
        serde_json::from_str(line)
            .map_err(|e| e.to_string())
            .and_then(|req| self.execute(req))
            .unwrap_or_else(|error| json!({"ok":false,"error":error}))
    }
    fn execute(&mut self, request: Request) -> Result<Value, String> {
        let events = match request {
            Request::New { seed, loadout, run } => {
                let seed = seed.unwrap_or_else(|| {
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos() as u64
                        & ((1 << 52) - 1)
                });
                let id = loadout
                    .unwrap_or_else(|| self.launch.content.rules.run.default_loadout.clone());
                let run = run.unwrap_or_else(|| self.launch.plan_for(seed).to_owned());
                *self = Self::from_loadout(seed, self.launch.clone(), id, run)?;
                vec![]
            }
            Request::Snapshot => vec![],
            Request::Step { action } => self.run_input(Input::Step { action })?,
            Request::ChooseReward { battle, reward } => {
                self.run_input(Input::ChooseReward { battle, reward })?
            }
            Request::ChooseNode { node } => self.run_input(Input::ChooseNode { node })?,
            Request::ChooseVisit { node, choice } => {
                self.run_input(Input::ChooseVisit { node, choice })?
            }
            Request::Save => {
                return Ok(json!({"ok":true,"version":VERSION,"checkpoint":self.save()?}));
            }
            Request::Load { checkpoint } => {
                self.load(&checkpoint)?;
                vec![]
            }
        };
        Ok(
            json!({"ok":true,"version":VERSION,"seed":self.seed,"snapshot":self.game.snapshot(),"legal":self.game.legal(),"events":events}),
        )
    }
}
