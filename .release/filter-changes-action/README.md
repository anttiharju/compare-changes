# filter-changes-action

[![Build](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml/badge.svg)](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml)

This action filters a JSON array of changed files with one GitHub Actions path pattern.
The action writes the paths that match to a file in their original order.

The action accepts the output from [find-changes-action](https://github.com/anttiharju/find-changes-action).
Its `changes` output works as the `changes` input for [compare-changes-action](https://github.com/anttiharju/compare-changes-action).
The filter action does not require a repository checkout.

## Usage

Pass the file path between steps in the same job.

```yml
on: [pull_request]
jobs:
  shellcheck:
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

      - id: filter
        uses: anttiharju/filter-changes-action@v${PKG_MAJOR_VERSION}
        with:
          changes: ${{ steps.find.outputs.changes }}
          filter: .github/** # we are only interested in CI shell scripts

      - id: shellcheck
        uses: anttiharju/compare-changes-action@v${PKG_MAJOR_VERSION}
        with:
          changes: ${{ steps.filter.outputs.changes }}
          paths: |
            **.sh
            .shellcheckrc

      - if: steps.shellcheck.outputs.changed == 'true'
        name: shellcheck
        run: git ls-files -z '.github/*.sh' | xargs --null shellcheck --color=always
```

In this example, only changes under `.github/` can trigger the ShellCheck command.
The ShellCheck command checks tracked shell scripts under `.github/` when the step runs.

## Inputs

| Input              | Required | Description                                           |
| ------------------ | -------- | ----------------------------------------------------- |
| `changes`          | Yes      | Path to a file with a JSON array of changed paths.    |
| `output-file-path` | No       | Path for the JSON file with the changes array.        |
| `filter`           | Yes      | One path pattern, applied to each file independently. |

Relative paths start at `$$GITHUB_WORKSPACE`.

The action passes `filter` to the CLI as `COMPARE_CHANGES_PATHS` and `changes` as `COMPARE_CHANGES_FILE`.

To log the input paths, set `COMPARE_CHANGES_DEBUG` to `"true"` at the workflow, job, or step level. The default is `"false"`.

## Output

The `changes` output contains the absolute path to the JSON file.
By default, the action creates a unique file in `runner.temp`.
If you set `output-file-path`, the action creates missing directories and replaces the contents of the specified file.
The file contains a JSON array of paths that match `filter`.
If no paths match, the file contains `[]`.
To keep the input file unchanged, use a different path for `output-file-path`.

## More Information

The source code and release workflows are in [compare-changes](https://github.com/anttiharju/compare-changes).
