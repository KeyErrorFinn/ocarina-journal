import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { PAD_MAP, type MapSteer } from "../../padNav";

/** Hand-drawn-style paper, used when the game's own map pictures cannot be read. Not any in-game map. */
export function Paper({ seed, world }: { seed: string; world?: boolean }) {
  const h = [...seed].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7);
  const r = (i: number) => ((h >> (i % 24)) & 31) / 31;
  const blob = `M${14 + r(1) * 10} ${30 + r(2) * 10} C${30 + r(3) * 10} ${10 + r(4) * 8} ${70 + r(5) * 10} ${10 + r(6) * 8} ${86 - r(7) * 8} ${28 + r(8) * 8}
    C${96} ${48 + r(9) * 10} ${90 - r(10) * 6} ${80 + r(11) * 8} ${64 + r(12) * 8} ${88 + r(13) * 5} C${40 + r(14) * 10} ${98} ${16 + r(15) * 8} ${88} ${10 + r(16) * 6} ${64 + r(17) * 8} C${6} ${50} ${8} ${38} ${14 + r(1) * 10} ${30 + r(2) * 10}Z`;
  return (
    <svg className="paper" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
      <defs>
        <filter id="pap">
          <feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed={h % 50} />
          <feColorMatrix values="0 0 0 0 .45  0 0 0 0 .33  0 0 0 0 .15  0 0 0 .22 0" />
        </filter>
        <radialGradient id="vg" cx=".5" cy=".5" r=".75">
          <stop offset=".55" stopColor="#0000" />
          <stop offset="1" stopColor="#7a5a2d66" />
        </radialGradient>
      </defs>
      <rect width="100" height="100" fill="#e3cc94" />
      <rect width="100" height="100" filter="url(#pap)" />
      {world ? (
        <>
          <path d="M6 22C14 8 40 6 58 10c18 3 32 12 36 30 3 16-2 34-10 46-10 12-36 12-56 8C16 90 6 70 6 50z" fill="#c7cf8a" stroke="#7a5a2d" strokeWidth=".6" />
          <path d="M44 30C48 44 52 52 64 60S88 62 92 56" fill="none" stroke="#7fb3c6" strokeWidth="2" strokeLinecap="round" />
          <ellipse cx="52" cy="84" rx="12" ry="6" fill="#9ccbd6" stroke="#5a8a9a" strokeWidth=".5" />
        </>
      ) : (
        <>
          <path d={blob} fill="#d9c27a" stroke="#6b4a1f" strokeWidth=".7" />
          {Array.from({ length: 14 }, (_, i) => (
            <circle key={i} cx={14 + r(i) * 72} cy={20 + r(i + 5) * 66} r={1.3 + r(i + 9) * 1.4} fill="#7da05a" opacity=".7" />
          ))}
        </>
      )}
      <rect width="100" height="100" fill="url(#vg)" />
    </svg>
  );
}

/** A picture that can be dragged and zoomed (mouse wheel, double click or two fingers). At zoom 1 it fits the view's
 *  width, or with `cover` fills the whole view (a number: at most that many widths); `focus` (0..1 of the picture) is centred whenever `focusKey` changes.
 *  `children` may be a function of the zoom, to show more detail closer in. */
/** The part of the picture on screen, as fractions of its width and height, and its width in pixels. */
export interface View {
  x0: number;
  x1: number;
  y0: number;
  y1: number;
  px: number;
}

export function PanZoom({
  aspect,
  cover,
  fit,
  focus,
  focusKey,
  children,
}: {
  aspect: number;
  cover?: boolean | number;
  fit?: boolean;
  focus?: { x: number; y: number } | null;
  focusKey?: string;
  children: ReactNode | ((zoom: number, view: View) => ReactNode);
}) {
  const view = useRef<HTMLDivElement>(null);
  const [vw, setVw] = useState(400),
    [vh, setVh] = useState(800);
  const [z, setZ] = useState(1);
  const [t, setT] = useState({ x: 0, y: 0 });
  const drag = useRef<{ pts: Map<number, { x: number; y: number }>; moved: number; pinch?: number }>({ pts: new Map(), moved: 0 });
  /** The focusKey last centred on, and whether the user has moved or zoomed the map since. */
  const placed = useRef<{ key?: string; touched: boolean }>({ touched: false });

  useLayoutEffect(() => {
    const el = view.current;
    if (!el) return;
    setVw(el.clientWidth);
    setVh(el.clientHeight);
    const ro = new ResizeObserver(() => {
      setVw(el.clientWidth);
      setVh(el.clientHeight);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const fill = Math.max(1, vh / (vw * aspect));
  // (`fit`: never taller than the view at zoom 1, for tall pictures in a wide window)
  const base = fit
    ? Math.min(typeof cover === "number" ? cover : 1, (vh * 0.96) / (vw * aspect))
    : cover === true
      ? fill
      : typeof cover === "number"
        ? Math.min(cover, fill)
        : 1;
  const cw = vw * base * z,
    ch = cw * aspect;
  const clamp = (x: number, y: number, w = cw, h = ch) => ({
    x: w <= vw ? (vw - w) / 2 : Math.min(0, Math.max(vw - w, x)),
    y: h <= vh ? (vh - h) / 2 : Math.min(0, Math.max(vh - h, y)),
  });
  // (before paint, so a new picture never shows a frame at the old one's position)
  // Another picture under the same focusKey (Young and Adult Link's maps) keeps the place the user left the map at.
  useLayoutEffect(() => {
    const p = placed.current;
    if (p.key === focusKey && p.touched) {
      setT((o) => clamp(o.x, o.y));
      return;
    }
    if (p.key !== focusKey) p.touched = false;
    p.key = focusKey;
    const f = focus ?? { x: 0.5, y: 0.5 };
    setT(clamp(vw / 2 - f.x * cw, vh / 2 - f.y * ch));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focusKey, vw, vh, aspect]);

  const zoomAt = (nz: number, px: number, py: number) => {
    nz = Math.min(4, Math.max(1, nz));
    placed.current.touched = true;
    const k = nz / z;
    const w = vw * base * nz;
    setZ(nz);
    setT(clamp(px - (px - t.x) * k, py - (py - t.y) * k, w, w * aspect));
  };
  // The controller moves the map, and its triggers zoom about its pointer or else the middle (see padNav.ts).
  useEffect(() => {
    const el = view.current;
    if (!el) return;
    const steer = (e: Event) => {
      const { x, y, zoom, at } = (e as CustomEvent<MapSteer>).detail;
      if (zoom) {
        const p = at ? local({ clientX: at.x, clientY: at.y }) : { x: vw / 2, y: vh / 2 };
        zoomAt(z * (1 + zoom * 0.035), p.x, p.y);
      } else {
        placed.current.touched = true;
        setT((o) => clamp(o.x - x * 12, o.y + y * 12));
      }
    };
    el.addEventListener(PAD_MAP, steer);
    return () => el.removeEventListener(PAD_MAP, steer);
  });
  const local = (e: { clientX: number; clientY: number }) => {
    const r = view.current!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };

  return (
    <div
      ref={view}
      className="pz"
      onWheel={(e) => {
        const p = local(e);
        zoomAt(z * (e.deltaY < 0 ? 1.2 : 1 / 1.2), p.x, p.y);
      }}
      onDoubleClick={(e) => {
        const p = local(e);
        zoomAt(z * 1.6, p.x, p.y);
      }}
      onPointerDown={(e) => {
        drag.current.pts.set(e.pointerId, local(e));
        drag.current.moved = 0;
        drag.current.pinch = undefined;
      }}
      onPointerMove={(e) => {
        const d = drag.current,
          prev = d.pts.get(e.pointerId);
        if (!prev) return;
        const p = local(e);
        if (d.pts.size >= 2) {
          d.pts.set(e.pointerId, p);
          const [a, b] = [...d.pts.values()];
          const dist = Math.hypot(a.x - b.x, a.y - b.y);
          if (d.pinch) zoomAt(z * (dist / d.pinch), (a.x + b.x) / 2, (a.y + b.y) / 2);
          d.pinch = dist;
          d.moved += 10;
          return;
        }
        d.moved += Math.abs(p.x - prev.x) + Math.abs(p.y - prev.y);
        d.pts.set(e.pointerId, p);
        if (d.moved > 4) {
          placed.current.touched = true;
          (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
          setT((o) => clamp(o.x + p.x - prev.x, o.y + p.y - prev.y));
        }
      }}
      onPointerUp={(e) => {
        drag.current.pts.delete(e.pointerId);
      }}
      onPointerCancel={(e) => {
        drag.current.pts.delete(e.pointerId);
      }}
      onClickCapture={(e) => {
        if (e.detail && drag.current.moved > 4) {
          e.stopPropagation();
          e.preventDefault();
        }
      }}
    >
      <div className="pz-in" style={{ width: cw, height: ch, transform: `translate(${t.x}px, ${t.y}px)` }}>
        {typeof children === "function" ? children(z, { x0: -t.x / cw, x1: (vw - t.x) / cw, y0: -t.y / ch, y1: (vh - t.y) / ch, px: cw }) : children}
      </div>
    </div>
  );
}
