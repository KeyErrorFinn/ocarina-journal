/** The save report: every collectible with its name, area and position. Made outside the app from the
 *  player's own game files (never shipped); the app only reads it. */
export interface RepEntry {
  id: string;
  label: string;
  area: string;
  have: number;
  of: number;
  note: string | null;
  /** Explicit placement eras. Missing means unspecified, not confirmed available in both. */
  eras?: ("child" | "adult")[];
  /** Times defeated (enemies and bosses). */
  count?: number;
  /** A quest's current step as the game names it internally ("Ready", "Step01_01"); `note` has its objective. */
  step?: string;
}
export interface RepCategory {
  id: string;
  title: string;
  counted: boolean;
  have: number;
  of: number;
  entries: RepEntry[];
}
export interface RepSlot {
  slot: string;
  number: number;
  place: { area: string; name: string } | null;
  age: string | null;
  hearts: number | null;
  rupees: number | null;
  clock: string | null;
  saved: string | null;
  totals: Record<string, [number, number]>;
}
export interface RepHall {
  id: string;
  label: string;
  recorded: boolean;
  /** The game's BestTimeFrame float, in frames (see HALL_FPS). */
  best_frames: number | null;
  other: number | null;
}

/** Frames per second of BestTimeFrame. Checked against the game's own times for rematches and all three trials [V]. */
export const HALL_FPS = 60;

/** A recorded time as the game shows it (`01:12.10`) and in words (`1m 12s 100ms`). The game cuts off what is below a
 *  hundredth of a second instead of rounding [V]. */
export function hallTime(h: RepHall | undefined): { clock: string; words: string } | null {
  if (!h?.recorded || h.best_frames == null || !(h.best_frames > 0)) return null;
  const hundredths = Math.floor((h.best_frames * 100) / HALL_FPS);
  const [m, s, rest] = [Math.floor(hundredths / 6000), Math.floor(hundredths / 100) % 60, hundredths % 100];
  const two = (n: number) => String(n).padStart(2, "0");
  return { clock: `${two(m)}:${two(s)}.${two(rest)}`, words: `${m ? `${m}m ` : ""}${s}s ${rest * 10}ms` };
}

export interface Report {
  schema: number;
  game_revision: number;
  slot: string;
  slots: RepSlot[];
  categories: RepCategory[];
  hall?: RepHall[];
  /** Whether the Hall of Fallen Foes is open in the save (the game's DreamWorld_Open flag). */
  hall_open?: boolean;
}
export interface ReportFile {
  modified_ms: number;
  report: Report;
}

export const MAP_KINDS = ["chests", "skulltulas", "heart-pieces", "heart-containers"] as const;
export const inEra = (entry: RepEntry, era: "child" | "adult") => !entry.eras?.length || entry.eras.includes(era);

/** Only an explicit placement exclusive to the other era warrants telling the player to switch. */
export const otherEraNeeded = (entries: RepEntry[], era: "child" | "adult") =>
  entries
    .filter((entry) => entry.eras?.includes(era === "child" ? "adult" : "child") && !inEra(entry, era))
    .reduce((sum, entry) => sum + Math.max(0, entry.of - entry.have), 0);

/** Keep unspecified placements visible rather than guessing their age restrictions. */
export function reportForEra(report: Report | null, era: "child" | "adult"): Report | null {
  if (!report) return null;
  return {
    ...report,
    categories: report.categories.map((category) => {
      if (!(MAP_KINDS as readonly string[]).includes(category.id)) return category;
      const entries = category.entries.filter((entry) => inEra(entry, era));
      return { ...category, entries, have: entries.reduce((sum, e) => sum + e.have, 0), of: entries.reduce((sum, e) => sum + e.of, 0) };
    }),
  };
}
export type MapKind = (typeof MAP_KINDS)[number];

export const KIND_NAME: Record<MapKind, string> = {
  chests: "Chests",
  skulltulas: "Gold Skulltulas",
  "heart-pieces": "Heart pieces",
  "heart-containers": "Heart containers",
};

/** All enemies and bosses defeated, from the game's own per-enemy counters. */
export const totalKills = (r: Report | null): number =>
  ["enemies", "bosses"].reduce((a, c) => a + (r?.categories.find((x) => x.id === c)?.entries.reduce((b, e) => b + (e.count ?? 0), 0) ?? 0), 0);

export const cat = (r: Report | null, id: string): RepCategory | undefined => r?.categories.find((c) => c.id === id);

/** The game's own place names (LocationMsg, read from the player's files), once loaded; see setPlaceNames. */
let gameNames: Record<string, string> = {};
export const setPlaceNames = (names: Record<string, string>) => {
  gameNames = names;
};

/** A place's name: the game's own when known, else "InsideTheDekuTree" -> "Inside The Deku Tree". */
export function prettyArea(id: string): string {
  if (gameNames[id]) return gameNames[id];
  const fixed: Record<string, string> = {
    HountedWasteland: "Haunted Wasteland",
    LostWood: "Lost Woods",
    GanonCastle: "Ganon's Castle",
    InsideGanonCastle: "Inside Ganon's Castle",
  };
  return fixed[id] ?? id.replace(/([a-z])([A-Z])/g, "$1 $2");
}

export type Vec3 = [number, number, number];

/** A position written in the entry's note or label ("room 1 at -0, 96, -5", "(at -3, 128, 49)"). */
export function coords(e: RepEntry): Vec3 | null {
  const m = /(-?\d+(?:\.\d+)?),\s*(-?\d+(?:\.\d+)?),\s*(-?\d+(?:\.\d+)?)/.exec(`${e.note ?? ""} ${e.label}`);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}

export interface AreaRow {
  area: string;
  kinds: Partial<Record<MapKind, [number, number]>>;
  have: number;
  of: number;
}

export function areaRows(r: Report | null): AreaRow[] {
  const rows = new Map<string, AreaRow>();
  for (const k of MAP_KINDS) {
    for (const e of cat(r, k)?.entries ?? []) {
      if (!e.area) continue;
      const row = rows.get(e.area) ?? { area: e.area, kinds: {}, have: 0, of: 0 };
      const t = (row.kinds[k] ??= [0, 0]);
      t[0] += e.have;
      t[1] += e.of;
      row.have += e.have;
      row.of += e.of;
      rows.set(e.area, row);
    }
  }
  return [...rows.values()];
}

/** A percentage rounded down, so anything short of complete never shows as 100%. */
export const pct = (have: number, of: number) => (of ? Math.floor((100 * have) / of) : 0);

/** Overall completion over the four map kinds. The weighting is this app's, not the game's. */
export function overall(r: Report | null): number {
  const rows = areaRows(r);
  return pct(
    rows.reduce((a, x) => a + x.have, 0),
    rows.reduce((a, x) => a + x.of, 0),
  );
}

/** An entry as the map draws it: with its kind and where it is. */
export type MapEntry = RepEntry & { kind: MapKind; pos: Vec3 | null };

export function entriesFor(r: Report | null, area: string, kinds: readonly MapKind[] = MAP_KINDS) {
  const out: MapEntry[] = [];
  for (const k of kinds) for (const e of cat(r, k)?.entries ?? []) if (e.area === area) out.push({ ...e, kind: k, pos: coords(e) });
  return out;
}
