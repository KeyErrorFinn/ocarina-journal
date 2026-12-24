# Document and use a save flag

Saves (`progress.sav`) store values under the **murmur3 hash** of each flag's name (`oj_savefile::flag_hash`).
Names come from the game's own data; nothing here may be guessed and presented as fact.

1. **Find it.** The examples in `crates/oj-gamedata/examples/` help: `hashguess` prints the hash of
   each candidate name you give it, `flagprobe` prints the values a save holds for the names you list, and `bymldump`
   and `msgraw` show the game files that name flags. Compare a save from before and after the event (keep both, and
   the names file below, outside the repository). In PowerShell, from the repository root:
   ```powershell
   cargo run -p oj-gamedata --example hashguess -- "DefeatedEnemyNum.Enemy_Stalfos_Weak"   # prints the hash in decimal, then the name
   '0x{0:x}' -f <decimal hash>   # the same hash in hex, for the names file
   cargo run -p oj-gamedata --example flagprobe -- "<names.json>" "Defeat" "<progress.sav>"
   ```
   `flagprobe` prints the names containing the word (here `Defeat`) that the save has. You write `names.json`
   yourself, with one entry per flag: `{ "0x<hash in hex>": [["<flag name>", "<type>"]] }`.
2. **Write it down** in `docs/research/GAME_STATE_AND_SAVE_FORMATS.md` (or `GAME_MAPS.md` for map things): the name,
   its type, what sets it, and a mark: **[V]** with how you checked it, **[I]** or **[U]**.
3. **Read it.** Top-level flags can be found with `GameData::find`. Members of a struct (such as
   `HavePlayedEvent.Npc_Dream_FirstTalk`) can't: read them with `sav.get(flag_hash("Struct.Member"))`.
   Treat a missing flag as unknown (`None`), not as false.
4. **Test it** with your install in PowerShell: `$env:OJ_TEST_GAME = "<folder>"; cargo test -p oj-gamedata`. Don't add the save to the
   repository; describe values in the test or the docs instead.
5. Say in the pull request which Longshot version and which save situation you checked.
