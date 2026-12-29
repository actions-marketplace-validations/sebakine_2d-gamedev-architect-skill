# /review-loop — verify one change through evidence

Define the review question, target build revision, test device and acceptance criteria. Use templates/REVIEW_PROTOCOL.md. Ask the owner to resolve any ambiguous success condition. Keep gameplay and design files unchanged during review.

1. Choose two relevant perspectives, e.g. gameplay-engineer for event ordering and qa-engineer for retries. Each pass uses only one role. When independent review is available and authorized, provide each reviewer only the same revision, criteria, relevant files and reproduction steps. Exclude author rationale and prior verdicts. Otherwise run sequential passes in distinct sessions and label any shared context self-review.
2. Save separate JSON files per perspective. Consolidate the explicit files for this round only. Compare conflicting claims against a minimal reproduction. Retain disputed claims as unverified. Write the report to a new file in docs/reviews/.
3. Stop for owner decisions on fixes. Queue /resolve with the blocking IDs. After an authorized change, rerun the original reproduction and nearby regression tests on the new revision. Preserve previous reports.
4. End on verified acceptance, an unchanged blocker, missing access, or three rounds, whichever comes first. Report remaining risks, coverage gaps and the next decision. Never treat missing reviewers as approval.
