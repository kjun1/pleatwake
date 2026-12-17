# Verification by risk

Run from the repository root. Use a disposable profile for destructive scenarios. The scene recipe isolates its own XDG directories.

| Change | Check and expected evidence |
|---|---|
| Rules and inventory | `just check` runs formatting, Clippy, unit tests and the builds, journey, content and contract suites. Compare exact applied amounts, order, next draw, eligibility and state after rejected inputs. |
| Catalog | `just validate` checks the live directory. `cargo test --locked --test content` compares generated schemas, live fragments and embedded data. Test an invalid reference as well as a usable addition. |
| Communication and persistence | Pipe the [example requests](../protocol.md) to `just simulate`. Save, load in a fresh session, compare snapshot, legal inputs and next draw. Expect empty replay effects and no mutation after an invalid load. |
| Presentation | `xvfb-run -a just scene-check` imports resources, checks the presentation manifest and runs normal keyboard, controller and pointer paths. Inspect a real frame and listen on a sound device for creative edits. Dummy audio proves routing only. |
| Distribution | Follow [release verification](../production.md#build-and-release). Check checksum, licenses and excluded assets, launch the unpacked player twice and continue a saved lock. |

For a deterministic comparison, keep the original executable and feed identical JSON lines to both binaries with the same embedded catalog. Include explicit seeds, waits, placements, visits, rewards and saves. Compare stdout with `cmp`. A failed request is evidence only if rejection was expected. See [M5 evidence](../development/foundation.md).

For manual review start at title, change display and keys, choose a crew and chart, inspect preview and telegraph, play through a shop and a camp, suspend, continue, lose and retry. Confirm the edited deck carries forward and resets on retry. Check history separately. Record the exact build and observations. Automated wins cannot establish enjoyment, accessibility or mix quality.

## Extension rehearsal

Run `xvfb-run -a just extension-check`. The recipe copies the catalog to a temporary directory, overlays [four domain fragments](../../tests/fixtures/extension/) and registers the plan in that copy. [The test](../../frontend/dev/extension_smoke.gd) uses the real title, picker, chart and battle, swaps an inherited shop view, and wins with two vertical groups. The first four tiles bank a new Edge relic. The next four spend it for the final five damage. No fixture enters the embedded catalog.

For a local unpacked build, run `tools/godot --headless --main-pack "$PWD/path/to/bin/pleatwake-player.pck" --script "$PWD/frontend/dev/check_package.gd"` with the actual PCK path. The mounted pack must contain main.tscn and exclude dev/. The UID cache may still contain names of excluded scripts.
