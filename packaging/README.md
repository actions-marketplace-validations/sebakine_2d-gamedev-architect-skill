# Package manager templates (unverified / not published)

Neither Scoop nor Homebrew is a live, verified distribution channel for GDA yet.

- `scoop/gda.json.tmpl` — Template rendered locally by `python tools/package_candidate.py` into `dist/candidate/scoop-gda.local.json` using the real SHA-256 of the built `gda-x86_64-pc-windows-msvc.zip` archive. Do not commit a manifest with placeholder hashes or unpublished release URLs.
- `homebrew/gda.rb.tmpl` — Source-build formula template requiring a real tagged source tarball `sha256` and live `brew install --build-from-source` verification on macOS/Linux before publication.

Before promoting either channel to supported status:
1. Publish the tagged release archive and public `SHA256SUMS.txt`.
2. Render the manifest strictly from the verified release checksums.
3. Run a clean install and `gda --version` check with the real package manager on the target OS.
