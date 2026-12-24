import { CompletionSheet, FilterSheet, ItemCard } from "./AreaSheets";
import { useEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { Chevron, Close, ExitArrow, Funnel, Locate } from "../../components/icons";
import { BeanIcon, LandIcon, LinkArrow, Marker } from "../../components/art";
import { Maze } from "../../components/Maze";
import { shortLabel, type Near } from "../../hints";
import { beanName, rideArrows, useBeanSoil } from "../../beans";
import { emPx, GROUP_STEP, spreadMarkers } from "../../markerSpread";
import { LAND_KINDS, LANDMARK, useLandmarks } from "../../landmarks";
import { useShared } from "../../store";
import { areaRows, entriesFor, inEra, otherEraNeeded, reportForEra, MAP_KINDS, pct, prettyArea, type Report } from "../../report";
import {
  isMapImageReady,
  prepareMapImage,
  floorOf,
  inWalk,
  placeAt,
  preloadMapSources,
  project,
  useMapImage,
  useMapIndex,
  type MapFloorVariant,
  type MapPlace,
} from "../../maps";
import { Era, Prefs, MAP_DEFAULTS, startingLayer } from "./prefs";
import { Paper, PanZoom } from "./PanZoom";
import type { Game } from "../../model";
import type { AreaRow } from "../../report";

/** What is found of each kind in an area, as the original's banners show it: an icon and "found/all". */
function Counts({ kinds }: { kinds: AreaRow["kinds"] }) {
  return (
    <span className="counts">
      {MAP_KINDS.filter((k) => kinds[k]).map((k) => (
        <i key={k} className={kinds[k]![0] >= kinds[k]![1] ? "full" : ""}>
          <Marker kind={k} />
          {kinds[k]![0]}/{kinds[k]![1]}
        </i>
      ))}
    </span>
  );
}

function floorViewLabel({ waterLevel, roomState }: MapFloorVariant) {
  const label = [];
  if (waterLevel !== null) label.push(`Water level ${waterLevel}`);
  if (roomState !== null) label.push(`Layout ${roomState + 1}`);
  return label.join(" · ") || "Default layout";
}

export function AreaMap(props: {
  area: string;
  place: MapPlace | null;
  report: Report;
  game: Game | null;
  linkPlace: string | null;
  linkEra: Era | null;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  sel: string | null;
  setSel: (s: string | null) => void;
  sheet: null | "progress" | "completion" | "filter" | "settings";
  setSheet: (s: null | "progress" | "completion" | "filter" | "settings") => void;
  top: ReactNode;
  settings: ReactNode;
  onGo: (a: string | null) => void;
}) {
  const { area, place, report, game, linkPlace, linkEra, prefs, setPrefs, sel, setSel, sheet, setSheet, top, settings, onGo } = props;
  const idx = useMapIndex();
  const landmarks = useLandmarks();
  const beanSpots = useBeanSoil();
  // The soft soil picked on this map, whose ride is drawn (a collectible or landmark picked instead clears it).
  const [bean, setBean] = useState<string | null>(null);
  const [found] = useShared<Record<string, number>>("gossip.found", {});
  // Landmarks Link has stood right beside while the app was connected (when, as a time). The save has no flag for "spoke to this
  // stone" or "entered this grotto", so this is the best the app can tell; it is kept apart from the Rumor Hunt points.
  const [visited, setVisited] = useShared<Record<string, number>>("landmark.visited", {});
  const [mark, setMark] = useState<string | null>(null);
  // (a landmark picked on one map isn't picked on the next)
  useEffect(() => setMark(null), [area]);
  useEffect(() => setBean(null), [area]);
  const [seenWalk, setSeenWalk] = useShared<number[]>("lostwood.seen", []);
  const here = linkPlace === area;
  const allEntries = entriesFor(report, area);

  // ----- which picture: the era (field maps) or the floor (dungeons)
  const eras: Era[] = place ? (["child", "adult"] as Era[]).filter((e) => place[e]) : [];
  const firstLayer = startingLayer(
    place,
    prefs.era,
    here ? (game?.pos?.[1] ?? null) : null,
    allEntries.filter((e) => inEra(e, prefs.era)),
  );
  const [era, setEra] = useState<Era>(firstLayer.era);
  const otherNeeded = otherEraNeeded(allEntries, era);
  const canSwitchEra = eras.length > 1 || !!place?.dungeon || !place;
  const all = allEntries.filter((e) => inEra(e, era));
  const blank = { area, kinds: {}, have: 0, of: 0 };
  const row = areaRows(reportForEra(report, era)).find((r) => r.area === area) ?? blank;
  const both = areaRows(report).find((r) => r.area === area) ?? blank;
  const floors = place?.floors ?? [];
  const [floor, setFloor] = useState(firstLayer.floor);
  const [view, setView] = useState<string>();
  const floorViews = floors[floor]?.variants ?? [];
  const floorView = floorViews.find((v) => v.image === view) ?? floorViews[0];
  const [layerBusy, setLayerBusy] = useState(false);
  const [layerError, setLayerError] = useState(false);
  const layerRequest = useRef(0);
  useEffect(
    () => () => {
      layerRequest.current++;
    },
    [],
  );
  async function pickLayer(nextEra: Era, nextFloor: number, nextView?: MapFloorVariant) {
    const ticket = ++layerRequest.current;
    const image = place ? (place.dungeon ? (nextView?.image ?? floors[nextFloor]?.image) : place[nextEra]?.image) : null;
    setLayerError(false);
    if (image && !isMapImageReady(image)) {
      setLayerBusy(true);
      try {
        await prepareMapImage(image);
      } catch {
        if (ticket === layerRequest.current) {
          setLayerBusy(false);
          setLayerError(true);
        }
        return;
      }
    }
    if (ticket !== layerRequest.current) return;
    setLayerBusy(false);
    setEra(nextEra);
    setFloor(nextFloor);
    setView(nextView?.image);
    if (nextEra !== era) setPrefs({ ...prefs, era: nextEra });
  }
  const pickEra = (next: Era) => void pickLayer(next, floor, floorView);
  function pickFloor(next: number) {
    const sameLevel = floors[next]?.variants?.find((v) => v.waterLevel !== null && v.waterLevel === floorView?.waterLevel);
    void pickLayer(era, next, next === floor ? floorView : sameLevel);
  }
  const imageName = place ? (place.dungeon ? (floorView?.image ?? floors[floor]?.image) : place[era]?.image) : null;
  const img = useMapImage(imageName);
  const usePicture = !!(place && imageName);
  const aspect = img ? img.h / img.w : 0.72;

  // ----- positions
  let proj: (x: number, z: number) => { left: number; top: number };
  if (usePicture) {
    proj = (x, z) => project(place!, x, z, aspect);
  } else {
    const pts = all.filter((e) => e.pos);
    const xs = pts.map((e) => e.pos![0]),
      zs = pts.map((e) => e.pos![2]);
    const minx = Math.min(...xs, 0),
      maxx = Math.max(...xs, 1),
      minz = Math.min(...zs, 0),
      maxz = Math.max(...zs, 1);
    const spanx = Math.max(maxx - minx, 40),
      spanz = Math.max(maxz - minz, 40);
    proj = (x, z) => ({ left: 12 + (76 * (x - minx)) / spanx, top: 16 + (56 * (z - minz)) / spanz });
  }
  const onFloor = (y: number) => !place?.dungeon || !usePicture || floorOf(place, y) === floor;
  const shown = all.filter((e) => prefs.kinds[e.kind] && (!prefs.incompleteOnly || e.have < e.of) && (!e.pos || onFloor(e.pos[1])));
  const selected = shown.find((e) => e.id === sel) ?? null;
  // Magic bean soil on this map (field pictures only; it is there as a child and, grown, as an adult).
  const soils = prefs.beans && usePicture && !place!.dungeon ? (beanSpots ?? []).filter((s) => placeAt(idx, s.area, s.pos[0], s.pos[2]) === area) : [];
  const soil = soils.find((s) => s.id === bean) ?? null;
  // Rumor Hunt landmarks on this map (field pictures only).
  const lands =
    usePicture && !place!.dungeon
      ? (landmarks ?? []).filter(
          (m) => (prefs.marks ?? MAP_DEFAULTS.marks)[m.kind] && m.eras.includes(era) && placeAt(idx, m.area, m.pos[0], m.pos[2]) === area,
        )
      : [];
  const nearby: Near[] = [
    ...((usePicture && !place?.dungeon ? place?.[era]?.exits : null) ?? [])
      .filter((x) => x.to)
      .map((x) => ({ name: `the way to ${prettyArea(x.to)}`, x: x.x, z: x.z })),
    ...(landmarks ?? [])
      .filter((m) => m.eras.includes(era) && placeAt(idx, m.area, m.pos[0], m.pos[2]) === area)
      .map((m) => ({ name: `a ${LANDMARK[m.kind].name}`, x: m.pos[0], z: m.pos[2] })),
  ];
  const link =
    here && game?.pos && onFloor(game.pos[1]) && (!usePicture || place!.dungeon || !linkEra || linkEra === era) ? proj(game.pos[0], game.pos[2]) : null;
  const exits = usePicture && !place!.dungeon ? (place![era]?.exits ?? []) : [];
  const walk = usePicture && !place!.dungeon ? (place![era]?.walk ?? []) : [];
  const walked = useMemo(() => new Set(seenWalk), [seenWalk]);
  // Mark each landmark Link stands within about 4 m of (and no more than 6 m above or below).
  useEffect(() => {
    if (!here || !game?.pos || !landmarks || !linkEra) return;
    const [x, y, z] = game.pos;
    const near = landmarks.filter(
      (m) =>
        !visited[m.id] &&
        m.eras.includes(linkEra) &&
        placeAt(idx, m.area, m.pos[0], m.pos[2]) === area &&
        Math.hypot(m.pos[0] - x, m.pos[2] - z) <= 4 &&
        Math.abs(m.pos[1] - y) <= 6,
    );
    if (near.length) setVisited({ ...visited, ...Object.fromEntries(near.map((m) => [m.id, Date.now()])) });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game?.pos?.[0], game?.pos?.[1], game?.pos?.[2], here, landmarks]);
  // Remember each maze volume Link walks through, to draw only those when "reveal as I explore" is on.
  useEffect(() => {
    if (!here || !walk.length || !game?.pos) return;
    const now = walk.flatMap((w, i) => (inWalk(w, game.pos![0], game.pos![2]) && !walked.has(i) ? [i] : []));
    if (now.length) setSeenWalk([...seenWalk, ...now]);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game?.pos?.[0], game?.pos?.[2], here, walk.length]);
  const pct2 = (v: number) => `${v}%`;
  // How many layers are switched on (item kinds and landmark kinds).
  const layersOn =
    MAP_KINDS.filter((k) => prefs.kinds[k]).length + LAND_KINDS.filter((k) => (prefs.marks ?? MAP_DEFAULTS.marks)[k]).length + (prefs.beans ? 1 : 0);
  // Without Link to follow, open on the middle of what is drawn (the area's pictures have wide empty margins).
  const drawn = [...all.filter((e) => e.pos && onFloor(e.pos[1])).map((e) => proj(e.pos![0], e.pos![2])), ...exits.map((x) => proj(x.x, x.z))];
  const centre = drawn.length
    ? {
        x: (Math.min(...drawn.map((d) => d.left)) + Math.max(...drawn.map((d) => d.left))) / 200,
        y: (Math.min(...drawn.map((d) => d.top)) + Math.max(...drawn.map((d) => d.top))) / 200,
      }
    : null;
  const openOn = (k: number) => all.some((e) => e.pos && e.have < e.of && floorOf(place!, e.pos[1]) === k);

  // Read the other era's or floors' pictures now, so switching to them is instant.
  useEffect(() => {
    if (place) preloadMapSources([place.child?.image, place.adult?.image, ...place.floors.map((f) => f.image)]);
  }, [place]);

  // `px`: the picture's width on screen, which decides which markers cover each other (the paper stand-in fills the view).
  const layer = (px: number = emPx() * 26) => {
    const em = emPx();
    const spots = [
      ...shown.flatMap((e) => (e.pos ? [{ key: `i:${e.id}`, ...proj(e.pos[0], e.pos[2]) }] : [])),
      ...lands.map((m) => ({ key: `l:${m.id}`, ...proj(m.pos[0], m.pos[2]) })),
      ...soils.map((s) => ({ key: `b:${s.id}`, ...proj(s.pos[0], s.pos[2]) })),
    ];
    const spread = spreadMarkers(spots, px, aspect, em);
    // Markers that would cover each other are set in a row on their group's centre.
    const at = (key: string, q: { left: number; top: number }) => {
      const m = spread.shift.get(key);
      return { left: pct2(q.left), top: pct2(q.top), ...(m ? ({ "--dx": `${m.dx}em`, "--dy": `${m.dy}em` } as CSSProperties) : {}) };
    };
    // Arrows along the picked ride, so the way it goes is clear: the ride starts at the soil and follows the route in order.
    const arrows = soil ? rideArrows(soil.path, proj, aspect) : [];
    return (
      <>
        {usePicture && img && <img className="pz-img" src={img.url} alt="" draggable={false} />}
        {walk.length > 0 && <Maze walk={walk} place={place!} aspect={aspect} seen={prefs.reveal ? walked : null} />}
        {exits.map((x, i) => {
          const q = proj(x.x, x.z);
          const ang = (Math.atan2(q.top - 50, (q.left - 50) / aspect) * 180) / Math.PI + 90;
          return (
            <button key={i} className="exit" style={{ left: pct2(q.left), top: pct2(q.top) }} onClick={() => onGo(x.to)} aria-label={`To ${prettyArea(x.to)}`}>
              <span className="chev">
                <span style={{ display: "grid", transform: `rotate(${ang}deg)` }}>
                  <ExitArrow />
                </span>
              </span>
              <small>{prettyArea(x.to)}</small>
            </button>
          );
        })}
        {spread.groups.map((g, i) => (
          <span key={i} className="mk-grp" style={{ left: pct2(g.left), top: pct2(g.top), width: `${(g.n - 1) * GROUP_STEP + 2.4}em` }} aria-hidden />
        ))}
        {soil && (
          <>
            <svg className="bean-route" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
              <polyline
                points={soil.path
                  .map((p) => {
                    const q = proj(p[0], p[2]);
                    return `${q.left},${q.top}`;
                  })
                  .join(" ")}
                className="under"
              />
              <polyline
                points={soil.path
                  .map((p) => {
                    const q = proj(p[0], p[2]);
                    return `${q.left},${q.top}`;
                  })
                  .join(" ")}
                className="line"
              />
            </svg>
            {arrows.map((a, i) => (
              <span
                key={i}
                className="bean-arrow"
                style={{ left: pct2(a.left), top: pct2(a.top), transform: `translate(-50%, -50%) rotate(${a.deg}deg)` }}
                aria-hidden
              />
            ))}
            {soil.stops.map((p, i) => {
              const q = proj(p[0], p[2]);
              return <span key={i} className="bean-stop" style={{ left: pct2(q.left), top: pct2(q.top) }} title="Where the ride lets you off" />;
            })}
          </>
        )}
        {soils.map((s) => {
          const q = proj(s.pos[0], s.pos[2]);
          return (
            <button
              key={s.id}
              className={`mk bean ${s.id === bean ? "sel" : ""}`}
              style={at(`b:${s.id}`, q)}
              onClick={() => {
                setSel(null);
                setMark(null);
                setBean(s.id === bean ? null : s.id);
              }}
              aria-label={`Magic bean soil, ${beanName(s, beanSpots ?? [])}`}
              aria-pressed={s.id === bean}
            >
              <BeanIcon />
            </button>
          );
        })}
        {shown.map((e) => {
          if (!e.pos) return null;
          const q = proj(e.pos[0], e.pos[2]);
          return (
            <button
              key={e.id}
              className={`mk ${e.id === sel ? "sel" : ""} ${e.have >= e.of ? "done" : ""}`}
              style={at(`i:${e.id}`, q)}
              onClick={() => {
                setMark(null);
                setBean(null);
                setSel(e.id);
              }}
              aria-label={shortLabel(e.label)}
            >
              <Marker kind={e.kind} done={e.have >= e.of} />
            </button>
          );
        })}
        {lands.map((m) => {
          const q = proj(m.pos[0], m.pos[2]);
          return (
            <button
              key={m.id}
              className={`mk land ${m.id === mark ? "sel" : ""} ${found[m.id] || visited[m.id] ? "done" : ""}`}
              style={at(`l:${m.id}`, q)}
              onClick={() => {
                setSel(null);
                setBean(null);
                setMark(m.id === mark ? null : m.id);
              }}
              aria-label={LANDMARK[m.kind].name}
            >
              <LandIcon kind={m.kind} done={!!(found[m.id] || visited[m.id])} />
            </button>
          );
        })}
        {link && prefs.showLink && (
          <div
            className="link"
            style={{ left: pct2(link.left), top: pct2(link.top), transform: `translate(-50%, -50%) rotate(${180 - (game?.facing ?? 180)}deg)` }}
          >
            <LinkArrow />
          </div>
        )}
      </>
    );
  };

  return (
    <div className="mapwrap">
      {usePicture ? (
        <>
          {/* (the key says whether Link is in this area, not whether he is drawn: he is hidden on the other age's picture,
              and switching ages must not move the map. The floor is left out too: every floor's picture covers the same
              ground, so going up or down keeps the same spot in view) */}
          <PanZoom aspect={aspect} cover={1.7} focus={link ? { x: link.left / 100, y: link.top / 100 } : centre} focusKey={`${area}:${here && !!game?.pos}`}>
            {(_zoom, view) => (img ? layer(view.px) : null)}
          </PanZoom>
          {!img && (
            <p className="empty" style={{ position: "absolute", top: "45%", left: 0, right: 0, textAlign: "center" }}>
              Reading the map from your game files…
            </p>
          )}
        </>
      ) : (
        <>
          <Paper seed={area} />
          <div style={{ position: "absolute", inset: 0 }}>{layer()}</div>
        </>
      )}
      {top}
      {(layerBusy || layerError) && (
        <p className="map-layer-status" role="status">
          {layerError ? "Could not open that layer. Please try again." : "Opening map layer..."}
        </p>
      )}
      <div className="map-title">
        {prettyArea(area)}
        <i />
      </div>
      {canSwitchEra && (
        <div className="era-box">
          <div className="era-tabs">
            {(eras.length ? eras : (["child", "adult"] as Era[])).map((e) => (
              <button key={e} className={e === era ? "on" : ""} aria-pressed={e === era} onClick={() => pickEra(e)}>
                {e === "child" ? "Child" : "Adult"}
              </button>
            ))}
          </div>
          {otherNeeded > 0 && (
            <div className="era-note-slot">
              <p className="map-era-note" aria-live="polite">
                {otherNeeded} {otherNeeded === 1 ? "collectible still" : "collectibles still"}
                <br />
                needed as <b>{era === "child" ? "Adult" : "Child"}</b>.
              </p>
            </div>
          )}
          {floorViews.length > 1 && (
            <select
              className="floor-view"
              aria-label="Floor map view"
              value={floorView.image}
              onChange={(e) =>
                void pickLayer(
                  era,
                  floor,
                  floorViews.find((v) => v.image === e.target.value),
                )
              }
            >
              {floorViews.map((v) => (
                <option key={v.image} value={v.image}>
                  {floorViewLabel(v)}
                </option>
              ))}
            </select>
          )}
        </div>
      )}
      {usePicture && place!.dungeon && floors.length > 1 && (
        <div className="floor-tabs">
          {[...floors.keys()].reverse().map((k) => (
            <button key={k} className={k === floor ? "on" : ""} onClick={() => pickFloor(k)} disabled={!floors[k].image}>
              {floors[k].name}
              {openOn(k) && <i />}
              {here && game?.pos && floorOf(place!, game.pos[1]) === k && <b className="here" aria-label="Link is here" />}
            </button>
          ))}
        </div>
      )}
      <button className="round" style={{ top: "6.4em" }} aria-label="Go to Link" onClick={() => linkPlace && onGo(linkPlace)}>
        <Locate />
      </button>
      <button className="filter-btn" aria-label={layersOn ? `Filters, ${layersOn} switched on` : "Filters"} onClick={() => setSheet("filter")}>
        <Funnel />
        <span>Filters</span>
        {layersOn > 0 && <b>{layersOn}</b>}
      </button>
      {shown.length === 0 && lands.length === 0 && soils.length === 0 && (
        <p className="map-hint">
          {layersOn === 0 ? "Everything is switched off. Open Filters to choose what to see." : "Nothing to show here with these filters."}
        </p>
      )}
      {!selected && here && linkEra && !place?.dungeon && eras.includes(linkEra) && linkEra !== era && (
        <button className="pill-era" onClick={() => pickEra(linkEra)}>
          Switch map to Link's current era ›
        </button>
      )}
      {!selected && (
        <button className="pill-map" onClick={() => setSheet("completion")}>
          <Chevron /> Area Completion {pct(both.have, both.of)}% ({era === "child" ? "Child" : "Adult"} {pct(row.have, row.of)}%)
        </button>
      )}
      {!selected && (
        <div className="corner-counts">
          <Counts kinds={row.kinds} />
        </div>
      )}

      {soil && (
        <aside className="bean-card" aria-label="Magic bean soil">
          <header>
            <b>Magic bean soil</b>
            <button className="x" onClick={() => setBean(null)} aria-label="Close">
              <Close />
            </button>
          </header>
          <div className="small">{beanName(soil, beanSpots ?? [])}</div>
          <div className="small muted">
            Ride: {Math.round(soil.length)} m loop, {soil.stops.length} {soil.stops.length === 1 ? "stop" : "stops"} (dots)
          </div>
          <div className="small muted">It starts at the soil and goes the way the arrows point.</div>
        </aside>
      )}
      {mark &&
        (() => {
          const m = landmarks?.find((x) => x.id === mark);
          if (!m) return null;
          return (
            <section className="sheet" style={{ background: "#14100c" }}>
              <div className="grab" />
              <header>
                <span style={{ display: "flex", gap: ".8em", alignItems: "center" }}>
                  <span style={{ width: "2.6em", height: "2.6em", display: "inline-block" }}>
                    <LandIcon kind={m.kind} />
                  </span>
                  <b>{LANDMARK[m.kind].name}</b>
                </span>
                <button className="x" onClick={() => setMark(null)} aria-label="Close">
                  <Close />
                </button>
              </header>
              <p className="small muted" style={{ padding: "0 1.2em 1.2em" }}>
                {found[m.id]
                  ? `Found in Rumor Hunt on ${new Date(found[m.id]).toLocaleDateString()}.`
                  : visited[m.id]
                    ? `Visited on ${new Date(visited[m.id]).toLocaleDateString()}: Link stood right beside it while the app was connected. (The save doesn't record whether you spoke to it or went in, so this only means you were there.) Tap Found! in Rumor Hunt for the points.`
                    : "A Rumor Hunt place. Stand beside it with the bridge on and the app marks it as visited; tap Found! in Rumor Hunt for the points."}
                {m.eras.length === 1 ? ` Only there as ${m.eras[0]} Link.` : ""}
              </p>
            </section>
          );
        })()}
      {selected && <ItemCard item={selected} prefs={prefs} place={place} nearby={nearby} onClose={() => setSel(null)} />}

      {sheet === "completion" && (
        <CompletionSheet area={area} row={row} both={both} eraName={era === "child" ? "Child" : "Adult"} onClose={() => setSheet(null)} />
      )}
      {sheet === "filter" && <FilterSheet area={area} report={report} prefs={prefs} setPrefs={setPrefs} onClose={() => setSheet(null)} />}
      {settings}
    </div>
  );
}
