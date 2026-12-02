/** The age an item belongs to when it has been confirmed in play and the game's own placement files say otherwise or say
 *  nothing (an item in a map file shared by both ages reads as "unspecified"). Keyed by the item's id (the `id` of its
 *  entry in the save report). Only what has been confirmed in play goes here. */
export const ERAS: Record<string, ("child" | "adult")[]> = {
  // Hyrule Castle: under the soil that opens with the Song of Storms, as Child Link
  "skulltulas/HyruleCastle/2": ["child"],
  // Gerudo Valley: the Green Rupee chest beside the Lens of Truth one is placed in both maps but Child Link can't reach it
  "chests/GerudoValley/3": ["adult"],
};
