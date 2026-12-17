# List the production tasks.
default:
    @just --list

# Headless Rust development. No creative desktop applications required.
setup:
    rustup show active-toolchain
    cargo fetch --locked

doctor:
    @tools/doctor.sh

setup-player:
    tools/setup-host.sh player

setup-authoring:
    tools/setup-host.sh authoring

setup-export:
    tools/setup-host.sh export

build:
    cargo build --release --locked

check: scripts-check
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    just validate

# Parse development and release scripts without launching creative applications.
scripts-check:
    @for script in play.sh tools/*.sh tools/author-app tools/godot scripts/*.sh; do bash -n "$script" || exit 1; done

# Validate a live catalog, including cross-file references.
[positional-arguments]
validate directory="content":
    cargo run --locked -- validate-content "$1"

# Regenerate the four checked-in editor schemas from the Rust types.
schemas:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo run --quiet --locked -- schema | python3 -c 'import json,pathlib,sys; [pathlib.Path("content/schemas",name+".schema.json").write_text(json.dumps(schema,indent=2,ensure_ascii=False)+"\n",encoding="utf-8") for name,schema in json.load(sys.stdin).items()]'

# Play JSON Lines from stdin using the same session as the window.
simulate:
    @cargo run --quiet --locked -- stdio

play:
    ./play.sh

art-export:
    tools/art-export.sh
    python3 frontend/dev/import_frames.py

# Open a layered character document in the same tool used by the exporter.
[positional-arguments]
edit-art actor:
    tools/author-app libresprite "authoring/art/$1.ase"

edit-music:
    cd authoring/music && ../../tools/author-app lmms pressure-map.mmp

edit-sfx:
    tools/author-app lmms authoring/sfx/loom-signals.mmp

music-export:
    tools/music-export.sh

# Render only the named cues; preserve the backing and every unselected one-shot.
[positional-arguments]
sfx-export +ids:
    tools/music-export.sh --sfx "$@"

asset-export: art-export music-export

editor:
    tools/godot --editor --path frontend

[positional-arguments]
preview kind id *args:
    tools/preview.sh "$@"

# Capture a real preview as a short MP4 with sound and a still frame.
[positional-arguments]
capture kind id *args:
    PLEATWAKE_CAPTURE=1 tools/preview.sh "$@"

# Exercise the real editor scene using inputs, not a product debug mode.
scene-check:
    #!/usr/bin/env bash
    set -euo pipefail
    profile=$(mktemp -d)
    trap 'rm -rf -- "$profile"' EXIT
    export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" PLEATWAKE_TEST_PROFILE=1
    tools/godot --headless --path frontend --import
    PLEATWAKE_CONTENT_DIR="$PWD/content" cargo run --quiet --locked -- presentation > "$profile/presentation.json"
    tools/godot --headless --path frontend --script res://dev/check_assets.gd -- "$profile/presentation.json"
    ./play.sh --display-driver x11 --audio-driver Dummy --script res://dev/ui_smoke.gd

package:
    scripts/package-linux.sh

# Select a temporary crew and chart through the normal player.
extension-check:
    #!/usr/bin/env bash
    set -euo pipefail
    profile=$(mktemp -d)
    trap 'rm -rf -- "$profile"' EXIT
    export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" PLEATWAKE_TEST_PROFILE=1
    export PLEATWAKE_CONTENT_DIR="$profile/content"
    cp -R content "$profile/content"
    for domain in rules encounters en presentation; do
        cp "tests/fixtures/extension/$domain.toml" "$profile/content/$domain/extension.toml"
    done
    sed -i '/^plans = /s/\]$/, "test_pass"]/' "$profile/content/rules/expeditions.toml"
    just validate "$profile/content"
    ./play.sh --display-driver x11 --audio-driver Dummy --script res://dev/extension_smoke.gd
