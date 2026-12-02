import { useEffect, useMemo, useRef, useState } from "react";
import { Back, Chevron, Gear, Locate } from "../components/icons";
import { Sheet, Sync } from "../components/chrome";
import { useLocal } from "../store";
import { areaRows, entriesFor, reportForEra, overall, pct, prettyArea, type Report } from "../report";
import { isMapImageReady, prepareMapImage, placeOfLive, preloadAllMapImages, regroup, useMapIndex, useMapIndexPending } from "../maps";
import { Era, Prefs, PREFS_VERSION, MAP_DEFAULTS, startingLayer } from "./map/prefs";
import { WorldMap } from "./map/WorldMap";
import { AreaMap } from "./map/AreaMap";
import { Settings } from "./map/MapSettings";
import type { Game } from "../model";

interface Props {
  report: Report | null;
  game: Game | null;
  connected: boolean;
  onHome: () => void;
  start?: string | null;
}

export function MapScreen({ report: raw, game, connected, onHome, start }: Props) {
  const idx = useMapIndex();
  const pending = useMapIndexPending();
  const [area, setArea] = useState<string | null>(start ?? null);
  const [opening, setOpening] = useState(false);
  const [openError, setOpenError] = useState<string | null>(null);
  const navigation = useRef(0);
  useEffect(
    () => () => {
      navigation.current++;
    },
    [],
  );
  const [sheet, setSheet] = useState<null | "progress" | "completion" | "filter" | "settings">(null);
  const [sel, setSel] = useState<string | null>(null);
  // (saved settings from before this version lack the newer keys; the defaults fill them in)
  const [saved, setPrefs] = useLocal<Partial<Prefs>>("map.prefs", MAP_DEFAULTS);
  // (filters saved before the current defaults go back to showing everything, once; the other settings are kept)
  const p: Prefs = {
    ...MAP_DEFAULTS,
    ...saved,
    ...(saved.v === PREFS_VERSION ? {} : { kinds: MAP_DEFAULTS.kinds, marks: MAP_DEFAULTS.marks, incompleteOnly: false }),
    v: PREFS_VERSION,
  };
  useEffect(() => {
    if (idx && p.gamePictures) void preloadAllMapImages(idx);
  }, [idx, p.gamePictures]);
  const index = p.gamePictures ? idx : null;
  const report = useMemo(() => regroup(raw, idx), [raw, idx]);
  const eraReport = useMemo(() => reportForEra(report, p.era), [report, p.era]);
  const rows = useMemo(() => areaRows(eraReport), [eraReport]);
  // Completion is shown for both ages together, with the age picked on the map in brackets.
  const eraName = p.era === "child" ? "Child" : "Adult";
  const bothRows = useMemo(() => areaRows(report), [report]);
  const eraRows = useMemo(() => ({ child: areaRows(reportForEra(report, "child")), adult: areaRows(reportForEra(report, "adult")) }), [report]);
  const linkPlace = placeOfLive(idx, game?.map, game?.pos);
  const linkEra: Era | null = game?.age === "adult" ? "adult" : game?.age === "child" ? "child" : null;

  // Like the original, the map follows Link to each new place while the game is connected.
  const lastLink = useRef<string | null>(null);
  useEffect(() => {
    if (connected && p.follow && linkPlace && linkPlace !== lastLink.current && lastLink.current !== null) {
      void go(linkPlace);
    }
    lastLink.current = linkPlace;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [linkPlace, connected]);

  const layerFor = (a: string | null, preferred: Era) =>
    startingLayer(
      a ? (index?.places[a] ?? null) : null,
      preferred,
      a === linkPlace ? (game?.pos?.[1] ?? null) : null,
      a && report ? entriesFor(report, a) : [],
    );
  async function go(a: string | null, preferred: Era = p.era) {
    const ticket = ++navigation.current;
    const image = a ? layerFor(a, preferred).image : null;
    setOpenError(null);
    if (image && !isMapImageReady(image)) {
      setOpening(true);
      try {
        await prepareMapImage(image);
      } catch {
        if (ticket === navigation.current) {
          setOpening(false);
          setOpenError("Could not open that map. Check the connection or game files and try the location again.");
        }
        return;
      }
    }
    if (ticket !== navigation.current) return;
    setOpening(false);
    setArea(a);
    setSel(null);
    setSheet(null);
  }

  if (p.gamePictures && pending) {
    return (
      <div className="mapwrap" style={{ background: "#0f0b08" }}>
        <div className="map-top">
          <button className="icon-btn" onClick={onHome} aria-label="Home">
            <Back />
          </button>
        </div>
        <p className="empty" style={{ marginTop: "5em" }} role="status">
          Opening map...
        </p>
      </div>
    );
  }
  if (!report || areaRows(report).length === 0) {
    return (
      <div className="mapwrap" style={{ background: "#0f0b08" }}>
        <div className="map-top" style={{ background: "none" }}>
          <button className="icon-btn" onClick={onHome} aria-label="Home">
            <Back />
          </button>
          <Sync on={connected} />
        </div>
        <p className="empty" style={{ marginTop: "5em" }}>
          The map needs the list of chests, Gold Skulltulas and Heart pieces, which this app reads from your own Longshot game folder and save. It could not
          find them yet. Start Longshot once, or set OJ_GAME to the folder that holds romfs.
        </p>
      </div>
    );
  }

  const top = (
    <div className="map-top torn">
      <button className="icon-btn" onClick={area ? () => go(null) : onHome} aria-label="Back">
        <Back />
      </button>
      {opening && <small role="status">Opening map...</small>}
      {openError && (
        <small role="alert" style={{ maxWidth: "65%" }}>
          {openError}
        </small>
      )}
      <div style={{ display: "flex", alignItems: "center", gap: ".4em" }}>
        <Sync on={connected} />
        <button className="icon-btn" onClick={() => setSheet("settings")} aria-label="Map settings">
          <Gear />
        </button>
      </div>
    </div>
  );
  const settings = sheet === "settings" && <Settings prefs={p} setPrefs={setPrefs} onClose={() => setSheet(null)} />;
  const progress = sheet === "progress" && (
    <Sheet title="Completion Progress" onClose={() => setSheet(null)}>
      <div style={{ textAlign: "center", padding: ".4em 0 1em" }}>
        <div className="big">{overall(report)}%</div>
        <div className="small muted" style={{ padding: "0 1.4em" }}>
          Child {overall(reportForEra(report, "child"))}% · Adult {overall(reportForEra(report, "adult"))}%. Items that are not placed for one age count for
          both.
        </div>
      </div>
      {[...bothRows]
        .sort((a, b) => pct(b.have, b.of) - pct(a.have, a.of))
        .map((r) => {
          const ofAge = (age: Era) => {
            const row = eraRows[age].find((x) => x.area === r.area);
            return row ? `${pct(row.have, row.of)}%` : "–";
          };
          return (
            <button
              key={r.area}
              className="rowline"
              style={{ width: "100%", background: "none", border: 0, padding: ".9em 1.2em", borderTop: "1px solid #2c2118" }}
              onClick={() => go(r.area)}
            >
              <span>
                <b>{prettyArea(r.area)}</b>
                <span className="small muted" style={{ display: "block" }}>
                  Child {ofAge("child")} · Adult {ofAge("adult")}
                </span>
              </span>
              <span className="num">{pct(r.have, r.of)}%</span>
            </button>
          );
        })}
    </Sheet>
  );

  if (!area) {
    return (
      <div className="mapwrap">
        <WorldMap index={index} rows={rows} linkPlace={linkPlace} showLink={p.showLink && (!linkEra || linkEra === p.era)} onPick={go} />
        {top}
        <div className="map-title">
          Hyrule
          <i />
        </div>
        <div className="era-box">
          <div className="era-tabs" role="group" aria-label="World map era">
            {(["child", "adult"] as Era[]).map((era) => (
              <button key={era} className={p.era === era ? "on" : ""} aria-pressed={p.era === era} onClick={() => setPrefs({ ...p, era })}>
                {era === "child" ? "Child" : "Adult"}
              </button>
            ))}
          </div>
          <div className="era-note-slot">
            <p className="map-era-note">
              Child/Adult progress
              <br />
              are combined
            </p>
          </div>
        </div>
        <button
          className="round"
          style={{ top: "6.4em" }}
          aria-label="Go to Link"
          onClick={() => {
            if (linkPlace) {
              setPrefs({ ...p, era: linkEra ?? p.era });
              void go(linkPlace, linkEra ?? p.era);
            }
          }}
        >
          <Locate />
        </button>
        <button className="pill-map" onClick={() => setSheet("progress")}>
          <Chevron /> Completion {overall(report)}% ({eraName} {overall(eraReport)}%)
        </button>
        {progress}
        {settings}
      </div>
    );
  }

  return (
    <AreaMap
      key={area}
      area={area}
      place={index?.places[area] ?? null}
      report={report}
      game={game}
      linkPlace={linkPlace}
      linkEra={linkEra}
      prefs={p}
      setPrefs={setPrefs}
      sel={sel}
      setSel={setSel}
      sheet={sheet}
      setSheet={setSheet}
      top={top}
      settings={settings}
      onGo={go}
    />
  );
}
