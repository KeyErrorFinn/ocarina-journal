import { type CSSProperties } from "react";
import { LinkArrow, Marker } from "../../components/art";
import { WORLD } from "../../data/content";
import { areaRows, KIND_NAME, MAP_KINDS, pct, prettyArea, type AreaRow } from "../../report";
import { useMapImage, type MapIndex } from "../../maps";
import { Paper, PanZoom } from "./PanZoom";

/** A place's name on the world map: a small plaque with a ring for how much of it is found. Hovering it (or focusing it
 *  with the keyboard) opens a card of what has been found there and what is still missing. */
function Plaque({
  name,
  row,
  dungeon,
  dot,
  side,
  left,
  top,
  onPick,
}: {
  name: string;
  row?: AreaRow;
  dungeon: boolean;
  dot: boolean;
  side: string;
  left: number;
  top: number;
  onPick: () => void;
}) {
  const p = row ? pct(row.have, row.of) : 0,
    done = !!row && row.have >= row.of;
  const kinds = row ? MAP_KINDS.filter((k) => row.kinds[k]) : [];
  return (
    <button
      className={`plaque ${dot ? "dot" : ""} ${dungeon ? "dun" : ""} ${done ? "done" : ""}`}
      style={{ left: `${left}%`, top: `${top}%` }}
      onClick={onPick}
      aria-label={row ? `${name}, ${p}% found` : name}
    >
      {!dot && (
        <>
          {row && (
            <span className="ring" style={{ "--p": p } as CSSProperties}>
              {done && "✓"}
            </span>
          )}
          <span className="nm">{name}</span>
          {row && !done && <span className="pc">{p}%</span>}
        </>
      )}
      <span className={`acard ${side}`} role="tooltip">
        <b className="acard-t">
          {name}
          <span>{row ? `${p}%` : ""}</span>
        </b>
        {kinds.map((k) => {
          const [h, o] = row!.kinds[k]!;
          return (
            <span key={k} className={`acard-row ${h >= o ? "full" : ""}`}>
              <span className="ic">
                <Marker kind={k} done={h >= o} />
              </span>
              <span className="k">{KIND_NAME[k]}</span>
              <span className="v">
                {h}/{o}
              </span>
              <i className="bar">
                <i style={{ width: `${(100 * h) / o}%` }} />
              </i>
            </span>
          );
        })}
        {!row && <small>Nothing to collect here.</small>}
      </span>
    </button>
  );
}

/** The game's world map with each place's name where the game puts it. */
export function WorldMap({
  index,
  rows,
  linkPlace,
  showLink,
  onPick,
}: {
  index: MapIndex | null;
  rows: ReturnType<typeof areaRows>;
  linkPlace: string | null;
  showLink: boolean;
  onPick: (a: string) => void;
}) {
  const img = useMapImage(index ? index.world.image : null);
  const byArea = new Map(rows.map((r) => [r.area, r]));
  if (index && !img) return null; // (the picture is still being read: plain paper rather than a stand-in map)
  if (!index || !img) {
    // (no game pictures: the app's own schematic)
    return (
      <div style={{ position: "absolute", inset: 0, overflowY: "auto", scrollbarWidth: "none" }}>
        <div style={{ position: "relative", height: "230%" }}>
          <Paper seed="world" world />
          {rows.map((r) => {
            const q = WORLD[r.area] ?? { x: 50, y: 50 };
            return (
              <button
                key={r.area}
                className="cap"
                style={{ left: `${Math.min(86, Math.max(14, q.x))}%`, top: `${6 + q.y * 0.9}%`, cursor: "pointer", fontSize: ".72em" }}
                onClick={() => onPick(r.area)}
              >
                {prettyArea(r.area)}
                <small>
                  {r.have}/{r.of}
                  {r.have >= r.of ? " ✓" : ""}
                </small>
              </button>
            );
          })}
        </div>
      </div>
    );
  }
  const { width: W, height: H, labels } = index.world;
  const at = (id: string) => labels[id] && { left: 50 + (labels[id][0] / W) * 100, top: 50 - (labels[id][1] / H) * 100 };
  const here = linkPlace ? at(linkPlace) : null;
  return (
    <PanZoom aspect={img.h / img.w} cover focus={here ? { x: here.left / 100, y: here.top / 100 } : { x: 0.55, y: 0.5 }} focusKey={linkPlace ?? "centre"}>
      {(zoom, view) => (
        <>
          <img className="pz-img" src={img.url} alt="" draggable={false} />
          {Object.keys(labels).map((id) => {
            const p = at(id)!,
              dungeon = !!index.places[id]?.dungeon;
            // (the hover card opens toward the middle of the screen so it stays in view)
            const fx = (p.left / 100 - view.x0) / (view.x1 - view.x0),
              fy = (p.top / 100 - view.y0) / (view.y1 - view.y0);
            const side = `${fy < 0.42 ? "below" : "above"} ${fx < 0.3 ? "from-left" : fx > 0.7 ? "from-right" : ""}`;
            // (dungeons sit close to their areas: a small badge until zoomed in, then their name too)
            return (
              <Plaque
                key={id}
                name={prettyArea(id)}
                row={byArea.get(id)}
                dungeon={dungeon}
                dot={dungeon && zoom < 1.6}
                side={side}
                left={p.left}
                top={p.top}
                onPick={() => onPick(id)}
              />
            );
          })}
          {here && showLink && (
            <div className="link" style={{ left: `${here.left}%`, top: `calc(${here.top}% - 1.9em)` }}>
              <LinkArrow />
            </div>
          )}
        </>
      )}
    </PanZoom>
  );
}
