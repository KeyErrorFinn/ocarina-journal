/** The age an item belongs to when the game's own placement files say otherwise or say nothing (a file shared by both
 *  ages reads as "unspecified", and an item placed in both ages' files may only be reachable in one). Keyed by the
 *  item's id (the `id` of its entry in the save report). Only what has been confirmed in play, or what the maintainer
 *  accepted after a check against a public guide, goes here. */
export const ERAS: Record<string, ("child" | "adult")[]> = {
  // Hyrule Castle: under the soil that opens with the Song of Storms, as Child Link
  "skulltulas/HyruleCastle/2": ["child"],
  // Gerudo Valley: the Green Rupee chest beside the Lens of Truth one is placed in both maps but Child Link can't reach it
  "chests/GerudoValley/3": ["adult"],
  // Checked against Map Genie's maps of the remake (2026-12-02): reached by a magic bean ride
  "heart-pieces/DeathMountainCrater/2": ["adult"],
  "heart-pieces/DeathMountainTrail/1": ["adult"],
  "heart-pieces/DesertColossus/1": ["adult"],
  "heart-pieces/Graveyard/1": ["adult"],
  "skulltulas/DesertColossus/3": ["adult"],
  "skulltulas/LostWood/3": ["adult"],
  // The same check: Dampe's race, and the rocks only the Silver Gauntlets lift
  "heart-pieces/KakarikoVillage/1": ["adult"],
  "skulltulas/ZoraFountain/3": ["adult"],
  // The same check: the crawl space at the far edge of Lake Hylia
  "skulltulas/HyruleField/7": ["child"],
};
