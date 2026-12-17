# Contributing to Pleatwake

Read the [handbook](docs/README.md) and find your change in the [edit guide](docs/development/change-guide.md). Start from main on a focused branch. Link an issue with the affected decision or developer operation and an observable acceptance check. Discuss changes of direction before treating them as current design.

1. Install rustup and mise. Follow [setup](README.md#develop) or use the [headless container](docs/production.md#dev-container). Run `just doctor`. Use `mise exec -- just` if your shell does not activate mise.
2. Record the starting seed, content revision, kit, chart and inputs for a rule change. Keep the public contract stable during moves. Pair editable masters with inspected exports and retain licenses.
3. Write English documentation, comments and player copy. Use Google-style Python docstrings. Update the relevant handbook entry and [checks](docs/testing/README.md). Keep local profiles, generated caches and distributions out of Git.
4. Use Conventional Commits. Separate moves from behavior changes where practical. Open a PR against main (identify the base for stacked changes), link the issue and decision, and describe the observable result, commands, environment and gaps. Keep CI green. A replay establishes outcomes, while player and listening reports require human observation.

Release maintainers follow the [Linux procedure](docs/production.md#build-and-release). Preserve old archives and publish only a verified main commit.
