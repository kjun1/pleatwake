# Pleatwake handbook

Start with the [player guide](PLAY.md) for controls or [contributing](../CONTRIBUTING.md) for setup and review. To locate an edit, use the [change guide](development/change-guide.md).

| Question | Maintained answer | Update when |
|---|---|---|
| What decisions should a landing create? | [Design and vocabulary](design/README.md) | The intended experience changes |
| What happens today? | [Rules and progression](specifications/README.md) | A rule or lifecycle changes |
| Who owns it? | [Architecture and transitions](architecture/README.md) | State, dependencies or ordering change |
| What can a client send? | [Wire and checkpoint reference](protocol.md) | Requests, replies or compatibility change |
| How do I supply content? | [Catalog](../content/README.md) and [asset paths](authoring/README.md) | Definitions, mappings or masters change |
| How do I build or ship? | [Studio setup and release](production.md) and [recipes](../justfile) | Tool versions or distribution change |
| What proves the edit works? | [Testing](testing/README.md) and [M5 audit](development/foundation.md) | Checks change, or new evidence qualifies the audit |

These pages describe the checkout. Rust owns executable rules, TOML owns concrete values, Godot owns player presentation. Resolve disagreements against a reproducible observation and update the relevant page in the same PR. [Discussions](https://github.com/kjun1/pleatwake/discussions) preserve rationale and proposals, including experiments that predate this game. [Issues](https://github.com/kjun1/pleatwake/issues) define work and open questions, the [board](https://github.com/users/kjun1/projects/2) tracks priority and progress, [milestones](https://github.com/kjun1/pleatwake/milestones) define outcomes and [releases](https://github.com/kjun1/pleatwake/releases) preserve shipped builds. A proposal or old build does not establish a current rule.
