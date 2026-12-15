# compare-changes

[![Build](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml/badge.svg)](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml)

The `changes` output from [find-changes-action](https://github.com/anttiharju/find-changes-action) points to a JSON file.
`compare-changes-action` reads that file. It uses patterns from the `workflow` file or the inline `paths` input.
For a workflow file, `workflow-key` selects the list of patterns. The default is `on.push.paths`.
If a changed path matches, the action sets the `changed` output to `true`.

This is useful to introduce job and step granularity to your workflows. One can save a lot of time (and money by reducing runner usage) by executing long-running jobs conditionally.

## More information

There is additional documentation available on

- [crates.io](https://crates.io/crates/compare-changes) and
- https://github.com/anttiharju/find-changes-action
- https://github.com/anttiharju/filter-changes-action
- https://github.com/anttiharju/compare-changes-action

## Installation

### Cargo

CLI

```sh
cargo install --features=cli compare-changes
```

Library

```sh
cargo add compare-changes
```

### Brew

```sh
brew install anttiharju/tap/compare-changes
```

### Nix

Via [anttiharju's nur-packages](https://github.com/anttiharju/nur-packages).

## License

The following licenses apply to this project:

- [docs/github](../docs/github/workflow_syntax.md) are under **Creative Commons Attribution 4.0**, see [docs/github/LICENSE](../docs/github/LICENSE)
- Everything else is under the **MIT License**, see [LICENSE](../LICENSE)
