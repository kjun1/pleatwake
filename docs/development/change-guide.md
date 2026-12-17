# Find the files for a change

Paths below are relative to [content/](../../content/), [src/](../../src/) or [frontend/](../../frontend/) as indicated. Edit the named file or add a sibling TOML fragment with its schema header. Use a lowercase ASCII letter followed by lowercase letters, digits or underscores. Define each ID once per table. Keep the ID when changing labels. Rules and encounters bytes affect checkpoint compatibility, including whitespace. English and presentation alone do not.

## Definitions and mechanics

Read [loom and supply](../specifications/README.md#loom-and-supply), [resolution order](../specifications/README.md#resolution-order) and [travel](../specifications/README.md#travel-and-inventory). For **every** row run `just validate`, `just check`, then `just play` with the changed kit and route. Restart the runtime after edits. Use `just preview encounter reef cutting` with the relevant stage and deck for isolated fights. Preview alone cannot prove chart reachability.

| Change | Edit or add in order | Impact and specific check |
|---|---|---|
| Character | rules/crew.toml hero then loadout → en/crew.toml hero, loadout and description → presentation/actors.toml rig and tint | Check both unlock thresholds, picker, match size, starting stats and first bag. An existing rig needs no new art. |
| Enemy | encounters/opponents.toml enemy HP and intent list → en/journey.toml → presentation/actors.toml → bind a stage | Verify rig, first forecast and wraparound. Shared enemies affect every referring stage. |
| Enemy action | Add an intent in encounters/opponents.toml, name it in en/journey.toml and order it on the enemy | Delay counts locks. Check due and interruptible cases. Change battle.rs Enemy::intent for a new scheduling rule. |
| Ability | rules/abilities.toml trigger → en/crew.toml name and description → hero list or learn reward | Check first wave vs cascade, owned vs absent. New triggers require content.rs Ability, content/validation.rs and battle.rs. |
| Stage | encounters/combat.toml stage, gravity, reward pool and stage pool → en/journey.toml → map node | Verify an unconditional candidate, payout and camp. Boss stages must omit rewards. |
| Route | Add encounters/NAME.toml map, starts and linked nodes → encounters/expeditions.toml plan → rules/expeditions.toml ordered plans → en/journey.toml run and node labels/descriptions | Select explicitly and by seed. Check every fork terminates at a boss. Reordering plans changes seed selection. |
| Relic | rules/relics.toml base or upgrade → en/camp.toml name, description and base bank → presentation/relics.toml style → starting kit or reward | Confirm slots, conflicts, charge, spend and reset. Unknown styles use generic art. New mechanics need battle.rs. |
| Item or shop stock | Define an edit in rules/rewards.toml, icon in presentation/rewards.toml and text in en/camp.toml. Reference it in encounters/visits.toml with choice text in en/journey.toml | Buy, resume and leave through a free exit. A consumable would need inventory.rs state, campaign commands, snapshot and UI. There is no item table. |
| Deck | rules/decks.toml ordered patterns → en/crew.toml deck → rules/crew.toml loadout | Check one draw per entry each bag including duplicate patterns. Order determines initial IDs. |
| Piece | rules/patterns.toml two tile IDs, row or column and power → rules/decks.toml | Check flip, uneven lock and first-wave power. For new tile codes see rules/puzzle.toml, presentation/tiles.toml and en/crew.toml. New geometry also changes model.rs, puzzle.rs and ui/board.gd. |
| Damage | battle.rs Health::resolve and strike, or authored powers for existing effects | Assert capped amounts, simultaneous lethal cases, parry and event order with `cargo test --locked battle`. Check HUD and reactions against events. |
| New effect | Add a typed variant in content.rs or model.rs, constrain it in content/validation.rs, implement it in battle.rs or inventory.rs, then add a definition and mapping | Run `just schemas` after type changes. Check invalid data, trigger and non-trigger, save replay, wire events and arena/audio consumers. |

## Player and production

Follow [screen ownership](../architecture/README.md#screens) and [source paths](../authoring/README.md). Run `xvfb-run -a just scene-check` for every row and inspect the normal player with `just play`. Commit generated resources with their masters. Keep existing UIDs on moves.

| Change | Edit or add in order | Impact and specific check |
|---|---|---|
| Scene | Add journey/NAME.tscn and its script, instance in journey/journey.tscn, register in journey.gd panels and present, connect action via console.gd | Test focus, keyboard, controller, Back and pause. For a service replacement reuse service.tscn and change visit.tscn. Keep rehearsals in dev/. |
| Screen transition | core/navigation.gd page choice → console.gd open/back and action handling → journey/journey.gd shortcuts | Exercise slow replies, focus loss and return. A new run phase also changes model.rs, runtime/campaign.rs and protocol consumers. |
| UI | ui/game_theme.tres, ui/hud.tscn and hud.gd or the relevant journey scene/script | Use `just preview ui reward`. Check smallest window, focus and long labels. Theme changes propagate across screens. |
| Character image | Edit authoring/art/NAME.ase with `just edit-art neri`. For a new rig add a rigs.tsv row. Run `just art-export`, then map the rig | `just preview character neri`. Inspect all shared tints and frame padding. |
| Animation | Edit tags, cels and durations in the same .ase, export, review actors/performer.gd and arena/arena.gd consumers | `just preview animation neri technique`. Check interruption and victory timing without changing legal actions. |
| Background | Edit default or stage_skies gradients in arena/sky.tscn. sky.gd looks up the stage ID supplied by arena.gd | `just preview encounter reef cutting`. Check unmapped fallback and actor contrast. |
| BGM replacement | Import a composer-supplied licensed stream into assets/audio, retain credits and session, assign audio/playlist.tres slots | `just preview music boss`. Verify fade, silence, mute and shared-stream continuity. Keep the provisional master intact. |
| Sound effect | Add a bar in authoring/sfx/loom-signals.mmp and cues.tsv entry. Run `just sfx-export edge_bank` with the new ID. Bind the WAV under audio/soundscape.tscn Effects and presentation/cues.toml | Wire a new trigger at its event consumer. Check the intended bus, one playback per event and unchanged background stream. |
| Text | Edit en/*.toml by meaning for definitions. For interface copy update scene/script translation keys and locale/en.po where used | Check placeholders, dynamic numbers and wrapping. Some console messages are inline English. |
| Save structure | Follow [storage](../architecture/README.md#storage). Edit protocol/checkpoint.rs for the journal, core/checkpoint.gd for its envelope, core/profile.gd or core/preferences.gd for independent records | Decide version rejection or migration explicitly. Update [contract](../protocol.md), run `cargo test --locked --test journey`, test corrupt data, exact resume and retry. Keep the previous slot on failure. |

## Debug a failed edit

* If a definition loads in preview but the picker omits it, check the loadout, unlock thresholds and run.plans. By default `just validate` checks the checkout and `just play` uses the embedded catalog. If you exported PLEATWAKE_CONTENT_DIR, run `just validate "$PLEATWAKE_CONTENT_DIR"` to check the directory used by the player. The encounter preview always selects the checkout catalog. A running server retains the catalog it opened.
* If an action is rejected, record the last successful snapshot, legal list, active draw ID and outstanding ticket. Replay its JSON inputs with `just simulate`. Check core/link.gd for connection failures and console.gd for deferred saves.
* If the rule works headlessly but a resource is missing, inspect `cargo run --locked -- presentation` and the import log from `just scene-check`. Verify the registry key, actual resource path, UID and export filter before editing game rules.
