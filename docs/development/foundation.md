# M5 assessment and verification

Baseline [cd163ea](https://github.com/kjun1/pleatwake/commit/cd163eacf0181972b02aec35a697d145cd7543ac) shipped M4 in [#79](https://github.com/kjun1/pleatwake/pull/79), following the [complete run](https://github.com/kjun1/pleatwake/pull/70) and [build choices](https://github.com/kjun1/pleatwake/pull/65). [Decision #80](https://github.com/kjun1/pleatwake/discussions/80) preserves those outcomes. The [roadmap](https://github.com/kjun1/pleatwake/discussions/48) previously assigned M5 to content production. That expansion is now unscheduled.

## Findings at the baseline

| Priority and dependency | Observation → impact and risk | Response |
|---|---|---|
| High, [assessment](https://github.com/kjun1/pleatwake/issues/81) first | The player guide, protocol and catalog each explained parts of combat. Cut examples obscured Gale's shared strike behavior. No single route from a change to its checks. | Index current authorities and distinguish tile identity from effect. Keep existing guide paths used by packaging. |
| High, after baseline replay | model.rs contained board mutation. battle.rs owned draw and offer logic. Validation constructed a battle Build. This coupled authoring to mutable state. | [#82](https://github.com/kjun1/pleatwake/issues/82) separates puzzle and inventory and checks equipment eligibility against an immutable prefix of owned IDs. |
| High, same replay | runtime.rs mixed progression, ECS stepping and projection. protocol.rs mixed request dispatch with replay limits. A display edit could disturb simulation or save compatibility. | Split campaign, snapshot and checkpoint implementations. Keep one World and one accepted-command path. |
| High, after ordinary player baseline | console.gd interleaved key repeat, routing, saves and reconnect. Profiles and disk helpers lived beside screen scripts. Stale inputs could cross a lock. | [#83](https://github.com/kjun1/pleatwake/issues/83) moves services with UIDs, isolates input and navigation and removes write-only run_seed and fresh flags. |
| High, independent of game rules | The art export loop was duplicated and malformed. Bash rejected it before reading rigs.tsv. CI consumed committed exports, hiding the failure. | [#84](https://github.com/kjun1/pleatwake/issues/84) restores one loop and checks script syntax. The schema command now has one maintained recipe. |
| Normal, after module paths settle | A directory per proposed feature would duplicate existing discovery, scene inheritance and resource paths. Rules/encounters file changes affect save revisions. | [#85](https://github.com/kjun1/pleatwake/issues/85) preserves four domains, co-located scenes and the existing tool wrappers. No empty item or stage subsystem. |
| High, after integration | Existing catalog tests could pass while new definitions were unreachable in the picker. File names in the UID cache can mislead package inspection. | [#86](https://github.com/kjun1/pleatwake/issues/86) runs an isolated extension crossing and checks the mounted pack. |

## Cost of extending the game

Counts refer to edited definition files for one change when using existing fragments. Several changes can share a file. The combined [rehearsal](../testing/README.md#extension-rehearsal) used five catalog files and no production code changes.

| Change tested | Files and dependencies | Observable result |
|---|---|---|
| Crew with an existing technique | 3, rules, English and actors | Weaver appeared and departed with its chosen deck. |
| Enemy and rig substitution | 3, encounters, English and actors | The new opponent loaded the Heron frames. |
| Stage and chart | 3, encounters, English and ordered plan list | A shop led to the new boss. Existing node text was reused for the shop. |
| Relic | 3, rules, English and style | Needle banked on the first clear and spent on the second. |
| Deck | 2, rules and English | Two owned Razor copies repeatedly refilled the bag. |
| Display | No source edit for a supported size | The settings screen applied 960 × 540 and a fresh reader recovered it. |
| Service scene | 1 inherited scene and 1 registry assignment | TestShop served the real leave action. A top-level page additionally needs routing, focus and Back handling. |

## Regression evidence

On Linux x86_64, `just check` passed before and after, with 12 unit and 25 integration tests. The final headless suite also passed in the Dev Container. Use the two winning paths in [ui_smoke.gd](../../frontend/dev/ui_smoke.gd) for reproduction. Start Neri on migration with seed 3 and Lio on lee_passage with seed 0. For each stop choose its node, then its listed visit (exit both shops with leave_market) or send one wait before each steering string, each letter as left/right/flip, and a hard drop. Choose the listed camp reward with its battle number. Save after every stop. All 182 JSON lines, including events and opaque saves, matched the M4 executable byte for byte.

Both ordinary UI runs ended at the boss with the same HP and coins as before (Neri 24/6, Lio 8/13). The suite also covered loss, retry, profile recovery, shop stock, settings, disconnection and exact Continue. The separate extension run reached results. LibreSprite regenerated all four sheets, metadata and frame resources without a tracked difference. Runtime source assets had no byte-identical duplicates and each non-metadata asset had a reference. This scan cannot prove every animation is reachable. The exported Linux archive passed checksum, mounted-resource inspection and two launches with a saved lock between them. The resumed frame showed the field, preview, deck, both actors and forecast.

## Remaining limits

The console still coordinates asynchronous save, exit and reconnect replies. Keep those transitions together unless an independent client needs them. The snapshot shares Entry and Offer values with gameplay, so review serialization when editing them. A new effect needs typed behavior and presentation checks. The current English interface includes inline messages. Profile unlocks are local to the player. The tests use a virtual display and Dummy audio. Physical controller behavior, listening quality and balance require separate evidence.
