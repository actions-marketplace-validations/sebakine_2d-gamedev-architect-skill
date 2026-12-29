# GDA composite action · local candidate

These options apply to this working tree. The published v1.2.0 action still builds with the old checks and writes an index. The example assumes a trusted copy of the candidate has been checked out at `.github/actions/gda` and the game is in `My Game`. Use a runner with Cargo, Bash and Python 3.10+ available as `python3`.

```yaml
- name: Review game
  id: gda
  uses: ./.github/actions/gda
  with:
    root: My Game
    validate: 'true'
    strict: 'true'
    index: 'false'
    slop: 'true'
    review-files: '["reports/QA review.json", "reports/architecture.json"]'
    sarif-out: reports/game review.sarif
- name: Show available counts even on failure
  if: always()
  env:
    ARCH: ${{ steps.gda.outputs.findings }}
    SLOP: ${{ steps.gda.outputs.slop-findings }}
  run: echo "Architecture=$ARCH Slop=$SLOP"
```

All inputs are passed as data through environment variables. Relative paths start at the workspace, including review paths. Use a JSON array for paths with spaces, one path per line, or the legacy space-separated list. Paths must resolve inside the workspace. Choose a separate output ending in `.sarif` or `.sarif.json`. A valid report replaces that file, including when reviews contain blockers. An invalid report leaves any previous file intact. Use a fresh destination per run to avoid stale data.

By default validation requires state, architecture findings fail the step, the index is off, and slop is off. Set `validate: 'false'` for doctor, `strict: 'false'` to collect architecture findings without failing on them, or `index: 'true'` to opt into writes. Enabling slop runs it strictly, including warnings. The action finishes independent checks before returning failure. Missing outputs indicate a disabled or failed check. SARIF represents supplied reviews only. The action does not upload reports.

The cache key covers platform, Rust version, manifests, bundled content and source. Cargo still verifies build freshness with the lockfile. Cache hits and runner-specific behavior require hosted validation. The action driver is tested locally with the compiled CLI and disposable workspaces.
