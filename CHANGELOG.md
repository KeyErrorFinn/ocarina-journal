# Changelog

Notable changes, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
versions follow [Semantic Versioning](https://semver.org/). Add a line under **Unreleased** in any pull request
that changes what players see.

## Unreleased

## 1.6.0 - 2026-12-24

- Switching floors on a dungeon map keeps the same spot and zoom in view, instead of moving the map each time.
- Dungeon maps let you choose a Water Temple water level or an alternate room layout when the game provides one.
- Linux can start newer Longshot builds with the bridge on through a selected Launcher AppImage. Longshot no longer
  inherits the library paths of Ocarina Journal's own AppImage.
- Second Screen reports Windows Public network profiles and looks for a firewall rule for its local port.
- Updating on Windows takes one step: run the new installer and choose OK. It closes the app, keeps your settings and
  journal data, and opens the new version. This also works when updating from older releases.
- Hall of Foes also writes rematch and trial times out in words, such as 1m 12s 100ms, and cuts them off at the
  hundredth like the game, where some showed 0.01 seconds too much. The times are now checked against the game.

## 1.5.4 - 2026-12-17

- **Scrollbars and remembered position.** Scrollable pages show a bronze thumb over a transparent track. Hall of Foes
  and Rumor Hunt pick up where you left off when you return from Home or a detail page.
- **Iron Knuckle names and locations.** Hall of Foes distinguishes the four variants and shows where to find them,
  including before the save records a defeat.
- **Swarm variants in Hall of Foes.** The Guay flock leader and Big Stalchild appear with the regular foes. Their details
  show a separate defeat count when the save records one.

## 1.5.3 - 2026-12-09

- **Fixed the Adult Graveyard chest count.** Dampé's race uses one finish-line chest with several possible rewards.
  The map now counts that chest once and still tracks the race's Piece of Heart separately.

## 1.5.2 - 2026-12-05

- **Live tracking works with newer Longshot nightlies again.** From nightly-1007 the game's live data has a new name,
  so the journal linked but stayed on "waiting for gameplay". The app now asks for either name, takes any new one
  Longshot lists, and failing that reads the game another way.
- **Start game and game detection follow the renamed game program** (`longshot-game.exe`), which only starts through
  Longshot's own builder.
- **Custom and renamed folders are found by themselves.** While Longshot or its launcher runs, the app notes where it
  runs from and which save folder the game is using, and looks there again later.
- **Second screen with a VPN on.** It now listens on your home network's address, not the VPN's.

## 1.5.1 - 2026-12-03

- **Longshot mods load when you start the game from the journal.** On a newer launcher's profile, **Start game** now
  starts it as the launcher does, with the profile's mods.
- **Start game uses the profile you chose.** With newer builds, a game started by itself played the launcher's last
  profile instead, and Longshot's latest code refuses to start that way at all. The app now goes through the version's
  `Longshot.exe`, which may update the game first, as it would from the launcher.

## 1.5.0 - 2026-12-02

- **Controller support (Windows: Xbox-style controllers and the Switch Pro Controller).** Off until you switch it on in
  Settings. The app only reads the controller, so the game still receives what you press.
  - **Open and close from the game** with X and a left stick click, or buttons you record yourself. Pressing it again
    can hide the app, or leave it on screen over the game while your controller goes back to playing.
  - **Move around the app:** the D-pad or left stick jumps between buttons, A selects, B closes a card or goes back,
    LB and RB switch tabs or ages. Gold corners mark where you are, and a strip along the bottom says what each button
    does there.
  - **Maps:** the left stick is a pointer that reaches every marker, the right stick moves the map and the triggers
    zoom.
  - **Pick your controller** in Settings, from the ones found, and check each button with a live test.
- **Installs kept in the launcher's own folder are found,** where `versions` and `profiles` sit directly in
  `LongshotLauncher`.
- **Newer Longshot builds are found and read.** Nightly builds and the new launcher no longer unpack the game's files
  into a `romfs` folder; the app now reads them in place from your own `.nup`, using the index Longshot writes, and
  looks in the new launcher's folders and profiles. A running game is found whether its program is in `bin` or not.
- **Moved or renamed folders are searched for.** If Longshot changes where it keeps games or saves, the app looks
  for what is in them, in its folders and any its launcher writes down. Of several installs it uses the one played
  last.
- **The right save slot with the new launcher.** The app read the game's working copy of the saves, which is rewritten
  at every start, so any slot could look newest. It now reads the saves themselves.
- **Game folder setting.** Settings can now point the app at your game, for a portable launcher or an unusual place.
- **Clearer folder settings.** The game and save folder settings draw what the right folder looks like and which one to
  pick, and confirm what was found in the one in use.
- **Bridge set-up for newer builds** writes `longshot_env.txt` where they read it, in your launcher profile so it
  stays through Longshot updates.
- **Switching ages no longer moves the map** in the area Link is standing in.

## 1.4.2 - 2026-12-02

- **Nine items have the right age.** The game places them in both ages' maps, so the app listed them for both. Now
  Adult only: the Heart Pieces reached by a bean ride in Death Mountain Crater, on Death Mountain Trail, at the Desert
  Colossus and in the Graveyard, the one from Dampe's race, and the Gold Skulltulas reached by a bean ride at the
  Desert Colossus and in the Lost Woods and behind the Zora's Fountain rocks. Child only: the Lake Hylia crawl space
  Gold Skulltula. Checked against Map Genie's maps of the remake.
- **The Lake Hylia crawl space Gold Skulltula is on the Lake Hylia map.** It sits just off the painted edge of the
  lake's picture, so it was listed under Hyrule Field. It also has its own spoiler now. Reported on Reddit.

## 1.4.1 - 2026-12-02

- **Percentages round down.** A completion of 99.9% now reads 99%, so 100% appears only when every item is done.
- **Completion shows both ages.** The completion button on the world map reads "Completion 87% (Child 92%)": every
  item counted once, with the age picked on the map in brackets. An area's button reads "Area Completion 87% (Child
  92%)", and its sheet shows both numbers. The Completion Progress sheet lists each area's Child and Adult
  percentages next to its overall one.
- **Kokiri Forest's cliff chest is gone.** The Purple Rupee chest on the cliff at the west edge cannot be reached (flying
  to it with debug tools only falls out of bounds), so it no longer counts against completion.
- **Gerudo Valley's two Child chests are gone.** The Red Rupee chest by the Lens of Truth has a separate flag in each
  age's map, and opening it as Adult Link never ticked the Child copy, which Child Link cannot reach. Only the Adult one
  counts now, and the Green Rupee chest beside it is marked Adult only. The valley's chests are renumbered 1 to 5.
- **Ages confirmed in play now win over the game's placement files.**
- **Kakariko Village's Purple Rupee chest counts once.** The game keeps two flags for it, one in each of the village's two
  adult maps, so the app listed it twice and opening it ticked only one. It is now one chest, done when either flag is
  set.
- **Spoilers for the Heart Pieces, Gold Skulltulas and heart containers**, from two public guides to the remake
  (RPGSite's Gold Skulltula guide and KeenGamer's Heart Piece guide), put in our own words with the source named on
  each. 26 Heart Pieces and 13 Gold Skulltulas are tied to one item exactly (by what the game's files say about it: a
  minigame, a soft-soil spot, an age), two more Heart Pieces keep their earlier hand-written tips, and the rest list
  the few candidates the guide gives for that area. Where the files can't tell entries apart, the spoiler lists every
  Gold Skulltula the guide gives for the area instead of guessing. Each heart container names the boss
  that leaves it. Chests have no guide spoiler yet.

## 1.4.0 - 2026-11-26

- **Child and Adult on the map.** The world map has a Child/Adult switch that filters collectible counts and opens area
  maps in the selected era. Collectible details show their placement era when the player's files specify one. Shared
  collectibles keep one completion state; unspecified-era items stay visible rather than guessing their age
  restrictions.
- **"Needed as" reminder.** Location maps show a note below the era switch when collectibles exclusive to the other
  era are still needed, naming Child or Adult on a separate line. Completed, shared and unspecified-era entries do not
  trigger it.
- **Magic bean soil on the map.** A new "Magic bean soil and rides" layer (Filters, off until you switch it on) marks
  the ten soft-soil spots on their area maps: Death Mountain Crater and Trail, Desert Colossus, Gerudo Valley, the
  Graveyard, Kokiri Forest, Lake Hylia, the Lost Woods (two) and Zora's River. Tapping one draws the route its magic
  bean ride takes, as a dashed loop with arrows showing the way it goes (it starts at the soil) and a dot at every
  place the ride lets you off. A small card in the corner keeps the map and route in view. The spots and routes come
  from your own game files, and paired second screens get them too.
- **Overlapping map markers sit side by side.** Markers that would cover each other (a chest and the Piece of Heart in
  it, two Skulltulas in one tree, a soil spot beside a chest) are set in a row on a soft pill instead of piled up. How
  close counts follows the zoom, so zooming in pulls them apart again.
- **Hyrule Field spoilers.** The locked Piece of Heart chest (Chest 2) and the Business Scrub Piece of Heart (Heart
  piece 4) now say what they need: the chest has no key (a fairy's note beside it, read as Adult Link, says the lock
  was left undone, so open it as Child Link) and the scrub wants a password that another fairy's note, also only there
  as Adult Link, gives. The scrub's long game name in brackets is shortened to "Business Scrub".
- **Hyrule Castle's buried Skulltula.** The Gold Skulltula under the soil that opens with the Song of Storms is marked
  as Child Link only (the game's files don't say), so the Adult view reminds you it still needs Child Link, and its
  spoiler says how to reach it.
- **Hyrule Castle's grotto and Gossip Stones are on the map.** Rumor Hunt only read scenes with Child or Adult in their
  name, and the castle's has neither, so its hidden grotto (the one the Song of Storms opens) and its three Gossip
  Stones were missing. They are now places on its map and in Rumor Hunt, for both ages. The "Nothing to show here"
  note also no longer appears while landmarks or bean soil are showing.

## 1.3.1 - 2026-11-25

- Tile notification dots now share their acknowledged state between the desktop and paired browsers. Opening a
  tile on either clears its notification on the other screens. Rumor Hunt discoveries, visited landmarks, explored
  Lost Woods rooms, quiz best scores and reward unlocks also sync through app-owned progress on the PC. Existing
  local progress is imported; map filters, window options and other display preferences stay per device. Game
  files and saves remain read-only.
- Scanning the second-screen QR code in an already paired browser now checks the existing session before
  starting pairing again. The pairing script remains available when a scanner omits the session cookie on
  its initial navigation but the browser includes it on subsequent requests. Cookie protection is unchanged.
- New browsers still receive the scanned pairing code automatically, then ask for the separate 4-digit code.
  Disconnected and expired sessions must still pair again.

## 1.3.0 - 2026-11-25

- Selected map pictures take priority over queued preloads. New background downloads pause until the selected
  picture finishes decoding, then resume; an existing download for the same picture is reused.

- Opening Map fetches every area's encoded pictures, eras and dungeon floors in the background, without
  blocking the world map. Reopening Map retries failed downloads, and the game-picture preference is respected.
- Location, era and floor changes keep the current view visible until the chosen destination has decoded,
  then switch directly to it. The decoded cache retains eight pictures plus active views, avoiding the large
  memory cost and initial delay of decoding the entire catalogue on a phone.
- A second screen detects an unreachable app even if its WebSocket stays open. Reachability checks and reconnect
  attempts time out, returning to the page checks again, and stale responses cannot dismiss the disconnect screen.

- **Settings page.** The three dots are now a settings cog that opens a full Settings page instead of a sheet: Status
  (connection, game and app versions, the game and save folders), Save folder, Updates, Window and About, each in its
  own card, with switches in place of the old checkbox. A "Second screen" card is laid out for showing the journal
  read-only on another screen.
- **Second screen.** Show your journal, maps, tapestry, ocarina and saves progress on a phone, tablet or second monitor,
  read-only. It is off until you turn it on in Settings, then starts again with the app. The parts:
  - **This PC or your network.** By default only this PC can reach it. "Allow other devices on my network" opens it to
    your home network, on this PC's private address only (never every address).
  - **QR code pairing.** On the network setting the app shows a QR code. Scanning it opens the page with the pairing
    code filled in, so only the 4-digit code is left to type. By hand, the page asks for the pairing code, then the
    4-digit code.
  - **A 4-digit code that refreshes every minute.** It is hidden in the app until you press Show, has a countdown, and is
    always typed on the other device, never put in an address.
  - **Rate limiting.** Pairing tries are limited to 6 a minute with a countdown on the page, and 20 wrong tries in a row
    replace the codes.
  - **Nothing before pairing.** A device that hasn't paired is sent only a small pairing page: no part of the app, no
    pictures, no data, and no flash of the app first.
  - **Connected screens.** Settings lists every paired device by name (such as "iPhone · Safari") and address, with a
    Disconnect button on each, and "New code" signs them all out.
  - **Stays paired.** Devices stay paired, also after restarting the app, until you disconnect them, make a new code, or
    one stays away for 7 days (using the page, or having it open, starts the 7 days over).
  - **Disconnect from the phone.** The page's own Settings has "Disconnect this device".
  - **Add to home screen.** That Settings page also has "Add to home screen" (an install button where the browser offers
    one, written steps otherwise).
  - **Loads fast.** Maps, tapestry (and its pictures), lore and rumors are loaded as soon as the page opens, so they
    aren't blank when you open them.
  - **If the app closes.** The page says it can't reach the app and reconnects by itself when the app is back.
  - **Window name.** While the second screen is on, the window's name shows how many devices have the page open.
  - **Read-only and private.** The page can't start the game or change anything, and never receives your folder paths.
  Details: `docs/research/SECOND_SCREEN.md`.

## 1.2.0 - 2026-11-24

- **Update check.** The menu has a "Check for updates" button that asks GitHub for the newest release and, if there is
  one, offers to open its page. The menu also shows which version you have. The app also checks once when it starts (a switch in the same panel turns that off) and, if a newer version exists, asks whether you want it: "yes" opens the release page, and nothing is downloaded or installed for you. This is the
  app's only network call: one plain HTTPS request, no identifier, nothing downloaded or installed for you.
- **Choose your save folder.** If the app picks the wrong saves (or none), the menu now has a "Save folder" box with a Browse button: pick or paste
  the folder that holds your `slot_00`, `slot_01`, ... folders, or the one above it. The choice is remembered and the
  app only reads it. The automatic search also looks for the saves Longshot's launcher keeps a few folders above the
  game build (`LongshotLauncher-data/user`), and uses whichever saves changed most recently.
- **Lost Woods map.** The game's own picture of the Lost Woods is only foliage, so the app now draws the maze over it
  from the game's walkable volumes for the maze floor, read from your game files, with the four real exits labelled
  (Kokiri Forest, Sacred Forest Meadow, Goron City, Zora River). A setting can reveal the maze only as you explore it.
- **Exit arrows** are redrawn: a gold badge with a double chevron that points where the exit leads. Link's heading
  arrow and the "go to Link" arrow are redrawn too.
- **Display filters** all start switched off, for a clean map, and the app keeps what you switch on. The filter button
  now says "Filters" with a funnel and a count of what is on, and its sheet has "Turn all on" and "Turn all off".
  Filters saved before this version are reset to off once; your other map settings are kept. It also no longer
  overlaps the "go to Link" button.
- **Spoiler button** in an item's popup. It is hidden until asked for, then shows what your own game files say: what a
  chest holds, where the item sits relative to the nearest exit or Gossip Stone, and what the game calls it. Hand-written
  tips can be added in `app/src/data/tips.ts`.
- **Visited landmarks.** Gossip Stones, grottos and the other Rumor Hunt landmarks are marked on the map once Link has
  stood right beside one while the app was connected. The save has no flag for speaking to a stone or entering a
  grotto (each stone's own flag stays unset even after using the Mask of Truth), so "visited" only means you were
  there. It is kept apart from the Rumor Hunt points.
- **Heart pieces given by an event** (for example from a Business Scrub) now show on the map. Their position was thrown
  away before, so they were listed but could not be found; this fixes the third Death Mountain Crater piece.
- **Link's hearts** are shown in at most two rows of ten; the second row only holds hearts once the first has ten.
- **The map title's underline** is redrawn.
- **Fixed:** a Gossip Stone stayed highlighted after you picked something else on the map.
- **Ocarina:** the note buttons sit closer together, so moving from one to the next is a shorter reach.
- **Song of Time and Prelude of Light** follow the rhythm of the game's full songs. Both were set from the
  accompaniment's half-beat. Re-measured against the recordings: Song of Time keeps its note lengths (1, 2, 1, 1, 2, 1)
  at a beat of about 520 ms (it played twice as fast), and the Prelude of Light's note lengths are 1, 3, 1, 1, 1, 3
  at 250 ms (they were 1, 1, 2, 1, 1, 3). How long the Prelude's last note is held can't be read through its
  accompaniment, so that one is an inference.
- **Shrinks to fit.** The whole app now scales down with the window, to about 160 px wide, and stays complete and
  usable instead of getting cut off.
- **Window options** (in the Home menu's "Window" section): keep the window on top of other windows, a see-through mode
  with a slider for how solid it is, and hiding the title bar (a slim bar with the same controls and a handle to drag the
  window by takes its place). They are remembered between runs. Pinning uses the window's own "always on top" and does
  nothing to other programs. See-through relies on the system's window transparency, so on a setup without it the
  window just looks dimmer.

## 1.1.1 - 2026-11-23

Fixes the game maps not showing in the installed app, and follows Longshot's new folder layout. Installing over
1.1.0 keeps your data.

- Fixes the game maps and pictures not showing in the installed app: its security policy blocked the in-memory
  pictures the app makes from your game files (`img-src` lacked `blob:`). Development builds don't apply that
  policy, which is why it went unnoticed.
- Finds the game when Longshot keeps builds inside a release-channel folder (for example
  `Games\Longshot\stable\v3.1.1`), not only directly under `Games\Longshot`.
- Reads saves from `save-work` when that folder changed more recently than `save`. Newer Longshot builds were seen
  writing there; this was observed on one install and is not in Longshot's documentation.
- Checks that can't be skipped: CI now starts the Windows release build and loads its page under the app's real
  security policy, and a repository check compares the policy with what the frontend uses. The release workflow
  runs both before a release can be published.
- The README shows total release downloads and a contributors list.

## 1.1.0 - 2026-11-22

Adds the Linux build and updates every dependency.

### Added
- Linux build (x86_64): `.deb`, `.rpm` and AppImage packages, built by the release workflow on Ubuntu 22.04. The
  app finds the game in `~/Games/Longshot` and saves in `~/.local/share/longshot`, and follows the game over a
  same-user Unix socket. Documented in `docs/research/LINUX.md`.
- Continuous integration for Linux: clippy, tests (including the bridge client against a real Unix socket), a scan
  for the unused glib iterator behind RUSTSEC-2024-0429, a release build, and a start-up smoke test in a virtual
  display with no game and with a synthetic report.
- Screenshots in the README, made from the frontend with no game data and invented demonstration data.

### Changed
- On Linux the Home screen offers **Start game** only: Longshot's persistent environment file is a Windows
  mechanism the app edits there, and nothing equivalent is established for Linux.
- The app's data folder, saves and game folder are resolved per platform (`app/src-tauri/src/platform.rs`).
- The launch and About texts no longer name `longshot.exe`.
- Dependencies updated: qrcode-generator 2 (the share-code QR images are unchanged), Vite 8, TypeScript 6, zstd 0.14,
  sysinfo 0.40 (a failure to list processes now counts as "game not detected" instead of a crash) and jiff 1.0.


## 1.0.0 - 2026-11-22

First public release; includes all features and fixes from the 0.1.0 release candidate below.

### Changed
- Windows installers now update the existing installation in place, including 0.1.0 installs. They reuse its
  folder and installed-app entry, preserve local data and shortcuts, and never run its uninstaller.
- Reinstalling the same version repairs the existing copy. Installing an older version over a newer one is blocked.

## 0.1.0 - 2026-11-22 (release candidate)

### Added
- Map of Hyrule and every area from the player's own game files, with chests, Gold Skulltulas and hearts, what
  is found, a hover card per place, and Link's position live with the bridge on.
- Rumor Hunt: 96 landmarks from the game's maps (gossip stones, grottos, cows, owls, scarecrows, frogs, a
  beehive), with points and rewards.
- Hall of Foes, My Journey medals, Slot Compare, Today's Journal and History (from the live bridge and from each
  save the game writes), Tapestry, Quiz.
- Ocarina: the game's own note sounds and song recordings, the remake's buttons in a controller layout, flat and
  sharp, recording, and scores shared as QR cards.
- Turning the bridge on from the app, with a preview and a backup of `longshot_env.txt`.
- App logo and icon.
- Contributor guide, project rules, issue and pull request templates, pinned CI and draft Windows release
  workflows, six contribution guides, Dependabot and code owners.

### Changed
- The window can be any size; pages keep a readable column on wide windows.

### Fixed
- Production builds exclude local browser-review data; the app icon is bundled explicitly.
- Replay fixtures use synthetic samples instead of recorded gameplay, and research notes omit machine details.
- Updated the URL parser dependency to fix a stack-overflow advisory involving nested blob URLs.
- Replaced the unmaintained date/time dependency, preserving local journal-day boundaries across daylight saving.
- Bundled third-party licence notices and documented the GPL provenance of the save catalogue rules.

### Not available
- Photo Album and amiibo (the PC version has no photo capture and no NFC reader).
