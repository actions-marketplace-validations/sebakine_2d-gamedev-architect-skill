# GDA composite GitHub Action

In [GitHub Marketplace](https://github.com/marketplace/actions/gda-2d-gamedev-architect-check), choose **Use latest version** for the current snippet. The adjacent menu can show older releases. For GDA v1.5.0, use `@v1.5.0` or pin [the release commit](https://github.com/sebakine/2d-gamedev-architect-skill/commit/e5c5a42514f7931bdf5e1bb9c9c267622593b6ea) by its full SHA. Existing workflows pinned to older tags need an explicit update.

Run GDA state validation, static architecture checks, AI-slop detection, PNG asset auditing, WAV audio auditing, and optional SARIF report generation in CI. Use a runner with Cargo, Bash, and Python 3.10+ (`python3` or `python` on Windows). Pin releases by commit SHA or tag (`v1.5.0` includes `validate`, `strict`, `index`, `slop`, `assets`, `assets-strict`, `audio`, `audio-strict`, and `review-files`; prior `v1.3.0` supports `validate`, `strict`, `index`, `slop`, and `review-files`).

```yaml
- name: Review game
  id: gda
  uses: sebakine/2d-gamedev-architect-skill@v1.5.0
  with:
    root: My Game
    validate: 'true'
    strict: 'true'
    index: 'false'
    slop: 'true'
    assets: 'true'
    assets-strict: 'true'
    audio: 'true'
    audio-strict: 'true'
    review-files: '["reports/QA review.json", "reports/architecture.json"]'
    sarif-out: reports/game review.sarif
- name: Show available counts even on failure
  if: always()
  env:
    ARCH: ${{ steps.gda.outputs.findings }}
    SLOP: ${{ steps.gda.outputs.slop-findings }}
    ASSETS: ${{ steps.gda.outputs.assets-findings }}
    AUDIO: ${{ steps.gda.outputs.audio-findings }}
  run: echo "Architecture=$ARCH Slop=$SLOP Assets=$ASSETS Audio=$AUDIO"
```

All inputs are passed as data through environment variables (never interpolated inline in shell commands). Relative paths resolve inside `GITHUB_WORKSPACE`, including review files and SARIF output. Use a JSON array for paths with spaces, one path per line, or a space-separated list. Choose a separate output ending in `.sarif` or `.sarif.json`. A valid report replaces that file even when reviews contain blockers; an invalid report leaves any previous file intact.

By default `validate: 'true'` requires `docs/STATE.md`, `strict: 'true'` fails on architecture findings, and `index`, `slop`, `assets`, `assets-strict`, `audio`, and `audio-strict` are off. The driver finishes all independent checks before returning failure so every enabled count and SARIF output is still written on exit 1. SARIF represents supplied review reports only; the action does not upload reports automatically.

The build cache key hashes platform, architecture, `rustc -vV`, manifests, bundled runtime files, and `src/*.rs`. The driver is covered by local unit/integration tests against the compiled CLI on disposable workspaces; hosted multi-OS runner behavior should be verified in your target repository workflow.
