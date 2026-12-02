/** Spoilers for collectibles, written from two public guides to the Ocarina of Time remake and phrased in our own
 *  words (see the rule on wording in tips.ts). Each tip is tied to its item by the game's own facts where the files
 *  name it (a minigame, a soft-soil spot, an era, a position near a landmark). Where a guide's entry could not be tied
 *  to one item with confidence, every entry of the area is listed instead, so the player is never sent to the wrong
 *  place by a guess. Hand-written tips in tips.ts take priority. Sources are named on every tip. */
import type { Tip } from "./tips";

const RPG = "RPGSite, Ocarina of Time remake Gold Skulltula guide (6 Nov 2026)";
const KEEN = "KeenGamer, Ocarina of Time remake Heart Piece guide (7 Nov 2026)";

const src = (from: string) => ({ title: "Source", text: from });
const spot = (text: string, n?: number) => ({ title: n ? `Spot ${n}` : "How", text });

/** One of several entries in an area that the guide describes but that cannot be told apart from the files. */
function oneOf(from: string, lines: string[]): Tip {
  return [
    { title: "Which one", text: "The files don't say which of these this is, so each is listed." },
    ...lines.map((text, i) => spot(text, i + 1)),
    src(from),
  ];
}

function exact(from: string, how: string, needs?: string): Tip {
  return [...(needs ? [{ title: "You need", text: needs }] : []), spot(how), src(from)];
}

/** Heart pieces, by entry id. */
export const HEART_PIECE_TIPS: Record<string, Tip> = {
  "heart-pieces/DeathMountainCrater/3": exact(
    KEEN,
    "A Business Scrub in the crater sells it. Reach it from Death Mountain Trail as Child Link, bounce his shot back with your shield, then buy the piece.",
    "100 rupees and a shield.",
  ),
  "heart-pieces/DeathMountainTrail/1": exact(
    KEEN,
    "Plant a magic bean in the soft soil by the Dodongo's Cavern entrance as Child Link, then ride the grown plant up to the ledge above as Adult Link.",
    "A magic bean.",
  ),
  "heart-pieces/DesertColossus/1": exact(
    KEEN,
    "Plant a magic bean in the soft soil near the Spirit Temple entrance as Child Link, then ride it as Adult Link to the raised structure by the stone arch. Playing the Requiem of Spirit takes you there.",
    "A magic bean.",
  ),
  "heart-pieces/GerudoFortress/1": exact(
    KEEN,
    "Climb to the highest rooftop, play Scarecrow's Song to bring Pierre, then Longshot across the gap to the chest. It is easier once the carpenters are rescued.",
    "Adult Link, the Longshot and Scarecrow's Song.",
  ),
  "heart-pieces/GerudoFortress/2": exact(
    KEEN,
    "Ride Epona through the horseback archery range and score at least 1,000 points.",
    "Adult Link, Epona and the Fairy Bow.",
  ),
  "heart-pieces/GerudoValley/1": exact(
    KEEN,
    "Pick up a Cucco on the left side of the main bridge and glide from it to the cliff platform where the chest sits.",
    "Child Link.",
  ),
  "heart-pieces/GerudoValley/2": exact(
    KEEN,
    "Glide down with a Cucco to the lower ledge where a Gerudo woman looks after a cow, then follow the path behind the waterfall and climb the hidden stairs.",
    "Child Link.",
  ),
  "heart-pieces/GoronCity/1": exact(
    KEEN,
    "On the lowest floor, light the torches around the spinning Goron pot with a Deku Stick. Then drop a bomb into the pot from above so it stops on its smiling face.",
    "Child Link, Deku Sticks and Bombs.",
  ),
  "heart-pieces/Graveyard/1": exact(
    KEEN,
    "Plant a magic bean in the soft soil on the north (left) side of the graveyard as Child Link, then ride the grown plant to the raised platform as Adult Link.",
    "A magic bean.",
  ),
  "heart-pieces/Graveyard/2": exact(
    KEEN,
    "Win Dampé's race: beat his ghost to the finish in under a minute. The chest at the end holds the piece.",
    "Adult Link and the Hookshot.",
  ),
  "heart-pieces/Graveyard/3": exact(
    KEEN,
    "In the upper row near the Royal Family's Tomb, pull back the loose gravestone on the right and drop down into the chest chamber. Unlike the original, you do not need the Sun's Song for the chest to appear.",
    "Child Link.",
  ),
  "heart-pieces/Graveyard/4": exact(
    KEEN,
    "At night, take Dampé's digging tour. Each dig costs 10 rupees (a hard spot costs 5 more) and the piece turns up in a random hole, so keep digging.",
    "Child Link, at night, with rupees to spend.",
  ),
  "heart-pieces/HyruleField/1": exact(
    KEEN,
    "The piece is on the roof of the Lakeside Laboratory. Plant a magic bean beside it as Child Link and ride it up as Adult Link, or reach the roof as Adult Link with Scarecrow's Song and the Hookshot.",
  ),
  "heart-pieces/HyruleField/3": exact(
    KEEN,
    "In Lon Lon Ranch's storage building (the southwest corner), push and pull the crates to uncover a crawlspace, then crawl into the hidden room.",
    "Child Link.",
  ),
  "heart-pieces/HyruleField/5": exact(
    KEEN,
    "At the Fishing Pond, catch a large fish and have the owner weigh it. The guide has seen a 55 cm fish count, but the exact minimum isn't clear.",
    "Child Link.",
  ),
  "heart-pieces/HyruleField/6": exact(
    KEEN,
    "Catch a big enough fish at the Fishing Pond to earn the Golden Scale, then dive to the bottom of the laboratory's tank and talk to the scientist.",
    "Adult Link and the Golden Scale.",
  ),
  "heart-pieces/LostWood/1": exact(
    KEEN,
    "Take the first right passage and play the Skull Kids' song game. All three rounds must be cleared: the first two pay rupees and the third gives the piece.",
    "Child Link and the ocarina.",
  ),
  "heart-pieces/LostWood/2": exact(
    KEEN,
    "In the first left passage, play Saria's Song on the empty stump across from the Skull Kid. If you don't have the song yet, follow the music to Sacred Forest Meadow and talk to Saria.",
    "Child Link, the Fairy Ocarina and Saria's Song.",
  ),
  "heart-pieces/Market/1": exact(
    KEEN,
    "Play Bombchu Bowling, guiding Bombchus through all three stages. The prize changes each round, so keep playing until the Heart Piece comes up.",
    "Child Link, after Dodongo's Cavern.",
  ),
  "heart-pieces/Market/2": exact(
    KEEN,
    "At night, play the Treasure Chest Shop and pick the right chest in each of the five rooms. The guide suggests the Lens of Truth to see which chest is correct.",
    "Child Link, at night.",
  ),
  "heart-pieces/Market/3": exact(
    KEEN,
    "At night, find the right white dog among the Market's dogs, get it to follow you, and lead it back to its owner. If it is the wrong dog, try the other one.",
    "Child Link, at night.",
  ),
  "heart-pieces/ZoraDomain/1": exact(
    KEEN,
    "Light every torch along the route, including the ones behind the waterfall, before the first flames go out. A chest then appears behind the waterfall.",
    "Child Link and Deku Sticks.",
  ),
  "heart-pieces/ZoraFountain/1": exact(
    KEEN,
    "Once the area around Jabu-Jabu has frozen, hop across the floating ice platforms to the isolated ice piece in the north-east.",
    "Adult Link.",
  ),
  "heart-pieces/ZoraFountain/2": exact(
    KEEN,
    "Sink to the floor of the fountain, where the green rupees lie. That is where the piece is.",
    "Adult Link, the Iron Boots (from the Ice Cavern) and the Zora Tunic.",
  ),
  "heart-pieces/ZoraRiver/1": oneOf(KEEN, [
    "Carry a Cucco upstream to the isolated raised platform: use it to reach the upper island, bomb the cracked spot there to get a Cucco from the grotto, then glide to the platform. Needs Child Link and Bombs.",
    "Carry a Cucco to the waterfall ledge near Zora's Domain and glide from it to the small platform, still holding the Cucco. Needs Child Link.",
  ]),
  "heart-pieces/ZoraRiver/2": oneOf(KEEN, [
    "Carry a Cucco upstream to the isolated raised platform: use it to reach the upper island, bomb the cracked spot there to get a Cucco from the grotto, then glide to the platform. Needs Child Link and Bombs.",
    "Carry a Cucco to the waterfall ledge near Zora's Domain and glide from it to the small platform, still holding the Cucco. Needs Child Link.",
  ]),
  "heart-pieces/ZoraRiver/3": exact(
    KEEN,
    "Play Zelda's Lullaby, Saria's Song, Epona's Song, Sun's Song and the Song of Time to the frogs, which makes them grow, then play their fly-catching game. The guide gives this button order for the remake: L, Y, A, R, Y, A, R, L, R, L, R, A, Y, L.",
    "Child Link and all five songs.",
  ),
  "heart-pieces/ZoraRiver/4": exact(
    KEEN,
    "Play the Song of Storms for the frogs on the log. The guide says you have to learn the song from the Windmill man as Adult Link first.",
    "Child Link and the Song of Storms.",
  ),
  "heart-pieces/KakarikoVillage/1": oneOf(KEEN, KAKARIKO_PIECES()),
  "heart-pieces/KakarikoVillage/2": oneOf(KEEN, KAKARIKO_PIECES()),
  "heart-pieces/KakarikoVillage/3": oneOf(KEEN, KAKARIKO_PIECES()),
  "heart-pieces/KakarikoVillage/4": oneOf(KEEN, KAKARIKO_PIECES()),
  "heart-pieces/DeathMountainCrater/1": oneOf(KEEN, CRATER_PIECES()),
  "heart-pieces/DeathMountainCrater/2": oneOf(KEEN, CRATER_PIECES()),
};

function KAKARIKO_PIECES(): string[] {
  return [
    "Glide from near the windmill over the north-west fence and ladders, then Cucco-glide onto the blue-roofed house by Granny's potion shop and talk to the man on the roof. Child Link with a Cucco (Adult Link can use the Hookshot).",
    "Behind Impa's house, on the lower wooden platform. Child Link rides Kaepora Gaebora down to Impa's roof and drops to it; Adult Link uses the Hookshot on the vines behind the house.",
    "Win Dampé's race in the grave for the Hookshot, take the underground passage to the windmill, then ride or jump the rotating platform to the ledge. Adult Link.",
    "The House of Skulltula pays it for 50 Gold Skulltula tokens, to Child or Adult Link.",
  ];
}

function CRATER_PIECES(): string[] {
  return [
    "Learn the Bolero of Fire, plant a magic bean near the Fire Temple entrance as Child Link, then ride it as Adult Link to the rocky pillar standing in the lava.",
    "Adult Link with the Goron Tunic and the Hookshot reaches a small alcove for it; Child Link can too, but the heat makes the climb riskier.",
  ];
}

/** Heart containers: the dungeon's boss leaves one when it is beaten (the game's own boss list names each). */
const BOSS_OF: Record<string, string> = {
  InsideTheDekuTree: "Gohma",
  DodongoCavern: "King Dodongo",
  InsideJabuJabuBelly: "Barinade",
  ForestTemple: "Phantom Ganon",
  FireTemple: "Volvagia",
  WaterTemple: "Morpha",
  ShadowTemple: "Bongo Bongo",
  SpiritTemple: "Twinrova",
};

/** Gold Skulltulas whose entry can be named exactly, by id. */
export const SKULLTULA_TIPS: Record<string, Tip> = {
  "skulltulas/Market/1": exact(
    RPG,
    "Go in through the Market's right-hand door to the room full of pots. The token is in the crate that twitches and bounces.",
    "Child Link.",
  ),
  "skulltulas/Graveyard/1": exact(
    RPG,
    "In the north-west, release a bug from a bottle into the soft soil to bring it out.",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/Graveyard/2": exact(
    RPG,
    "At night, look behind Dampé's hut. The guide says it is out of reach without the Boomerang.",
    "Night, and the Boomerang.",
  ),
  "skulltulas/DeathMountainCrater/2": exact(
    RPG,
    "Warp here as Child Link, then drop a bug into the soft soil (a magic bean can be planted in the same soil).",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/DeathMountainTrail/2": exact(
    RPG,
    "After clearing the rocks at the Dodongo's Cavern entrance, release a bug into the soft soil before you go in.",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/DesertColossus/1": exact(
    RPG,
    "Play the song that takes you there as Child Link, release a bug into the soft soil, and plant a magic bean there too.",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/GerudoValley/1": exact(
    RPG,
    "Flutter-jump across from the Heart Piece to the north and release a bug into the soft soil.",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/HyruleField/3": exact(
    RPG,
    "Release a bug into the soft soil outside the Lakeside Laboratory (you can plant a magic bean in it as well).",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/HyruleField/7": exact(RPG, "At the far south-west tip of Lake Hylia, crawl through the gap on the tiny outcrop."),
  "skulltulas/HyruleField/5": exact(RPG, "At night, on the side of the Lakeside Laboratory that faces the bridge.", "Night."),
  "skulltulas/ZoraRiver/2": exact(
    RPG,
    "In the soft soil beside the bean seller: release a bug into it, and plant a magic bean there as well.",
    "Child Link and a bug in a bottle.",
  ),
  "skulltulas/ZoraFountain/1": exact(
    RPG,
    "At night, on a wall in the fountain area after you leave Jabu-Jabu's Belly; the Boomerang reaches it.",
    "Night, and the Boomerang.",
  ),
  "skulltulas/ZoraFountain/2": exact(RPG, "Roll into a tree in the fountain area to knock it down.", "Child Link."),
  "skulltulas/KakarikoVillage/2": exact(
    RPG,
    "At night, Hookshot onto the vines near the southernmost house; the token is behind it.",
    "Adult Link, the Hookshot, and night.",
  ),
};

/** Every Gold Skulltula of an area from the guide, for the ones above that could not be named exactly. */
const AREA_SKULLTULAS: Record<string, string[]> = {
  InsideTheDekuTree: [
    "In the room with the switch-raised platforms (the compass room), in an optional alcove.",
    "On the lower levels, turn around at the vines you climb to get back to the entrance.",
    "In the central room downstairs, on the north side against a grate.",
    "In the torch-lighting room: burn the spiderweb to open a hidden area.",
  ],
  DodongoCavern: [
    "In the bomb-flower staircase room, on the rear side of the stairs where they loop at the top.",
    "Back in the central chamber on the shortcut to the ground floor, turn right and bomb the cracked rock.",
    "On the first floor's east side, in the Baby Dodongo corridor room: bomb the cracked rock.",
    "After the skull mouth, in the block-pushing room: bomb the optional cracked wall.",
    "At the lower east exit of the main chamber, in the Baby Dodongo corridor, from the spot where Scarecrow's Song works.",
  ],
  InsideJabuJabuBelly: [
    "On the vines opposite the Dungeon Map chest, reachable once the water is raised.",
    "After the tentacles are beaten, drop through the new hole and look straight away. Needs the Boomerang.",
    "On the ceiling along the path after the previous one. Needs the Boomerang.",
    "On the vines in the last room before the boss.",
  ],
  ForestTemple: [
    "In the first room, up the vines.",
    "In the central chamber, go to the north door without entering and turn left.",
    "After the hole past the boss key, take the door to a balcony and follow the ledge south.",
    "Push the block down for the shortcut and look up at the ledge: Scarecrow's Song and the Hookshot reach it.",
    "In the room you rotate, in the area revealed by the rotation.",
  ],
  FireTemple: [
    "In the big sinking-lava-platform room, ride the rising platform at the top left. Needs the Song of Time.",
    "In the rolling-rock room, behind a bombable wall.",
    "In the upper ball maze, south-west: Scarecrow's Song and the Hookshot, then the elevator to a hidden room.",
    "Carry on from the last one and Hookshot quickly.",
    "After the Megaton Hammer, smash the doorway right of the first room, then the rocks.",
  ],
  WaterTemple: [
    "At the green water level with the Iron Boots, in the central lift chamber: a floating block reveals the way to a room on the lower floor.",
    "After the Longshot, in the whirlpool corridor, partway up above the water.",
    "At the top of the central column, with the Longshot.",
    "After the boss key, in the boulder hallway where the water cascades.",
    "At the second (green) level, in the blue-lit room: bombable wall when you surface.",
  ],
  ShadowTemple: [
    "In the invisible spinning-scythe room, beat the Like Like in the corner (two chests, one invisible).",
    "In the falling-spikes room: push the block, climb, and head up to the left.",
    "In the fan rooms, Hookshot over the gap and turn around.",
    "At the elevator to the boat area: the block shortcut, then Scarecrow's Song and the Hookshot.",
    "In the room with three skull pots, bomb all three.",
  ],
  SpiritTemple: [
    "After opening the gate with the five crystals (Silver Rupees).",
    "After the Dungeon Map, to the far right of the statue from the chest.",
    "After the sliding-block and sunlight puzzle, look behind you above the door in the next room.",
    "In the rolling-rock crystal room, in an alcove reached over a blue block with the Song of Time.",
    "In the giant statue room, on a ledge past the chest's hand: Scarecrow's Song and the Hookshot.",
  ],
  IceCavern: [
    "In the first room with the spinning blade, up high.",
    "In the compass room, up and north-west of the chest.",
    "Near the entrance to the ice-block sliding puzzle room.",
  ],
  BottomOfTheWell: [
    "With the Lens of Truth, take the safe path past the Beamos to a door.",
    "In the locked western room off the central chamber.",
    "On the east side, hidden unless you use the Lens of Truth.",
  ],
  // Kokiri Forest and the Lost Woods share one list: the guide's entries move between them.
  Kokiri: [
    "At night, behind the south-west house (the Know-It-All Brothers').",
    "At night, behind the south-east house.",
    "In soft soil on the path: release a bug from a bottle (a magic bean can be planted there as well).",
    "Behind the Kokiri shop, where a bug brings it out.",
    "Forest Stage hidden area (right, left, right, left, left from the Kokiri entrance): release a bug into the soft soil and plant a magic bean.",
    "After passing Mido, go left on the next screen to the Forest Stage and ride the magic bean plant up.",
  ],
  SacredForestMeadow: ["About halfway through the maze."],
  HyruleCastle: [
    "As Child Link, to the right of the vine up to the castle: roll into the tree at night.",
    "In the tree in the corner facing the Market where Talon slept; playing the Song of Storms opens a grotto there.",
  ],
  GanonCastle: ["In the ruins of Castle Town, at the back of a collapsed building, once you have the Light Arrows. Don't enter Ganondorf's castle yet."],
  HountedWasteland: ["In the basement of a small building."],
  ZoraDomain: ["Where the diving game used to be: Hookshot to it from a high ledge."],
  ZoraRiver: [
    "At the bottom of the area, on the back of the rocks.",
    "Up the river on a magic bean plant, at night, near the Gossip Stone and the grottos.",
    "High on a wall at the top of the river.",
  ],
  GerudoValley: ["At night, next to the small plank bridge.", "At night, among the rocky formations near the tents.", "Behind the tents."],
  GerudoFortress: [
    "On the wall to the east of the area, during or after the carpenter rescue.",
    "At the back of the north-east target in the Horseback Archery range, at night.",
  ],
  DesertColossus: [
    "At night, to the right of the temple entrance, in the bird area.",
    "As Adult Link after the Silver Gauntlets, at night, ride the magic bean plant outside the temple.",
  ],
  // Death Mountain Trail, the Crater and Goron City share one list: the guide groups them as Death Mountain.
  DeathMountain: [
    "A bombable wall on the road back to Kakariko after Dodongo's Cavern.",
    "Next to the Fairy Fountain at the Death Mountain Crater entrance: with full health, dash left and smash the crates.",
    "A Megaton Hammer rock on the path to the Death Mountain Crater (where rocks fell when you were a child).",
    "A Megaton Hammer rock near the Goron City entrance.",
    "Bomb your way into a room on Goron City's west side (the cash chests are in there too).",
  ],
  ZoraFountain: ["With the Silver Gauntlets, lift the rock by the Fairy Fountain entrance; the cave has invisible enemies and the token is at the top."],
  KakarikoVillage: [
    "On the ladder of the village watchtower.",
    "Right beside the front door of the cursed family's house, in the middle of town.",
    "On the building site towards the middle of town.",
    "It falls from the tree in the middle of town when you roll into it.",
    "Behind the house in the north-west.",
  ],
  HyruleField: [
    "Lon Lon Ranch: on the way out, behind the Super Cucco Search building; roll into the tree.",
    "Lon Lon Ranch: at night, on the ranch window (Boomerang).",
    "Lon Lon Ranch: in the ruined building in the south-west (Boomerang).",
    "Lake Hylia: after the Water Temple, Longshot up to the vines in the tree near you.",
    "Lake Hylia: sink to the bottom of the Lakeside Laboratory's tank.",
    "On the lone tree at the end of a stream on the road from Kokiri Forest towards the castle: roll into it at night.",
    "West, in the marshland: a hidden grotto, smash the crate.",
    "South, in the woods between Lake Hylia and the Gerudo area behind Lon Lon Ranch: a bombable crack leads to a grotto.",
  ],
};

/** Areas whose Gold Skulltulas the guide lists together. */
const LIST_OF: Record<string, string> = {
  DeathMountainTrail: "DeathMountain",
  DeathMountainCrater: "DeathMountain",
  GoronCity: "DeathMountain",
  KokiriForest: "Kokiri",
  LostWood: "Kokiri",
};

/** The tip for a collectible from the guides, or nothing when they say nothing about it. */
export function guideTip(id: string): Tip | undefined {
  const own = HEART_PIECE_TIPS[id] ?? SKULLTULA_TIPS[id];
  if (own) return own;
  const boss = BOSS_OF[/^heart-containers\/([^/]+)\//.exec(id)?.[1] ?? ""];
  if (boss) return [{ title: "How", text: `Defeat ${boss}, the dungeon's boss. The container waits in the room after the fight.` }];
  const area = /^skulltulas\/([^/]+)\//.exec(id)?.[1];
  const lines = area ? AREA_SKULLTULAS[LIST_OF[area] ?? area] : undefined;
  if (!lines) return undefined;
  return oneOf(RPG, lines);
}
