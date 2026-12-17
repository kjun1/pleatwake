# Source to player

```mermaid
flowchart LR
  ASE[LibreSprite .ase and rigs.tsv] --> Sheet[PNG and tag JSON]
  Sheet --> Frames[SpriteFrames and rigs.tres]
  Score[Composer session and credited samples] --> OGG[battle.ogg]
  Cues[LMMS cue session and cues.tsv] --> WAV[Selected WAV files]
  Frames --> Player
  OGG --> Playlist --> Player
  WAV --> Soundscape --> Player
  Icons[SVG and exported splash] --> Player
  TOML[Presentation IDs] --> Player
  Player --> Export[Linux PCK and license bundle]
```

| Source of truth | Trace and inspect |
|---|---|
| [Rig manifest](../../authoring/art/rigs.tsv) | First column names the .ase master and assets/art PNG + JSON. Second names actors/frames/*.tres and the rigs.tres key. [Actor mappings](../../content/presentation/actors.toml) choose key and tint. Lio shares Neri's rig, Reef Mite shares Kite Mite's. Inspect tags and durations after `just art-export`. |
| [Cue manifest](../../authoring/sfx/cues.tsv) | Each ID maps a bar and duration in loom-signals.mmp to assets/audio/ID.wav. Follow [cue instructions](../../authoring/sfx/README.md), Effects children and [semantic mappings](../../content/presentation/cues.toml). |
| [Score](../../authoring/music/README.md) | Human composer owns pressure-map.mmp. Retain the session, [sample credits](../../authoring/music/samples/CREDITS.txt), terms and provisional OGG. Assign supplied streams in [playlist.tres](../../frontend/audio/playlist.tres). |
| [Runtime artwork](../../frontend/assets/) | Route and relic SVGs are direct sources referenced by journey/route_art.gd and ui/relic_art.gd. project.godot selects the icon and splash. Export [launch.svg](../../authoring/art/launch.svg) to launch.png using the [art instructions](../../authoring/art/README.md#export-for-the-game). Sky gradients live in arena/sky.tscn. Board shapes are drawn in ui/board.gd. |

Keep Godot .uid and .import metadata beside resources. The .godot cache is disposable. [Preview and capture](../production.md#edit--export--preview) use frontend/dev and target/previews. The Linux preset excludes dev resources and tag JSON. [Packaging](../../scripts/package-linux.sh) stages player, runtime and notices in ignored dist/. Never edit a staged copy to fix a source problem.
