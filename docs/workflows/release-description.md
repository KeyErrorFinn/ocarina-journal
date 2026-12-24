# Writing a release description

Every GitHub release uses the layout of [v1.2.0](https://github.com/KeyErrorFinn/ocarina-journal/releases/tag/v1.2.0).
Write the body by hand after the draft's packages are verified (see [release.md](release.md)); the workflow's own
one-line body is only a placeholder.

**Title:** `Ocarina Journal vX.Y.Z` (with the `v`).

**Body, in this order:**

1. **Summary paragraph.** One or two sentences: `Ocarina Journal X.Y.Z adds/fixes ...`. Then the update note: `It is a
   drop-in update for <earlier versions>: install it over the top and your data is kept.` Then: `It contains no game
   files; it reads your own saves and game files.`
2. **`## Downloads`** with the table below, then `Checksums are in SHA256SUMS.txt, and ocarina-journal-X.Y.Z-source.zip
   is the corresponding source. Everything is unsigned.`

   ```
   | System | File |
   |---|---|
   | Windows 10/11 (x64) | `Ocarina.Journal_X.Y.Z_x64-setup.exe` (installs for the current user; updates earlier versions in place and keeps your data) |
   | Linux (x86_64), any distribution | `Ocarina.Journal_X.Y.Z_amd64.AppImage` (`chmod +x`, then run) |
   | Debian, Ubuntu | `Ocarina.Journal_X.Y.Z_amd64.deb` (`sudo apt install ./Ocarina.Journal_X.Y.Z_amd64.deb`) |
   | Fedora, openSUSE | `Ocarina.Journal-X.Y.Z-1.x86_64.rpm` (`sudo dnf install ./Ocarina.Journal-X.Y.Z-1.x86_64.rpm`) |
   ```
3. **`## What's new`** (`## What's fixed` for a release that only fixes). Bullets, each starting with a bold lead-in
   (`- **Lost Woods map.** ...`). These are the changelog entries condensed to plain sentences, not pasted verbatim.
   - **A minor release (X.Y.0)** lists only its own changes.
   - **A patch release (X.Y.Z, Z > 0)** lists every version from X.Y.0 up to itself, newest first, each under its own
     `### X.Y.Z` heading. 1.3.2 has `### 1.3.2`, `### 1.3.1` and `### 1.3.0`; 1.4.0 starts a new series and has only
     `### 1.4.0`... unless it is the only version, in which case no sub-heading is needed. Use the changelog (`python
     scripts/release-notes.py X.Y.Z`) as the source so nothing is dropped.
   - A feature made of parts (the second screen) names every part, one bullet or sub-bullet each.
4. **`## Validation`** (one short paragraph): which hosted checks passed and on which platforms, that digests were
   checked, and a link to `docs/releases/X.Y.Z-validation.md` when one exists. Public text assumes the maintainer
   tested everything they asked about; do not add "untested" caveats, but do not claim Linux gameplay was checked.
5. **`## VirusTotal`**, placed just before the closing lines. Scan every package with VirusTotal and paste the output of
   `$env:VT_API_KEY = "<key>"; python scripts/virustotal.py "<folder holding the downloaded packages>"` (PowerShell,
   from the repository root): a table of file, SHA-256 and a link to each result. If an engine flags a package, edit in a plain explanation (for example APEX, a
   machine-learning engine, flags the unsigned Windows installer in every release so far; the other 69 find
   nothing). Uploads to VirusTotal are public, so only scan files that are already public release assets. Get a free
   key from the VirusTotal profile page; never commit it or paste it into a description.
6. Closing lines: `Full list of changes: [CHANGELOG.md](https://github.com/KeyErrorFinn/ocarina-journal/blob/vX.Y.Z/CHANGELOG.md).`
   and `Not affiliated with or endorsed by Nintendo or the Longshot project.`

Keep private paths, review prompts and personal data out. Assets attached to every release: the four packages,
`ocarina-journal-X.Y.Z-source.zip` and `SHA256SUMS.txt`.

Set the title and body with `gh release edit vX.Y.Z --title "Ocarina Journal vX.Y.Z" --notes-file <file>`.
