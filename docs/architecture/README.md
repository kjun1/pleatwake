# How the player runs

[Decision #80](https://github.com/kjun1/pleatwake/discussions/80) preserves [M4 ownership](https://github.com/kjun1/pleatwake/discussions/71). One crate keeps Rust ownership and a single lockfile. Private modules separate reasons to change. A second workspace package would need an independent consumer or release lifecycle.

## Processes

```mermaid
flowchart LR
  Launcher[play.sh] --> Server[Rust local server]
  Launcher --> Player[Godot main.tscn]
  Player <-->|WebSocket JSON| Server
  CLI[stdio client] <--> Session
  Server --> Session --> Game[One ECS World per session]
  Catalog[Validated catalog] --> Game
  Player --> Files[Godot user directory]
  Resources[Scenes and imported assets] --> Player
```

## Dependencies

Arrows point from consumer to dependency. Model contains shared value types and serializable observations. World resources and board operations stay private. An offer is a concrete preview also used to commit the edit. A checkpoint never serializes an ECS World.

```mermaid
flowchart TD
  main --> protocol --> runtime
  protocol --> checkpoint[protocol/checkpoint]
  checkpoint --> runtime
  runtime --> campaign[runtime/campaign]
  runtime --> snapshot[runtime/snapshot]
  runtime --> battle
  battle --> puzzle
  battle --> inventory
  campaign --> inventory
  campaign --> battle
  inventory --> content
  battle --> content
  snapshot --> content
  puzzle --> model
  content --> model
```

| Owner under src/ | Input → output, lifetime and invariant | Verification |
|---|---|---|
| content.rs, content/ | Directory or embedded fragments → shared Content and Launch. Validate IDs, eligibility and map termination before indexing. | content |
| puzzle.rs | Board + Piece → legal moves, landing and ordered waves. Mutate only the fight's grid. | battle and runtime unit tests |
| inventory.rs | Build, Supply + catalog → draw or proposed Offer. One of each entry per bag, no mutation on preview. | inventory, builds |
| battle.rs | Health + board, intent and build → applied effects in lock order. HP persists, banks reset. | battle, builds |
| runtime/campaign.rs | Campaign methods select stops, apply visits and offers, spawn and finish. Reject stale decisions before mutation. | journey |
| runtime.rs | Game owns World, Chute entity, Loom, Campaign and Turn. One legal step runs advance then settle on a single thread. Drain events once. | runtime, contract |
| runtime/snapshot.rs | Game::snapshot borrows world → owned read model with resolved IDs and labels. No draws or time. | contract, journey |
| protocol.rs, protocol/checkpoint.rs | Session::handle parses one line, applies input, records accepted commands and returns JSON or an error. Restore by replay into a candidate. | contract, journey |

## Run phases

```mermaid
stateDiagram-v2
  [*] --> Map: new
  Map --> Playing: combat node
  Map --> Shop
  Shop --> Shop: purchase
  Shop --> Map: exit
  Map --> Rest
  Map --> Event
  Rest --> Map: choice
  Event --> Map: choice
  Playing --> Reward: ordinary or elite win
  Reward --> Map: choose once
  Playing --> Won: boss win
  Playing --> Lost: HP or entrance
  Won --> [*]
  Lost --> [*]
```

## One fight

```mermaid
stateDiagram-v2
  [*] --> Falling
  Falling --> Falling: move, flip, soft drop or tick without lock
  Falling --> Lock: hard drop or blocked descent
  Lock --> Waves
  Waves --> Waves: clear and compact
  Waves --> Victory: enemy down
  Waves --> Response: enemy survives
  Response --> Loss: hero down
  Response --> Banks: survives retaliation or cancellation
  Banks --> Loss: blocked spawn
  Banks --> Falling: promote preview
```

## Screens

Godot keeps one main scene. The console owns the last acknowledged observation, menu stack, pending request and exit plan. Its page mapping selects the visible child. Journey binds controls and emits proposals. Arena, HUD and soundscape consume observations and effects. A finish may delay revealing choices. It never determines a win.

```mermaid
flowchart LR
  Title --> Selection --> Chart
  Title --> Records --> Title
  Title --> Settings
  Chart --> Visit --> Chart
  Chart --> Battle --> Camp --> Chart
  Battle --> Results --> Title
  Results -->|retry| Chart
  Chart --> Inspect
  Chart --> Pause
  Visit --> Pause
  Battle --> Pause
  Pause --> Settings
  Pause --> Inspect
  Pause -->|save| Title
  Title -->|continue fight| Pause
  Title -->|continue other stop| Saved[Saved page]
```

Back restores the previous page. Pause and focus loss suppress input and time. The per-console input buffer drops stale piece IDs. InputMap owns bindings. No global game singleton is needed.

## Request order

```mermaid
sequenceDiagram
  participant UI as Console
  participant Link as LocalRuntime
  participant S as Session
  participant G as Game
  Link->>S: snapshot on open
  S-->>Link: initial observation and catalog choices
  Link-->>UI: observed signal
  UI->>Link: new or one action
  Link->>S: JSON request
  S->>G: validate and apply
  alt accepted
    G-->>S: effects and current state
    S-->>Link: observation and legal moves
  else rejected
    S-->>Link: ok false and error
  end
  Link-->>UI: observed signal
```

One outstanding request prevents reply reordering. After disconnect, reconnect from the in-memory checkpoint or seeded origin and replay acknowledged tail commands, then pause. See the [contract](../protocol.md).

## Loading content

```mermaid
flowchart LR
  TOML --> Discovery[content/files.rs]
  Discovery --> Build[build.rs embeds fragments]
  Discovery --> Live[Content::from_dir]
  Build --> Merge
  Live --> Merge
  Merge --> Types[Strict typed tables]
  Types --> Validation[References and route graph]
  Validation --> Launch --> Game
  Types --> Schemas[Editor schemas from Rust types]
```

## Storage

```mermaid
flowchart TD
  Commands[Accepted inputs] --> Journal[Grouped journal]
  Journal --> Save[Opaque checkpoint and voyage token]
  Save --> Slot[journey.save]
  Slot --> Check[Version, revision, origin and limits]
  Check --> Replay[Replay in candidate session]
  Replay -->|success| Swap[Replace session without effects]
  Check -->|failure| Keep[Keep current session]
  Replay -->|failure| Keep
  Save -->|terminal| Record[Record token in profile.json]
  Record -->|success| Clear[Clear active slot]
  Settings --> Preferences[preferences.cfg]
```

The console requests saves after starting or loading, route decisions, locks, a tail of 36 accepted commands, recovery and explicit suspension. Godot writes a temporary file then renames it. Profile and preferences have independent readers. A corrupt profile can be backed up and reset. Frame progress, sound, menus and queued input are transient. The [asset flow](../authoring/README.md) is independent of these files.

## Godot ownership

| File under frontend/ | State and boundary | Check |
|---|---|---|
| main.tscn, console.gd | Compose one player. Turn actions into requests, correlate acknowledgements, arbitrate pause, exit and recovery. No local HP or reward calculation. | Suspend with a reply pending, then retry after a loss. |
| core/link.gd | WebSocketPeer, timeout and pending flag per connection. Emit observed or disconnected. | Drop a connection with an unconfirmed input. |
| core/battle_input.gd | Held keys, fractional clock, three buffered actions per player. Take only a current legal action or due wait. | Hold, release, pause and change piece under load. |
| core/navigation.gd | Stateless phase, overlay and finish flag → page and music context. | Check camp and results before and after the last pose. |
| core/run_memory.gd, core/checkpoint.gd | Confirmed origin, checkpoint and command tail in memory. One opaque disk slot. | Compare exact Continue and reconnect snapshots. |
| core/profile.gd, core/preferences.gd | Persistent history and unlock IDs separately from window, bus and key settings. | Reset an unreadable profile and retain slot and settings. |
| journey/ | Screen controls own focus and tentative selections. Bind latest state, emit action signals. visit.tscn selects the inherited service view. | Compare enabled buttons with visit choices. |
| ui/, actors/, arena/, audio/ | Display board and offers, play authored poses, map cues and crossfade playlist slots. Keep tweens, playback and animation queues transient. | Check manifest, interrupt a fade, observe a real lock and exit. |
| dev/ | Disposable profiles, rehearsal and inspection scripts only. | Mount the export and check that dev/ is absent. |
