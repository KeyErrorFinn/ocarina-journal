# Contributing

Thanks for helping. Ocarina Journal is a small fan project, and most of what it needs is careful, small changes:
a screen that looks wrong, a stat that counts the wrong thing, a flag in the save that nobody has named yet.

Working with a coding agent? Point it at [`AGENTS.md`](AGENTS.md): the same rules, written for agents.

Before anything else, read the [project rules](docs/RULES.md). They are short, and a pull request that breaks one
can't be merged however good it is. The reasons pull requests most often come back are in
[`docs/DOS-AND-DONTS.md`](docs/DOS-AND-DONTS.md).

## Where does my idea go?

Pick the smallest home that fits:

| Your idea | Where it goes |
|---|---|
| A bug fix, a layout fix, wording, a translation | A pull request |
| Something counted or named wrongly (a stat, a medal, a map item) | An issue with the **Research finding** form, or a pull request with the evidence |
| A new save flag, file format detail or game fact you worked out | [`docs/research/`](docs/research), with every claim marked (see below), plus the code that uses it |
| A new quiz question, medal, map marker kind or Rumor Hunt landmark | A pull request following the guide in [`docs/workflows/`](docs/workflows) |
| A new screen or a bigger feature | An issue first, so we can agree on it before you build it |
| A larger redesign, platform port or integration that improves Ocarina Journal | An issue first to agree on scope, then focused pull requests here |
| A question, or "does this work with my setup?" | [Discussions](https://github.com/KeyErrorFinn/ocarina-journal/discussions) |

## Setting up

Use Windows 10 or 11, or a Linux desktop. Install [Git](https://git-scm.com/), [Rust](https://rustup.rs) stable,
[Node.js](https://nodejs.org) 24 LTS, and [pnpm](https://pnpm.io) 12 to match CI. Install the
[Tauri 2 prerequisites](https://tauri.app/start/prerequisites/) for your system.

- **Windows:** install the Visual Studio Build Tools with the **Desktop development with C++** workload.
  Use the MSVC Rust toolchain and make sure the Microsoft Edge WebView2 Runtime is installed.
- **Linux:** install WebKitGTK 4.1 and GTK 3 development packages. On Debian or Ubuntu, use
  `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev patchelf`.

Open a new terminal after installing the tools. You can build, open the app and run the standard checks without Longshot.

```powershell
git clone https://github.com/KeyErrorFinn/ocarina-journal.git
cd ocarina-journal/app
pnpm install --frozen-lockfile
pnpm tauri dev        # the app, with hot reload for the interface
```

The app finds the game in the usual Longshot folders and picks up the folder of a running Longshot process. Without
a game it still opens, with the screens that need game data showing what is missing.

For browser-only layout review, an optional private report can live at `app/.local/dev-report.json`; it is
ignored by Git and read only in development. Never share or commit reports made from real saves/game data.
Vite's public-directory copying is disabled so private preview files cannot enter production builds. The
favicon is an explicitly bundled source asset.

## Checking your change

From the repository root, run the Rust checks before you open a pull request.

```powershell
rustup component add rustfmt clippy   # only if missing
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

From `app/`, run the frontend checks.

```powershell
pnpm check            # type check, ESLint and Prettier
pnpm build
```

`pnpm format` and `cargo fmt --all` fix formatting for you. Rust is formatted at 120 columns (`rustfmt.toml`),
TypeScript with Prettier (`app/.prettierrc.json`); CSS is kept as one rule per line by hand.

### Tests that need the game

The real-game checks in `oj-gamedata` **skip silently** when `OJ_TEST_GAME` is unset, as it is in CI. A setup
without Longshot should leave the optional real-game variables unset. If your change touches game data
(`crates/oj-gamedata`, `crates/oj-savefile`), run the relevant checks against your own install too:

```powershell
$env:OJ_TEST_GAME = "C:\path\to\built\Longshot\game"
cargo test -p oj-gamedata
```

`crates/oj-gamedata/tests/golden.rs` also takes `OJ_TEST_SAVE` and `OJ_TEST_GOLDEN`; its header explains them.
Say in your pull request which of these you ran and with which Longshot version.

## Marking claims

Facts about the game, its files and the original companion app are marked where they are written:

- **[V]** verified: checked against real files or a real save, and how.
- **[I]** inferred: follows from evidence but wasn't checked directly.
- **[U]** unknown: a guess or an open question.

Never invent an offset, a flag name or a file structure. "Unknown" is a fine answer.

## Pull requests

Contributions build Ocarina Journal itself: fixes, features, research, accessibility, original art and
documentation. Larger ideas are welcome; agree on their scope in an issue before implementation so they can
be developed and reviewed as manageable changes to this app.

- One topic per pull request. Small is good.
- Fill in the template: what changed, what you tested it with (Longshot version, game revision, bridge on or
  off, or no game), and a screenshot for anything visible. Use the no-game state or synthetic data so shared
  screenshots contain no game-derived artwork, text or personal paths.
- For interface changes, check a narrow window (about 450 px wide) and a wide one: the app resizes freely.
- No new dependency without an issue first.
- Don't edit `.github/workflows/` in a feature pull request; open a separate one if CI needs changing.
- Be kind in reviews.

A maintainer may push a small fix to your branch to get it merged rather than ask for another round. How pull
requests are judged is written down in [`.github/maintainer/MAINTAINER.md`](.github/maintainer/MAINTAINER.md).

## Licence

Ocarina Journal is released under the [GNU General Public License v3.0 or later](LICENSE). By contributing you
agree that your contribution is released under the same licence, and that you have the right to release it
(it's your own work, and contains nothing you copied from Nintendo, the game or the original app).
