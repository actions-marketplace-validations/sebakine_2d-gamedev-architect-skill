# Evidence format

Use a new directory under docs/reviews per revision and round. Write one JSON object per reviewer file. Use the same revision string and scope of work for all participants in a round. Required top-level JSON fields per reviewer file: `revision` (such as `room-build-17`), `reviewer` (such as `qa-engineer`), `mode` (`independent` or `self-review`), `scope` (tested build and gaps), and `findings` (array of finding objects).

Required fields for each finding entry: `id` (`QA-01`), `severity` (`high`), `status` (`open`), `summary` (`Key count increases after reload`), `location` (`inventory_script line 42`), `evidence` (`Save with 1 key. Reload twice. Expected 1, observed 3.`), and `action` (`Restore inventory once and replay both reloads.`).

Use unique reviewer names and globally unique finding IDs within each round. Keep IDs across revisions. Use independent only when the reviewer had fresh context, otherwise self-review. Every field is required. Use single-line text. Empty findings are valid only after recording scope and limitations.

Severity: critical for data loss or unsafe release, high for a broken core path, medium for recoverable regressions, low for minor polish. Status: open for reproduced issues, unverified for hypotheses or missing tests, verified for retested fixes. Verified evidence must describe the retest outcome. Never remove a finding to clear a gate.

Compile explicit review files from one revision into a single Markdown report listing reviewers, coverage gaps and all findings sorted by severity. Any unresolved critical or high finding blocks ship readiness; zero findings alone does not establish full coverage.
