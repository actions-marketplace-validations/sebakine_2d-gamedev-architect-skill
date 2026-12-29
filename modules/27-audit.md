# /audit — assess a specific build

Agree on the revision, device, performance goal and requested scope. Run read-only gda doctor ROOT --json and gda analyze ROOT --json if available. If not, inspect engine markers, state, changed scenes and tests manually. Do not generate a local index without a request.

Check these tracks separately with one role per pass: architecture and reset ownership, input and accessibility, performance under load, persistence and export readiness. Sample one critical path through a win, loss, restart and reload. Check for duplicate listeners after restart. Compare measured p95 with the agreed device budget. Missing physical device results remain unverified.

Use templates/REVIEW_PROTOCOL.md. Separate observed failures from hypotheses. Report uncovered tracks, severity, evidence and the smallest next check per finding. Keep secrets and private save contents out of all reports. Escalate blockers to /resolve. An audit alone cannot authorize a release.
