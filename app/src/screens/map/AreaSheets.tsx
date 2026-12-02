import { BeanIcon, LandIcon, Marker } from "../../components/art";
import { Close } from "../../components/icons";
import { Seg, Sheet, Toggle } from "../../components/chrome";
import { hintsFor, shortLabel, type Near } from "../../hints";
import { LAND_KINDS, LANDMARK } from "../../landmarks";
import { cat, KIND_NAME, MAP_KINDS, pct, prettyArea, type AreaRow, type MapEntry, type Report } from "../../report";
import type { MapPlace } from "../../maps";
import { floorOf } from "../../maps";
import { ALL_OFF, ALL_ON, MAP_DEFAULTS, type Prefs } from "./prefs";
import { Spoiler } from "./MapSettings";

/** The card that rises from the bottom when a marker is selected: where it is, and the spoiler. */
export function ItemCard({
  item: selected,
  prefs,
  place,
  nearby,
  onClose,
}: {
  item: MapEntry;
  prefs: Prefs;
  place: MapPlace | null;
  nearby: Near[];
  onClose: () => void;
}) {
  const floors = place?.floors ?? [];
  return (
    <section className="sheet" style={{ background: "#14100c" }}>
      <div className="grab" />
      <header>
        <span style={{ display: "flex", gap: ".8em", alignItems: "center" }}>
          <span style={{ width: "2.6em", height: "2.6em", display: "inline-block" }}>
            <Marker kind={selected.kind} done={selected.have >= selected.of} />
          </span>
          <span>
            <div>{prefs.contents ? shortLabel(selected.label).replace(/ in .*? \(/, " (") : KIND_NAME[selected.kind].replace(/s$/, "")}</div>
            <div className="small muted" style={{ fontWeight: 600 }}>
              {selected.have >= selected.of ? "Complete" : "Not yet"}
            </div>
          </span>
        </span>
        <button className="x" onClick={() => onClose()} aria-label="Close">
          <Close />
        </button>
      </header>
      <div className="body">
        <div className="card" style={{ margin: ".4em 1em" }}>
          <h3 style={{ textAlign: "center" }}>Where</h3>
          <div className="rowline small">
            <span>Placement era</span>
            <span>{selected.eras?.length ? selected.eras.map((e) => (e === "child" ? "Child" : "Adult")).join(" / ") : "Unspecified"}</span>
          </div>
          <div className="rowline small">
            <span>Area</span>
            <span>{prettyArea(selected.area)}</span>
          </div>
          {selected.pos && place?.dungeon && (
            <div className="rowline small">
              <span>Floor</span>
              <span>{floors[floorOf(place, selected.pos[1])]?.name}</span>
            </div>
          )}
          {selected.note && !/^room -?\d+ at /.test(selected.note) && (
            <div className="rowline small">
              <span>Note</span>
              <span>{selected.note}</span>
            </div>
          )}
        </div>
        <Spoiler
          key={selected.id}
          hints={hintsFor(selected, selected.kind, selected.pos ? { x: selected.pos[0], z: selected.pos[2] } : null, nearby).filter(
            (h) => !(prefs.contents && h.title === "Inside"),
          )}
        />
      </div>
    </section>
  );
}

/** How much of the area is found, by kind. */
export function CompletionSheet({
  area,
  row,
  both,
  eraName,
  onClose,
}: {
  area: string;
  /** The area for the age picked on the map. */
  row: AreaRow;
  /** The area for both ages together. */
  both: AreaRow;
  eraName: string;
  onClose: () => void;
}) {
  return (
    <Sheet title="Area Completion" onClose={() => onClose()}>
      <div style={{ textAlign: "center", padding: ".2em 0 .8em" }}>
        <span style={{ fontWeight: 800 }}>{prettyArea(area)} </span>
        <span className="big" style={{ fontSize: "2em" }}>
          {pct(both.have, both.of)}%
        </span>
        <div className="small muted">
          {eraName} {pct(row.have, row.of)}%
        </div>
      </div>
      {MAP_KINDS.filter((k) => row.kinds[k]).map((k) => (
        <div key={k} className="rowline" style={{ padding: ".9em 1.4em", borderTop: "1px solid #2c2118" }}>
          <span style={{ display: "flex", gap: ".7em", alignItems: "center" }}>
            <span style={{ width: "1.8em", height: "1.8em", display: "inline-block" }}>
              <Marker kind={k} />
            </span>
            {KIND_NAME[k]}
          </span>
          <b className="num">
            {row.kinds[k]![0]}/{row.kinds[k]![1]}
          </b>
        </div>
      ))}
    </Sheet>
  );
}

/** Which kinds of marker, landmarks and bean soil the map shows. */
export function FilterSheet({
  area,
  report,
  prefs,
  setPrefs,
  onClose,
}: {
  area: string;
  report: Report;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  onClose: () => void;
}) {
  return (
    <Sheet title="Display Filters" onClose={() => onClose()}>
      <div style={{ padding: "0 1.2em" }}>
        <div style={{ display: "flex", gap: ".6em", margin: ".2em 0 .6em" }}>
          {[
            ["Turn all on", ALL_ON],
            ["Turn all off", ALL_OFF],
          ].map(([label, set]) => (
            <button
              key={label as string}
              className="spoil-btn"
              style={{ margin: 0, padding: ".5em .8em", font: "800 .85em var(--body)" }}
              onClick={() => setPrefs({ ...prefs, ...(set as typeof ALL_ON) })}
            >
              {label as string}
            </button>
          ))}
        </div>
        <div className="small muted" style={{ margin: ".4em 0" }}>
          Completion Progress
        </div>
        <Seg
          items={["Incomplete Only", "All"] as const}
          value={prefs.incompleteOnly ? "Incomplete Only" : "All"}
          onChange={(v) => setPrefs({ ...prefs, incompleteOnly: v === "Incomplete Only" })}
        />
        <div className="small muted" style={{ margin: "1.2em 0 .4em" }}>
          Display Items
        </div>
        {MAP_KINDS.map((k) => (
          <div key={k} className="rowline" style={{ padding: ".7em 0" }}>
            <span style={{ display: "flex", gap: ".7em", alignItems: "center" }}>
              <span style={{ width: "1.8em", height: "1.8em", display: "inline-block" }}>
                <Marker kind={k} />
              </span>
              {KIND_NAME[k]} <span className="muted small">{cat(report, k)?.entries.filter((e) => e.area === area).length ?? 0}</span>
            </span>
            <Toggle on={prefs.kinds[k]} label={KIND_NAME[k]} onChange={(v) => setPrefs({ ...prefs, kinds: { ...prefs.kinds, [k]: v } })} />
          </div>
        ))}
        <div className="small muted" style={{ margin: "1.2em 0 .4em" }}>
          Magic beans
        </div>
        <div className="rowline" style={{ padding: ".55em 0" }}>
          <span style={{ display: "flex", gap: ".7em", alignItems: "center" }}>
            <span style={{ width: "1.8em", height: "1.8em", display: "inline-block" }}>
              <BeanIcon />
            </span>
            Magic bean soil and rides
          </span>
          <Toggle on={!!prefs.beans} label="Magic bean soil and rides" onChange={(v) => setPrefs({ ...prefs, beans: v })} />
        </div>
        <div className="small muted" style={{ margin: "1.2em 0 .4em" }}>
          Landmarks (Rumor Hunt places)
        </div>
        {LAND_KINDS.map((k) => {
          const marks = prefs.marks ?? MAP_DEFAULTS.marks;
          return (
            <div key={k} className="rowline" style={{ padding: ".55em 0" }}>
              <span style={{ display: "flex", gap: ".7em", alignItems: "center" }}>
                <span style={{ width: "1.8em", height: "1.8em", display: "inline-block" }}>
                  <LandIcon kind={k} />
                </span>
                {LANDMARK[k].plural}
              </span>
              <Toggle on={marks[k]} label={LANDMARK[k].plural} onChange={(v) => setPrefs({ ...prefs, marks: { ...marks, [k]: v } })} />
            </div>
          );
        })}
      </div>
    </Sheet>
  );
}
