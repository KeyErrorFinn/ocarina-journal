# The game's own maps

**Date:** 2026-11-20. **Game files:** Longshot v3.0.0-rc.5. **Code:** `crates/oj-gamedata/src/{tex,maps}.rs`, `app/src/maps.ts`,
`app/src/screens/MapScreen.tsx`.

The Map screen now shows the same pictures the game's own map menu uses: the painted world map, each area's map
per age, and each dungeon floor. They are **read from the player's own game folder at run time** and cached under
`%LOCALAPPDATA%\OcarinaJournal\maps\`. None of them is in the repository or the app. If the game files cannot be
read, or the player turns the setting off, the app falls back to its own drawn paper.

Tags: **[V]** verified, **[I]** inferred, **[U]** unverified.

## Where everything comes from

| What | File (RomFS) | Notes |
|---|---|---|
| Places, picture names per age | `Game/MapMenuInfo/MapMenuInfo.game__ui__MapMenuInfo.bgyml` | 31 places in a fixed order. [V] |
| Picture centre and scale | `Game/MapCaptureInfo/MapCaptureInfo.game__MapCaptureInfo.bgyml` | Same order as MapMenuInfo (see below). [V] |
| Dungeon floors, field exits | `Banc/BancBasedResource/MapParam.byml.zs` | `Floor[].TransY` lowest first, numbered from `MinFloor`; `EntranceAnchor` per field Banc. [V] |
| Area and floor pictures | `UI/CustomTex/Map/Field/*.bntx.zs`, `UI/CustomTex/Map/Dungeon/*.bntx.zs` | 2000×1440; dungeon floors are layers (`Main`, `Back`, `Alpha`, `Grad`, and `All` for the whole dungeon). [V] |
| World map picture | `MapTexWorldAll_00` in `UI/Layout2Archive/Common.Product.100.Nin_Ounce_NVN2.bntx.zs` | 4608×3360. [V] |
| Place names on the world map | panes `Pa_*_00` of `PaMapWorld_00.buil` in `Common...blarc.zs` | Layout units, origin at the centre, +y up; the picture pane `P_WorldMap_00` is 7680×5600. [V] |

## Textures

BNTX files built for Switch 2 (`Nin_Ounce_NVN2`). The map pictures are ASTC (5×5 and 6×6 sRGB), the masks BC4 and
R8G8. The data is block linear but **with the Switch 2 GOB layout**. The Tegra X1 layout (as in `tegra_swizzle`)
gives a picture scrambled block by block. The Switch 2 layout is the one in Longshot's `gpu/vk/texture_tiles.h`
(GPL-3.0). Inside a 64×8-byte GOB, row `r` is four 16-byte pieces at `(r & 3) * 16 + (r >> 2) * 128` plus 0, 64,
256 and 320. Decoded pictures were checked by eye: icons, the world map and every field map. ASTC and BC are decoded
by `texture2ddecoder`. [V]

## Where a world position falls on a picture

- **Capture entry *i* is place *i* of MapMenuInfo.** Every placed chest, Skulltula and heart of each area falls
  inside its entry's rectangle, for all 31 places. [V]
- **`CameraPos` X/Z is the picture's centre, and `Height` is the metres across the picture's width.** +X runs to the
  right and +Z runs down. [V] This was checked three ways:
  - Kokiri Forest landmarks from its Banc: the Deku Tree at (103, −30), the Lost Woods gate, and the Hyrule Field
    exit.
  - The `MapIconEntranceAnchor` exits of Hyrule Field and Gerudo Valley land on the ends of the drawn paths. With
    1440 px per `Height` they do not.
  - The Forest Temple's own chest positions in `MapParam` (`Floor[].TBox`) land exactly on the report's chests on
    every floor.
  - Flipping Z clearly fits worse.
- **Floors:** a thing is on the highest floor whose `TransY` is at or below its height plus 1.5 m. [V] for the
  Forest Temple, where the game's chests per floor match. Other dungeons: [I].
- **Link's facing** (`game.facing` from the bridge) is in degrees: 0 faces +Z and the angle increases toward +X.
  The arrow is drawn at `rotate(180° − facing)`. [V] Movement direction in 2,074 recorded samples agrees within
  ±15° for most of them.

## Lake Hylia and Lon Lon Ranch

These two have map pictures but no Banc folder of their own. Their things are placed in Hyrule Field's Banc, in
Hyrule Field's coordinates. The bridge also reports Link as in `HyruleField_*` there. [V] The app sends a 100-wide
"is drawn" grid of each of their pictures and moves a Hyrule Field point to Lake Hylia or Lon Lon Ranch when it
falls on that picture. The game itself probably uses the location shapes in `Work/Location/*.gyml` (not read). [I]

## Collectible eras (2026-11-25)

The report now retains the union of explicit `_Child` / `_Adult` placement-source names for chests, Gold
Skulltulas, heart containers and heart-piece anchors. Identities use the same save flag or actor key already
used to deduplicate the collectible, so collecting a shared item still completes one item, not two. Anchor
references and `HeartPieceAnchor_GameDataPath` retain their source era too. [V] reader inspection, synthetic
union/unknown tests and a read-only run against locally available game files (exact binary version unconfirmed).
That local catalogue has 41 child-only, 36 adult-only, 62 both and 189 unspecified map collectibles.

An unspecified source, such as a dungeon Banc without an era suffix, makes that item's era unknown. The reader
does not infer dungeon ages from familiar game lore. Membership in an era's placement is not a proof of current
reachability: equipment, quest conditions, night/day and event logic are not evaluated here. [U] Parity with
the game's own age-specific map counters has not been established.

The world map has a persistent Child/Adult switch. Area counts, completion sheets and collectible markers use
that era; unknown-era entries remain included and are labelled Unspecified in the item details. The world map
picture itself is shared; area pictures use their existing per-era layers. Ordinary navigation keeps the chosen
era; Go to Link explicitly uses Link's current era when known. [V] frontend filtering regression and code review.
Older cached reports without era metadata remain usable, with their entries treated as unspecified.
The world-map note reads "Child/Adult progress" followed by "are combined" on a separate line. On location maps,
a note below the switch names the other era and counts its remaining exclusive collectibles. Completed items,
shared placements and unspecified-era entries do not trigger a request to switch. [V] filtering and rendered
Child/Adult regressions.
Placement eras cannot express how an item is reached. The Business Scrub Seed chest in Zora's River
("Chest 1 in Zora River") is the same actor in `ZoraRiver_Child` and `ZoraRiver_Adult`: identical hash, position,
parameters and links, inside the area's hidden-hole interior. Around its hole entrance the two scenes differ only in
enemies, a Gold Skulltula, an NPC and some scenery, and the magic-bean leaf actors are present in both. So the app lists
that chest for both ages; a requirement such as "plant a magic bean as Child, then reach it as Adult" is game logic
that the placement data does not carry. [V] reader dump of both scenes.

Synthetic world-map layouts were rendered and inspected at 450 and 1280 pixels wide: the era buttons and
unspecified-era note do not overlap or overflow. This checks the controls, not game-derived map imagery.

### Graveyard chest count

[V] Longshot v3.2.0's Adult Graveyard placement files put four possible rewards at the finish of Dampé's race.
They share a position to the map's precision and the same opening event. The read-only catalogue and save report
previously counted all four flags as separate chests, producing a total of six on the Adult map. The journal now
groups those reward variants into one chest and marks it opened when any of their flags is set. The two chests
shared by both ages bring the total to three for Adult and two for Child. The race's Piece of Heart keeps its own
progress entry and flag, so opening a different reward does not collect it.

## Magic bean soil (2026-11-25)

Each adult-scene `*_Adult_Static` file holds the soil spot and its ride. The soil is `Obj_SmallFarm_A_01` or `_A_02`
(present while Link is a child) with its flag in `Dynamic.DiveInsectGameData`, named `Gimmick_MagicBeanSoil_<Area>`.
The ride is `Obj_SmallFarm_A_03` at the same spot (present while Link is an adult), which links back to the soil with a
`Plant` link and follows a closed `Guide` rail: ordered points with bezier controls (`Translate`, `Control0`, `Control1`)
in the same file's `Rails`. The `DestinationAnchor` actors it links to are the places the ride lets Link off. All ten
flags exist in the game data and read from a save like any other flag. [V] reader dump.

| Soil flag | Soil position (x, y, z) | Ride (points, length, stops) |
|---|---|---|
| `..._DeathMountainCrater` | 4, 111, -1 | 18, 218 m, 2 |
| `..._DeathMountainTrail` | -45, 109, -20 | 10, 100 m, 2 |
| `..._DesertColossus` | -157, 95, 17 | 16, 288 m, 7 |
| `..._GerudoValley` | -11, 48, 2 | 10, 244 m, 2 |
| `..._Graveyard` | -12, 103, -12 | 2, 4 m, 1 |
| `..._KokiriForest` | 8, 112, -23 | 12, 215 m, 1 |
| `..._LakeHylia` | -168, 138, 413 | 11, 349 m, 1 |
| `..._LostWood01` | 11, 99, -52 | 7, 60 m, 1 |
| `..._LostWood02` | -33, 100, 31 | 19, 134 m, 2 |
| `..._ZoraRiver02` | -55, 100, -12 | 15, 318 m, 3 |

A second Kokiri Forest soil actor at -116, 119, -56 has no flag and no rail, so it is not listed. The map's "Magic bean
soil and rides" layer shows these ten spots and, for a picked one, the sampled route (cubic bezier segments between the
rail points, closed) and its stops (`crates/oj-gamedata/src/beans.rs`). [V] reader and `bean_soil_spots_come_with_their_rides`.

Whether a bean is planted is not shown, because no save holds it that the app can read. [V] checked on 26 November 2026
against all six slots of one install (they hold the same values here, although one has beans planted):

- The ten `Gimmick_MagicBeanSoil_<Area>` flags are `ResetTypeValue` 9 (the persistent ones, such as `MagicBean_Talked`,
  are 8) and read 0 in every slot. The soil actor names its flag in `Dynamic.DiveInsectGameData`, so the flag is about
  releasing a bug into the soil, not about planting. A name that is not a spot, `Gimmick_MagicBeanSoil_ZoraRiver`, exists
  and reads 1 in every slot.
- None of the soil actors (`Obj_SmallFarm_A_01` to `_03`) or the plant's leaves (`Obj_Plant_MagicBeanLeaf_*`) has its
  placement key in the save's list of true keys, while rocks, hiding-hole covers, Skulltulas and rupees do.
- The save has 71 bool arrays of ten. Two (`1081550449` and `725149537`) have all ten bits set and many have none, and
  they are the same in every slot, so none of them changes with planting. Twelve more hold eight set bits; those are the
  same in every slot too.

A planted bean may be kept only while the game runs, or under a flag name nobody has guessed. To find it, save before
and after planting one bean and compare the two `progress.sav` files. [U]

The Zora's River ride starts at the soil and runs east along the upper bank to stops at 0, 112, -32; 15, 115, -24 and
75, 116, -18. The hole holding the Business Scrub Seed chest has its entrance at -16, 115, 15, which is not one of
those stops. [V]

## Dungeon map views

- The floor map picker offers the water levels (`_Lv1_` to `_Lv3_`) and room layouts (`_State00_` and `_State01_`)
  for textures present in the player's game files. [V] Checked the texture names and decoded the alternate maps in
  Longshot v3.2.0. Choosing another Water Temple floor keeps the selected level when available.
- The game data defines `WaterTemple_Room00_WaterLevel` as a saved integer, and the Water Temple map parameters
  contain three tablet settings. [V] Checked the flag definitions, map parameters and local saves in v3.2.0.
  The exact correspondence between save values and textures and the triggers for the room layouts are unverified. [U]
  The app leaves the view selection to the player.

## Not settled
- Rooms revealed so far (the `Alpha` masks) are not used. The app shows every floor fully, like the original app's
  "Display Maps of Unexplored Dungeons" setting.
- Some Hyrule Field entries (probably grottos, which have their own coordinates) fall outside every picture. [I]
- Places with no map picture (Gerudo Training Ground, Inside Ganon's Castle) use the app's own paper.
- The pane-to-place pairing (`Pa_Village_00` = Kakariko Village, and so on) is matched by name, by us.

## The Lost Woods maze

**Date:** 2026-11-23. **Code:** `crates/oj-gamedata/src/maps.rs` (`scene_exits`, `maze_walk`), `app/src/components/Maze.tsx`.

- The game's Lost Woods picture (`LostWood_<Age>_00`, and the `Mini_` one) is only the foliage: no paths. [V]
  (decoded and looked at.) So the maze can't come from the picture.
- The map parameters list 14 `EntranceAnchor`s for the Lost Woods with **blank destinations**. The scene
  (`Banc/LostWood/LostWood_<Age>_Static`) holds 14 `FieldAndDungeonEntranceEventRequestActor`s at the same positions,
  with the destination in `NextBancParamName<Age>`. [V]
- Ten of them lead back to Kokiri Forest and their `FirstEventName` ends in `_LostWood` (the wrong turns). The
  four whose event does not are the real exits: Kokiri Forest `(0, 7)`, Sacred Forest Meadow `(24, -83.7)`,
  Goron City `(24, -35.7)` (two actors, before/after) and Zora River `(68.5, -25.6)`. [V] That the unsuffixed event
  marks the real exits is our reading. [I]
- The scene's `Area` actors (145) are boxes with a position, a scale and a turn. About 100 sit at height ≈ 99 m,
  the maze floor; plotted, their union is a network of corridors and junctions that fits the layout of the maze. [V]
  Whether every one is a path, rather than a trigger volume that happens to sit on one, is not established. [U] The
  app drops lone small ones, joins ones that line up, and draws the rest as a path.
- The age's scene is used for its own era; the two ages' volumes were not compared.
- Which rooms the player has seen is not in the save. The app can remember the volumes Link walks through while it
  is connected (the "reveal as I explore" setting); that history starts when the setting's data starts. [I]

## The Threads of Time tapestry

**Date:** 2026-11-21. **Code:** `crates/oj-gamedata/src/tapestry.rs`, `app/src/screens/Tapestry.tsx`.

The Tapestry screen shows the tapestry from the game's Threads of Time menu, built the same way the game builds it.

| What | File (RomFS) | Notes |
|---|---|---|
| Empty cloth | `Tex/Cloth_TapestryChallengeMenu_Base_Alb.bntx.zs` | 1536×3072 ASTC. Drawn by the main model `Obj_TapestryChallengeMenu`. [V] |
| Every section as a silhouette | `Tex/Cloth_TapestryChallengeMenu_Alb.bntx.zs` | Used by the section models `<Section>`. [V] |
| Every section woven | `Tex/Cloth_TapestryChallengeMenu_Complete_Alb.bntx.zs` | Used by `<Section>_Complete`, and by `Obj_TapestryChallengeMenu_Static` on the whole cloth. [V] |
| Section outlines | `Model/Obj_TapestryChallengeMenu.<Section>[_Complete].bfres.zs` | 21 sections. Each model's texture coordinates (`_u0`) outline the section on the pictures. The silhouette and woven outlines of 11 sections differ: the woven Door of Time adds the Master Sword, and the woven All Sage leaves it out. [V] |
| Section names | `Component/ModelInfo/Tapestry_ChallengeMenu` in `Pack/Actor/Tapestry_ChallengeMenu.pack.zs` | Sub-models of the tapestry actor. They are the Threads of Time quests in `RSDB/Challenge` (`Meet_DekuTree`, `SageOfWater`, `SubEvent_GetScarecrow`...), whose step the save keeps in `Step_<Section>`. [V] |

- **BFRES:** version 10 for Switch 2, read only as far as the meshes. The offsets are listed in `tapestry.rs`. They
  were found by locating the vertex data (40 vertices of 28 bytes for `Meet_DekuTree`) and checked on every section
  model: all indices are in range, and every outline falls on its picture (e.g. `Meet_DekuTree` is the sleeping Link
  with Navi at the top left). [V]
- **Composition:** the app draws the empty cloth, then each section from the silhouette or woven picture, clipped to
  that state's outline. Silhouettes go first, so a woven section that overlaps one stays on top (our choice; the
  game's draw order is not read). [I] With every section woven, the result matches the full woven picture by eye. [V]
- **When a section is woven:** when its quest is complete (the same test as the Story and Side quests lists). [I]
  The game decides this in code (`ExecuteUpdateTapestry`), which is not read.
- **Silhouette or empty:** the app shows a silhouette once the quest has started (its step is past `Ready`), and
  otherwise leaves the panel empty, like the game's "???" for quests not reached. [I] That the game has both an
  empty cloth and a silhouette layer suggests it makes this distinction, but when it does has not been seen.
- **`GameClear`** (the band at the bottom, with no silhouette) is woven when `Defeat_Ganon` is complete. [I]
  The enum definitions in Longshot v3.2.0 (game revision 2982123) contain `Step_Defeat_Ganon` and no `Step_GameClear`.
  [V] Checked `GameDataList.Product`. The in-game trigger remains [U].
- **How to verify the transitions:** compare the in-game cloth and the matching saved quest step before the quest starts,
  after it starts, and after it completes. Check the final band separately before and after the ending. Record the
  Longshot version, game revision, quest step and visible state in words. A [Longshot test](https://git.magicbean.dev/MagicBeanDev/Longshot/pulls/3868)
  inspected the model parts but did not reach the live tapestry page in its headless run.
- **Quest names and objectives** come from the game's Threads of Time text, `ChallengeMsg/Info_<Quest>.msbt` in the
  `Mals` archive: `Name` is the title ("Awakening the Five Sages"), `<Step>` the story so far and
  `<Step>_NextAction` the objective ("Cross the Mirage Desert."). An objective ending in a colon is completed from
  `<Step>_NextActionContent_NN` where those exist (the five temples for All Sage); a count the game fills in on
  screen (apprentices remaining) is left out. [V] The step names themselves (`Step01_01`) are internal values of
  the save's `Step_<Quest>` flag; the report keeps them as `step` for the tapestry's logic.
- Cutscene replay from a section (the Zelda Notes "+") is not done; see `FEATURE_PARITY_MATRIX.md`.

## Boss title cards

The Hall of Foes boss page shows the boss's own title card, the lettering the game shows when a boss appears
("Infernal Dinosaur / King Dodongo"). It comes from `UI/CustomTex/BossName/Enemy_DungeonBoss_<Boss>_<Lang>.bntx.zs`:
one 1792×565 BC4 mask each for the letters, a glow (`_Glow`) and a shadow (`_Sh`), in 15 languages. The app
draws white letters with a warm glow over the shadow, at half size, in English (US, then EU), only for bosses the save
has defeated. [V] The arena behind it is painted for this app. The game has no 2D pictures of the bosses: they are
3D models only.

## Game text, landmarks and flags used by other pages (2026-11-21)

Read from the player's own files, like everything above; nothing is copied into the repository.

- **Place names, item and enemy descriptions** [V]: `LocationMsg/Location.msbt` (map id → name, 36 places),
  `ActorMsg/PouchContent.msbt` (`<Item>_Name`, `<Item>_Caption`) and `ActorMsg/Enemy.msbt` (`Enemy_<X>_Name`,
  `Enemy_<X>_Caption_00`). `crates/oj-gamedata/src/lore.rs`; used for place names everywhere and for quiz questions.
- **Hall of Fallen Foes trials** [V]: `EventFlowMsg/SubEvent_AllBossBattle.msbt` names them: `Talk_12` Trial of the
  Spiritual Stones (three child-era foes), `Talk_15` Trial of the Five Sages (five adult-era foes), `Talk_18` Trial of
  the Hero of Time (all ten). Which best-time record is which (`_01`, `_02`, unnumbered) is our reading [I].
- **The Hall opens** [V]: the bool flag `DreamWorld_Open` is named in the owl scene's event `Dm_HrlField_0080`, but saves
  that have been in the Hall still hold 0 there [V: all six slots of a save that has talked to the Hall's keeper]. The
  app counts the Hall as open when that flag, `HavePlayedEvent.Npc_Dream_FirstTalk` or any Hall record is set.
- **Landmarks for Rumor Hunt** [V]: field maps place `Obj_GossipStone_*`, `LookAttentionActor_HidingHoleEntrance`
  (grotto entrances), `Animal_Cow*`, `Npc_Kaepora*`, `Npc_Pierre_CallOcarina`, `Animal_Frog_*` and
  `Obj_Kokiri_Beehive_*`: 96 places after merging the child and adult maps and actors of a kind within 8 m of each other (Kakariko's six beehive actors are one hive) (`crates/oj-gamedata/src/rumors.rs`).
  Soft soil is not among them: `Obj_Plant_MagicBean*` are the grown plant's leaves (73 across the game, two 64 m apart
  in Death Mountain Crater), and no actor marks the soil patch itself [V].
  The original app's own 100 rumours (photos and wording) are not in the game files [V: no such text in `Mals`].
- **Rupees sent to ZELDA NOTES Co.** [U]: shops in the game offer the transfer (`EventFlowMsg/Npc_*_Shop_*`,
  `Shop_43`–`Shop_51`), but no banked-rupee counter was found. A local census of every string in the RomFS named 4,624
  of the 26,654 game-data flags; none of the named ones is a bank. Rumor Hunt hints are therefore free.
- **Stat counters** [U]: per-enemy defeat counts exist (`DefeatedEnemyNum.<Enemy>`), but no named flag counts grass
  cut, rolls, targeting or items used. Today's Journal leaves those out.
- **Screenshots** [V]: Longshot has no player screenshot folder (its capture switches are developer tools). The app
  shows its Photo Album tile as unavailable.
- **Ocarina** [V]: `GameParameter/MelodyScoreBook/Default.game__ocarina__MelodyScoreBook.bgyml` lists the twelve songs
  (`MelodyType`, hashes of `ZeldaLullaby` ... `LightPrelude`) with their notes as hashes of `D`, `F`, `A`, `B` and
  `HighD`; the orders match the original game's songs. The notes' sounds are `Sound/Resource/Stream/Ocarina_<pitch>.bwav`
  (DSP-ADPCM, 48 kHz, chromatic from `LowB` to `HighF`, measured at D5 F5 A5 B5 D6), with a second set `Piccolo_*` [I:
  the smaller ocarina's], and each song's own recording `Ocarina_<song>.bwav`. `crates/oj-gamedata/src/sound.rs` decodes
  them on request; only ocarina sounds can be asked for.
- **Ocarina buttons** [V/I]: `LayoutMsg/SystemOption_00.msbt` (`OcarinaKeyAssign_Caption`) lists the ocarina buttons as
  icons, normal layout `{14}{15}{0d}{28}{0a}`. Jump is `{27}` and put away `{28}` in the same file; the original
  companion app draws A4, B4 and D5 as A, Y and X. That gives 0d = A, 28 = Y, 0a = X; reading 14 and 15 as L and R for
  the two low notes is our inference [I].
- **Save log**: the app compares each slot's totals when the game writes it and keeps what changed
  (`%LOCALAPPDATA%\OcarinaJournal\save_log.json`), so Today's Journal and History work without the bridge.

## Legal note

The map and tapestry pictures are Nintendo's artwork. The app only decodes them from the player's own installed copy, on the player's
PC, for display. This is the same way it already reads names from the game's text files. Nothing is redistributed,
and the setting can turn them off. Whether this display in a third-party app is acceptable has not been reviewed
by counsel (see `RISKS_AND_LIMITATIONS.md`).
