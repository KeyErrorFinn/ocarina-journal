import { type LandKind } from "../../landmarks";
import { entriesFor, type MapKind } from "../../report";
import { floorOf, type MapPlace } from "../../maps";

export type Era = "child" | "adult";

export type Prefs = {
  kinds: Record<MapKind, boolean>;
  /** Rumor Hunt landmarks shown on area maps. */
  marks: Record<LandKind, boolean>;
  /** Magic bean soft soil (and, when one is picked, its ride) shown on area maps. */
  beans: boolean;
  incompleteOnly: boolean;
  contents: boolean;
  showLink: boolean;
  gamePictures: boolean;
  follow: boolean;
  era: Era;
  /** Draw only the parts of the Lost Woods maze that Link has walked through. */
  reveal: boolean;
  /** Which version of the defaults these were saved under (see PREFS_VERSION). */
  v: number;
};

/** Raise this to put the display filters back to the defaults once for everyone. Version 3: every layer starts switched
 *  off (a clean map), and from then on the choices a player makes are kept. */
export const PREFS_VERSION = 3;
export const ALL_OFF = {
  kinds: { chests: false, skulltulas: false, "heart-pieces": false, "heart-containers": false },
  marks: { stone: false, grotto: false, cow: false, scarecrow: false, frog: false, owl: false, beehive: false },
  beans: false,
};
export const ALL_ON = {
  kinds: { chests: true, skulltulas: true, "heart-pieces": true, "heart-containers": true },
  marks: { stone: true, grotto: true, cow: true, scarecrow: true, frog: true, owl: true, beehive: true },
  beans: true,
};

export const MAP_DEFAULTS: Prefs = {
  ...ALL_OFF,
  incompleteOnly: false,
  contents: true,
  showLink: true,
  gamePictures: true,
  follow: true,
  era: "child",
  reveal: false,
  v: PREFS_VERSION,
};

/** The first visible layer, shared by navigation and the destination so we prepare exactly what it will show. */
export function startingLayer(place: MapPlace | null, preferred: Era, liveY: number | null, entries: ReturnType<typeof entriesFor>) {
  const eras = place ? (["child", "adult"] as Era[]).filter((e) => place[e]) : [];
  const era = !place || place.dungeon || !eras.length ? preferred : eras.includes(preferred) ? preferred : eras[0];
  const floors = place?.floors ?? [];
  let floor = 0;
  if (floors.length && place) {
    if (liveY !== null) floor = floorOf(place, liveY);
    else {
      const open = new Map<number, number>();
      for (const e of entries)
        if (e.pos && e.have < e.of) {
          const k = floorOf(place, e.pos[1]);
          open.set(k, (open.get(k) ?? 0) + 1);
        }
      const best = [...open.entries()].sort((a, b) => b[1] - a[1])[0];
      floor = best
        ? best[0]
        : Math.max(
            0,
            floors.findIndex((f) => f.name === "1F"),
          );
    }
  }
  return { era, floor, image: place ? (place.dungeon ? floors[floor]?.image : place[era]?.image) : null };
}
