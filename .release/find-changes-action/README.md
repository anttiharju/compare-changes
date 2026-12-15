# find-changes-action

[![Build](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml/badge.svg)](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml)

People tend to start crafting custom scripts and setups to run logic in GitHub Actions conditionally. What they usually fail at are:

1. Accuracy
2. Performance
3. Composability
4. Maintainability

All of this across `push`, `pull_request`, `merge_group` events with the `rebase`, `merge commit`, and `squash` merge strategies. Leading to various sorts of annoyances.

They also have a tendency to couple the change detection logic with the custom need at hand, and when that need changes, it's nontrivial to get things right again if one managed to work them out over time.

**`find-changes-action` gets all of this right:**

1. The pesky corner cases of having an accurate list of changes across the different scenarios have been worked out.
2. It runs in seconds, even on big repositories! (because it doesn't clone all of the git history)
3. It writes the changed paths to a JSON file. Other steps in the same job can reuse that file.
4. It has a built-in validation mode (see [validation example](#validation-example) below)
   - It supports _re-use_ of conditional workflow patterns across compare-changes-action calls and native GitHub Actions by being able to ingest workflows that set `on.push.paths`!
     - Run either `compare-changes --validate` as part of your CI to ensure your patterns stay up-to-date over time and run https://github.com/mpalmer/action-validator (which uses compare-changes the Rust library!) to validate your workflow stubs (see [workflow stub example](#workflow-stub-example) below).

## Trivial example

```yml
name: find-changes
on: [pull_request]

jobs:
  example:
    runs-on: ubuntu-latest
    steps:
      - name: Checkout
        uses: actions/checkout@v7
        with:
          persist-credentials: false

      - name: Find changes
        id: find
        uses: anttiharju/find-changes-action@v${PKG_MAJOR_VERSION}

      - name: Echo changed files
        shell: sh
        env:
          FILE: ${{ steps.find.outputs.changes }}
        run: |
          cat "$$FILE"
        # ["foo/bar", "baz"]
```

## Output

The `changes` output contains the absolute path to the JSON file.
The action creates a unique JSON file in the directory specified by `output-path`.
The default directory is `runner.temp`.
If the directory does not exist, the action creates it.
Relative paths start at `$$GITHUB_WORKSPACE`.
The file contains a JSON array of changed paths or `[]` for no changes.

In the same job, pass the `changes` output to the `changes` input of [filter-changes-action](https://github.com/anttiharju/filter-changes-action) or [compare-changes-action](https://github.com/anttiharju/compare-changes-action).
For a different job, transfer the file as an artifact.

## Renamed files

The `include-renamed-paths` input controls whether the output includes the old path of a renamed file. It defaults to `true`.

For example, if a commit moves `scripts/build.sh` to `tools/build.sh`, the array contains both paths. A pattern such as `scripts/**` matches the change.

Set `include-renamed-paths` to `false` to use Git rename detection. The array then contains only the new path.

The CLI keeps Git rename detection by default. Use `compare-changes --find --no-renames` to list both paths.

## Inputs

| Input                   | Required | Default       | Description                                     |
| ----------------------- | -------- | ------------- | ----------------------------------------------- |
| `include-renamed-paths` | No       | `true`        | Include the old path when Git detects a rename. |
| `output-path`           | No       | `runner.temp` | Directory for the JSON file.                    |

## Validation example

```sh
$ compare-changes --validate
Validating patterns:
✓ 5 in .github/workflows/wildcard/shellcheck.yml
✓ 3 in .github/actions/detect-changes/action.yml:11
✓ 4 in .github/actions/detect-changes/action.yml:19
✓ 3 in .github/actions/detect-changes/action.yml:28
✓ 3 in .github/actions/detect-changes/action.yml:36
✓ 3 in .github/actions/detect-changes/action.yml:44
✓ 3 in .github/actions/detect-changes/action.yml:52
✓ 3 in .github/actions/detect-changes/action.yml:60
✓ 5 in .github/actions/detect-changes/action.yml:68
✓ 7 in .github/actions/detect-changes/action.yml:78
✓ 3 in .github/actions/detect-changes/action.yml:95
✓ 4 in .github/actions/detect-changes/action.yml:103
✓ 4 in .github/actions/detect-changes/action.yml:112
✓ 3 in .github/workflows/plan.yml:34
✓ 53 patterns across 14 files match at least one file!
```

## Workflow stub example

```yml
permissions: {}
on:
  push:
    branches:
      - wildcard
    paths:
      - "**.sh"
      - ".shellcheckrc"
      - "flake.nix"
      - "flake.lock"
      - ".github/workflows/wildcard/shellcheck.yml"
jobs:
  wildcard:
    runs-on: ubuntu-latest
    steps:
      - run: |
          true
```

```yml
name: GitHub Action documentation
permissions: {}
on:
  pull_request:
    paths:
      - ".github/workflows/example.yml"
      - ".github/workflows/wildcard/shellcheck.yml"
      - "**.sh"
      - ".shellcheckrc"
jobs:
  test-example:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - name: Checkout
        uses: actions/checkout@v7
        with:
          persist-credentials: false
      - name: Find changes
        id: find
        uses: anttiharju/find-changes-action@v${PKG_MAJOR_VERSION}
      - id: shellcheck
        uses: anttiharju/compare-changes-action@v${PKG_MAJOR_VERSION}
        with:
          workflow: wildcard/shellcheck.yml # storing the stub workflow under wildcard/ prevents it from polluting your repository's $$url/actions UI!
          changes: ${{ steps.find.outputs.changes }}
      - if: steps.shellcheck.outputs.changed == 'true'
        name: shellcheck
        run: git ls-files -z '*.sh' | xargs --null shellcheck --color=always
```

## Checkout

Find changes supports `pull_request`, `merge_group`, and `push`. For other events, the action fails before cache setup or checkout.

This action assumes that your repository does not have a directory named `.tmp-anttiharju-compare-changes` for how it uses `actions/checkout` internally. It does not replace your existing checkout. A `.gitignore` file with `*` in `.tmp-anttiharju-compare-changes` hides the temporary files from your Git status. The action also removes the temporary directory and its checkout credentials after use, including after a failed step.

If you need repository files, use `actions/checkout` separately. This way composability of the steps is retained and this action does not need to pass through all inputs and outputs of `actions/checkout`.

## More information

Refer to https://github.com/anttiharju/compare-changes
