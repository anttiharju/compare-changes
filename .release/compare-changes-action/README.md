# compare-changes-action

[![Build](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml/badge.svg)](https://github.com/anttiharju/compare-changes/actions/workflows/build.yml)

The action reads a JSON array of changed paths from a file.
If a path matches a pattern, the `changed` output is `true`. Otherwise, it is `false`.

This is useful to introduce job and step granularity to your workflows. One can save a lot of time (and money by reducing runner usage) by executing long-running jobs conditionally.

## Inputs

Set `changes` to the `changes` output from [find-changes-action](https://github.com/anttiharju/find-changes-action) or [filter-changes-action](https://github.com/anttiharju/filter-changes-action) in the same job.
Set `workflow` to a file under `.github/workflows/` to use its `on.push.paths` patterns.
For inline patterns, set `paths` instead of `workflow`.

The CLI accepts `COMPARE_CHANGES_WORKFLOW` or `COMPARE_CHANGES_PATHS` instead of `--workflow` or `--paths`.
`COMPARE_CHANGES_FILE` supplies the path for `--changes`. The CLI ignores empty input variables.

Set `validate` to `true` to validate repository path patterns before the comparison.
The action passes `validate` to the CLI as `COMPARE_CHANGES_VALIDATE`. The default is `false`.
If validation fails, the action stops without a `changed` output.

Relative paths start at `$$GITHUB_WORKSPACE`.
Only the file path enters the environment, so the array does not count toward the command size limit.

To log the patterns and changed paths, set `COMPARE_CHANGES_DEBUG` to `"true"` at the workflow, job, or step level. The default is `"false"`.

## Trivial example

```yml
# .github/workflows/example.yml
on: [pull_request]
jobs:
  test:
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
          workflow: wildcard/shellcheck.yml # see .github/workflows/wildcard/shellcheck.yml below
          changes: ${{ steps.find.outputs.changes }}
      - if: steps.shellcheck.outputs.changed == 'true'
        name: shellcheck
        run: |
          git ls-files -z '*.sh' | xargs --null shellcheck --color=always
```

Equivalent of the above _can_ be achieved with `on.pull_request.paths`, but the purpose there was to provide a minimal example. `compare-changes-action` is built for advanced use-cases, such as consequtive calls to `compare-changes-action` for extreme step granularity in a CI job. An example can be found in the `compare-changes` repository itself: https://github.com/anttiharju/compare-changes/blob/a11c5fa661f74e12ab476ed8671988e9c64e6892/.github/actions/detect-changes/action.yml

While step-level granularity is a relatively niche use-case, a significantly less niche use-case is to run jobs conditionally in the same workflow. While one could still use `on.pull_request.paths` and setup branch protection rules to require all conditional workflows to pass (pro tip: `skipped` counts as a pass), what one loses there is the ability to have _dependencies_ between long-running jobs.

**With `compare-changes-action` one can define dependencies between jobs using the standard `needs:` GitHub Actions syntax, while still skipping long-running ones based on the files that have changed.**

A very extendable and easy-to-modify monorepo Pull Request workflow can look like this:

```
1. Job that runs find-changes-action and all compare-changes-action steps, so that the conditional `if:` logic is available in step 2
2. (whatever other jobs you actually want to run)
3. A finish-ci job that fails if any of the previous jobs have failed. It's a bright idea to run a validator that checks that all others jobs are listed in its needs.
```

The setup described above makes it fairly simple to work on the CI because one is free to add/remove jobs without coordinating changes to branch protection rules with repository admins.

## More information

Refer to https://github.com/anttiharju/compare-changes
