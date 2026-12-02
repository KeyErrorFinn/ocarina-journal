import { buttonName, buttonsIn, comboName, type Kind } from "../controller";

/** A drawing of one button, made from CSS: round face buttons, pill-shaped shoulders and triggers, ringed sticks. */
export function Glyph({ bit, kind, lit }: { bit: number; kind: Kind; lit?: boolean }) {
  const name = buttonName(bit, kind);
  const [shape, text] =
    bit >= 0x1000 && bit <= 0x8000
      ? ["face", name]
      : bit === 0x0040 || bit === 0x0080
        ? ["stick", bit === 0x0040 ? "L" : "R"]
        : bit <= 0x0008
          ? ["dpad", ["▲", "▼", "", "◀", "", "", "", "▶"][bit - 1]]
          : bit === 0x0020
            ? ["round", kind === "nintendo" ? "−" : "⧉"]
            : bit === 0x0010
              ? ["round", kind === "nintendo" ? "+" : "≡"]
              : bit === 0x0400
                ? ["round", "⌂"]
                : bit === 0x0800
                  ? ["round", "◉"]
                  : ["pill", name];
  return (
    <span className={`glyph g-${shape} ${lit ? "lit" : ""}`} title={name} aria-hidden>
      {text}
    </span>
  );
}

/** Buttons held together, as drawings with a plus between them. */
export function Combo({ mask, kind }: { mask: number; kind: Kind }) {
  return (
    <span className="combo" role="img" aria-label={comboName(mask, kind)}>
      {buttonsIn(mask).map((bit, i) => (
        <span key={bit}>
          {i > 0 && <i>+</i>}
          <Glyph bit={bit} kind={kind} />
        </span>
      ))}
    </span>
  );
}
