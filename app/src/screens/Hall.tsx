import { useState, type RefObject } from "react";
import { Header, RefreshBtn, Tabs } from "../components/chrome";
import { Crest } from "../components/art";
import { Rosette } from "../components/medals";
import { cat, hallTime, prettyArea, type RepEntry, type RepHall, type Report } from "../report";
import type { Entry } from "../model";
import { useMapImage } from "../maps";
import { useListScroll } from "../listScroll";
import hallBg from "../assets/bg/hall.webp";

const TABS = ["Records", "Rankings"] as const;

// [V] The four statues have distinct defeat records. Fight locations were checked against Longshot 3.2.0 placements.
const IRON_KNUCKLES: Record<string, { variant: string; area: string }> = {
  "enemies/Enemy_IronKnuckle_Silver": { variant: "Silver", area: "SpiritTemple" },
  "enemies/Enemy_MiddleBoss_IronKnuckle_Nabooru": { variant: "Nabooru", area: "SpiritTemple" },
  "enemies/Enemy_IronKnuckle_White": { variant: "White", area: "InsideGanonCastle" },
  "enemies/Enemy_IronKnuckle_Black": { variant: "Black", area: "InsideGanonCastle" },
};

// [V] Each pair shares a statue unlock in EnemyMuseum. Keep the per-variant save counts in the details.
const SWARM_VARIANTS: Record<string, { id: string; label: string }> = {
  "enemies/Enemy_Guay": { id: "enemies/Enemy_Guay_Boss", label: "Flock leader" },
  "enemies/Enemy_Stalchild": { id: "enemies/Enemy_Stalchild_Big", label: "Big Stalchild" },
};

type Foe = RepEntry & { boss: boolean; variant?: RepEntry };

const defeated = (foe: Foe) => !!(foe.have || foe.variant?.have);
const defeatStatus = (foe: RepEntry) => (foe.have ? (foe.count ? `Defeated ×${foe.count}` : "Defeated") : "Not yet");
const rowStatus = (foe: Foe) => (foe.variant?.have && !foe.have ? "Variant defeated" : defeatStatus(foe));

export function Hall({
  report,
  entries,
  onHome,
  scrollPositions,
}: {
  report: Report | null;
  entries: Entry[];
  onHome: () => void;
  scrollPositions: RefObject<Record<string, number>>;
}) {
  const [openId, setOpen] = useState<string | null>(null);
  const [tab, setTab] = useState<(typeof TABS)[number]>("Records");
  const listRef = useListScroll(scrollPositions, "foes");
  // (in the order Link meets them, not the report's alphabetical one)
  const STORY = ["Gohma", "Dodongo", "Barinade", "PhantomGanon", "Volvagia", "Morpha", "BongoBongo", "Twinrova", "Ganondorf", "Ganon"];
  const story = (id: string) => {
    const i = STORY.indexOf(id.split("/").pop() ?? "");
    return i < 0 ? 99 : i;
  };
  const bosses: Foe[] = (cat(report, "bosses")?.entries ?? []).map((e) => ({ ...e, boss: true })).sort((a, b) => story(a.id) - story(b.id));
  const enemies = cat(report, "enemies")?.entries ?? [];
  const byId = new Map(enemies.map((e) => [e.id, e]));
  const groupedIds = new Set(
    Object.entries(SWARM_VARIANTS)
      .filter(([id]) => byId.has(id))
      .map(([, variant]) => variant.id),
  );
  const foes: Foe[] = enemies.filter((e) => !groupedIds.has(e.id)).map((e) => ({ ...e, boss: false, variant: byId.get(SWARM_VARIANTS[e.id]?.id) }));
  const open = bosses.find((e) => e.id === openId) ?? foes.find((e) => e.id === openId);
  const label = (e: Foe) => (IRON_KNUCKLES[e.id] ? `${e.label} (${IRON_KNUCKLES[e.id].variant})` : e.label);
  const area = (e: Foe) => IRON_KNUCKLES[e.id]?.area ?? e.area;
  const done = (l: Foe[]) => l.filter(defeated).length;
  const hall = report?.hall ?? [];
  const recordOf = (e: Foe): RepHall | undefined => {
    const last = e.id.split("/").pop() ?? "";
    return hall.find((h) => h.id === (e.boss ? `Enemy_DungeonBoss_${last}` : last));
  };
  const trials = hall.filter((h) => h.id.startsWith("trial/"));

  // A defeated boss's title card, from the player's own game files (see `bossname/` in oj-gamedata's maps.rs).
  const card = useMapImage(open?.boss && open.have ? `bossname/${open.id.split("/").pop()}` : null);

  if (open) {
    const best = hallTime(recordOf(open));
    const fights = entries.filter((e) => e.type === "battle_ended") as Extract<Entry, { type: "battle_ended" }>[];
    return (
      <>
        <Header title={label(open)} left="back" onLeft={() => setOpen(null)} right={<RefreshBtn />} sub={open.boss ? "Boss" : "Enemy"} />
        <Tabs tabs={TABS} value={tab} onChange={setTab} />
        <div key={open.id} className="scroll grain">
          {tab === "Records" ? (
            <>
              {open.boss ? (
                <div className="hall-hero" style={{ backgroundImage: `url(${hallBg})` }}>
                  {card ? <img src={card.url} alt={open.label} /> : <span className="hall-name">{open.have ? open.label : "???"}</span>}
                </div>
              ) : (
                <div style={{ width: "5em", margin: "1.4em auto 0" }}>
                  <Crest name={open.label} />
                </div>
              )}
              <div style={{ textAlign: "center", padding: ".6em 0 .4em" }}>
                <div className="small muted">Status</div>
                <div className="big" style={{ fontSize: "1.8em" }}>
                  {rowStatus(open)}
                </div>
                {area(open) && <div className="small muted">{prettyArea(area(open))}</div>}
              </div>
              {open.variant && (
                <div className="card">
                  <h3>Defeat records</h3>
                  <div className="rowline">
                    <span>{open.label}</span>
                    <span>{defeatStatus(open)}</span>
                  </div>
                  <div className="rowline">
                    <span>{SWARM_VARIANTS[open.id].label}</span>
                    <span>{open.variant.have ? defeatStatus(open.variant) : "No separate count recorded"}</span>
                  </div>
                </div>
              )}
              <div className="card">
                <h3>Best time</h3>
                {best ? (
                  <>
                    <div className="big" style={{ fontSize: "2em" }}>
                      {best.clock}
                    </div>
                    <div className="small muted">{best.words}</div>
                    <p className="small muted">
                      From the game's rematch record.{open.boss && " The game does not add boss rematches to the defeat count above."}
                    </p>
                  </>
                ) : (
                  <p className="small muted">
                    {recordOf(open) ? "No rematch time recorded yet in this save." : "This one has no timed rematch."} Medal tiers (Bronze to Master) belong to
                    the original phone app and are not in the game's files, so none are shown.
                  </p>
                )}
              </div>
            </>
          ) : (
            <>
              <p className="note">Global rankings come from Nintendo's servers and are not available on PC. Your own battle lengths from this session:</p>
              {fights.length === 0 && <p className="empty">No battles recorded yet. Fight something with the bridge on.</p>}
              {fights.map((f, i) => (
                <div key={i} className="rank">
                  <b className="n">{i + 1}</b>
                  <span>Battle</span>
                  <span className="num">{Math.round(f.secs)} s</span>
                </div>
              ))}
            </>
          )}
        </div>
      </>
    );
  }

  const row = (e: Foe) => (
    <button key={e.id} className={`listcard foe ${defeated(e) ? "" : "locked"}`} onClick={() => setOpen(e.id)}>
      <Rosette tier={defeated(e) ? (e.boss ? 3 : 1) : 0} />
      <span className="mid">
        {defeated(e) || IRON_KNUCKLES[e.id] ? label(e) : "???"}
        {IRON_KNUCKLES[e.id] && <span className="small foe-area">{prettyArea(area(e))}</span>}
        <span className="time">{hallTime(recordOf(e))?.clock ?? (e.variant?.have && !e.have ? "Variant defeated" : defeatStatus(e))}</span>
        {hallTime(recordOf(e)) && <span className="time-words">{hallTime(recordOf(e))?.words}</span>}
      </span>
      <span className="chev" aria-hidden>
        ›
      </span>
    </button>
  );

  return (
    <>
      <Header
        title="Hall of Foes"
        onLeft={onHome}
        right={<RefreshBtn />}
        help="Every enemy kind and boss the game tracks, with whether you have defeated it. Defeat counts and rematch times are read from your save. The game does not count boss rematches as defeats, but mini-boss rematches can count."
      />
      <div key="list" ref={report ? listRef : null} className="scroll grain">
        {!report ? (
          <p className="empty">No save report yet.</p>
        ) : (
          <>
            {trials.length > 0 && (
              <>
                <div className="rowline" style={{ margin: "1em 1.2em 0" }}>
                  <b>Trials</b>
                  <span className="num">
                    {trials.filter((t) => t.recorded).length}/{trials.length}
                  </span>
                </div>
                {trials.map((t) => (
                  <div key={t.id} className={`listcard ${t.recorded ? "" : "locked"}`}>
                    <span className="mid" style={{ textAlign: "left" }}>
                      {t.label}
                      <div className="time">{hallTime(t)?.clock ?? "Not yet"}</div>
                      {hallTime(t) && <div className="time-words">{hallTime(t)?.words}</div>}
                    </span>
                  </div>
                ))}
              </>
            )}
            <div className="rowline" style={{ margin: "1em 1.2em 0" }}>
              <b>Bosses</b>
              <span className="num">
                {done(bosses)}/{bosses.length}
              </span>
            </div>
            {bosses.map(row)}
            <div className="rowline" style={{ margin: "1.2em 1.2em 0" }}>
              <b>Enemies</b>
              <span className="num">
                {done(foes)}/{foes.length}
              </span>
            </div>
            {foes.map(row)}
          </>
        )}
      </div>
    </>
  );
}
