# In-app name reader (`oj-gamedata`)

A save file stores only flag hashes. This crate names them from the player's **own** Longshot game folder, so the app
needs no Python and no external tool. Everything is read-only.

## What it reads

| Game file | Used for |
|---|---|
| `Pack/ZsDic.pack.zs` | zstd dictionaries for the game's compressed files |
| `GameData/GameDataList.Product.<n>.byml.zs` | every flag by hash, its type, enum values, defaults; the revision |
| `Mals/USen.Product.<n>.sarc.zs` (`ActorMsg/PouchContent.msbt`, `Enemy.msbt`) | what the game calls songs, enemies, chest contents |
| `Banc/<folder>/<map>_Dynamic|_Static.bcett.byml.zs` | placed chests, Gold Skulltulas, heart pieces and containers, bosses, the Hall's statues (with positions) |
| `RSDB/PouchActorInfo...`, `RSDB/Challenge...` | songs, and the story and side-quest lists |

Formats handled: zstd frames (with and without the game's dictionary), SARC, BYML (both byte orders, hash-keyed maps),
MSBT (UTF-8). The save side is `oj-savefile`.

## Verification

`crates/oj-gamedata/tests/golden.rs` compares the output with the report that Longshot's save editor (unmerged PR #1655)
makes for the same game and save. On this PC's install and slot 1 it matched on all 11 categories, **476 entries**
(id, label, area, have, of, note), and on every slot's totals. Building the whole catalogue takes about half a second.

Run it yourself (it needs your files, so it is opt-in and nothing of the game is in the repo):

```
OJ_TEST_GAME=<game folder> OJ_TEST_SAVE=<…/save/<user id>> OJ_TEST_GOLDEN=<report.json> cargo test -p oj-gamedata --release -- --nocapture
OJ_TEST_REAL=1 cargo test -p ocarina-journal --lib      # the app's own discovery and caching
```

## In the app

The Tauri backend finds the game folder (`OJ_GAME`, else the folder of the running `longshot.exe`, else the newest build
under `%USERPROFILE%\Games\Longshot`) and the saves under `%APPDATA%\Longshot\save`, builds the report once per change of
the saves, and serves it to the UI. A hand-made `report.json` (`OJ_REPORT`, or `%LOCALAPPDATA%\OcarinaJournal`) is a
fallback only when the game folder cannot be read.

## Covered

All 19 categories of the reference tool: equipment, items, masks, upgrades, songs, quest items, hearts, heart
containers, heart pieces, rupees, chests, Gold Skulltulas, dungeon maps/compasses/boss keys, small keys, bosses, the Hall
of Fallen Foes, story, side quests and mini-games, plus each slot's place, age, in-game clock and save date. The golden
test compares **619 entries** and every slot's totals and info.

## Hall rematch records (verified)

The game keeps each timed rematch as a struct flag `DreamWorld_TimeTrial.<enemy gyaml>` (for example
`DreamWorld_TimeTrial.Enemy_Stalfos`) with members `HaveRecordedTime` (Bool), `BestTimeFrame` (Float) and one more Float.
23 enemies and bosses have one. The three boss-rush trials use `DreamWorld_BossRushBestTime` and
`DreamWorld_BossrushBestTime_01/_02` (Float) with `DreamBossStage_HaveRecordedTime_BossRush[_01/_02]` (Bool). The names
came from the game's event flows and the flag list, then were confirmed by membership in the list.

**[V]** A read-only check of 45 active and backup saves matching Longshot v3.2.0 (game revision 2982123) found
no recorded rematch or boss-rush time. It checked the record flag and positive float together for each trial.

**[V]** A single rematch counts 60 per second (`HALL_FPS`). On 2026-12-24, with Longshot nightly-1000, a Gohma rematch
the game timed at 1:12.10 was saved as 4326.193, which is 72.10 seconds. The record flag was set in the same save.

**[V]** Trials use the same 60. The save also keeps the game's own minutes, seconds and hundredths for each trial
(`DreamWorld_BossrushResultMinute_01`, `...Second_01`, `...MilliSecond_01`), and all three agree with them: 20589.03 is
5:43.15 (`_01`), 48623.07 is 13:30.38 (`_02`) and 98075.04 is 27:14.58 (all bosses). 216,000 is only the value of a trial
with no record, which explains the [Longshot report](https://git.magicbean.dev/MagicBeanDev/Longshot/issues/4017) of
216,000 beside a 30-minute display: the default of the separate minutes flag is 30.

**[V]** The game cuts a time off at the hundredth and does not round it: with the live timer stopped at 25313.969 (421.899
seconds) its own flags read 7:01.89.

**[V]** Boss rematches and trials do not raise the boss defeat counter: `DefeatedEnemyNum.Enemy_DungeonBoss_Gohma` was 1
before and after a Gohma rematch, and Morpha's was still 1 after beating it in a trial. Ordinary counters do rise: one
rematch against the two `Enemy_Stalfos_Weak` took theirs from 5 to 7 (best time 2328.0007, shown by the game as 38.80),
and Gohma's larvae went from 9 to 12. Other mini-bosses have not been checked. The save has no count of rematches won.

The Bronze, Silver, Gold and Master tiers belong to the phone app.

## Provenance and legal

The catalogue rules follow mooki's save-editor work (PR #1401), included in TrashPanda's live-map work (PR #1655).
The Rust implementation was written from that logic and checked against its output. For distribution it is
conservatively treated as adapted GPL-3.0-or-later work, with attribution and source; see
[the provenance review](LICENSING_PROVENANCE.md). General legal limitations remain in
`RISKS_AND_LIMITATIONS.md`. If the PR changes before it merges, this crate's rules may need to follow.

## Kill counters and the daily stats

On Longshot 3.2.0 [V], the Guay flock leader and Big Stalchild each share the regular enemy's statue unlock. This was
checked against `Presence.FlagName` in `EnemyMuseum`. Both variants also inherit the regular enemy's `EnemyCommonParam`,
whose `DefeatedNumGameDataHash` targets the regular counter and whose `IsIncrementDefeatedNumOnDeath` is enabled [V].
In six saves, the regular counters were positive and both variant counters were zero. The report matched the raw
counters in each save [V]. A variant defeat is therefore expected to count with its regular enemy [I], and the exact
change on a field kill still needs before-and-after gameplay verification [U]. Hall of Foes groups each pair in one
row and shows any separate count the save records.

The white and black Iron Knuckles are inside Ganon's Castle, and the silver and Nabooru variants are in the Spirit
Temple [V, checked against their battle placements]. Each has its own defeat counter.

`DefeatedEnemyNum.<enemy gyaml>` (Int) is a real per-enemy kill count, not just a defeated flag. The report now carries it
as `count`, and My Journey has a "Foe Slayer" medal on the total (tiers 100, 300, 500 and 1,000, the thresholds seen in a
walkthrough of the original app; this app's own medal). The counters behind Today's Record (grass cut, pots, jumps, rolls,
sword swings, rocks lifted) were searched for in the game's flag list, its text, its event flows and its binary and
**not found by any name**, so Today's Record cannot show them. Zelda Notes itself leaves traces in the binary
(`ZeldaNote_%02d`, `ExecuteZeldaNotesSendRupee`) but no matching save flag exists under those names.

## Journal on disk and the other two modes

- The journal is saved to `%LOCALAPPDATA%\OcarinaJournal\journal.json` every ten seconds and when the game disconnects.
  A game restart no longer wipes the day. At 05:00 the finished day moves to `history.json` (up to 120 days), shown on
  the History screen.
- **Bridge off, game running:** "Turn on the bridge…" shows the exact line it would add to `longshot_env.txt`, makes a
  timestamped backup copy first, and writes only after the button press (`confirm: true`). The game must be restarted.
- **Game not running:** "Start Longshot with the bridge…" starts `bin\longshot.exe` with `HOS_CONTROL` set for that launch
  only and `--user %APPDATA%\Longshot` so it uses the real saves. That `--user` argument was found by trial (a direct start
  without it mounts a new empty folder inside the game folder); whether the Launcher passes the same is unverified.
