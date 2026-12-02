/** A little drawing of a folder's contents, showing which one to pick and what should be inside it. */

export type GuideLine = {
  depth: number;
  name: string;
  file?: boolean;
  /** This is the folder to choose. */
  pick?: boolean;
  note?: string;
};

export function FolderGuide({ title, lines, foot }: { title: string; lines: GuideLine[]; foot: string }) {
  return (
    <figure className="folder-guide">
      <figcaption>{title}</figcaption>
      <ul>
        {lines.map((l) => (
          <li key={`${l.depth}-${l.name}`} className={l.pick ? "pick" : ""} style={{ paddingLeft: `${0.4 + l.depth * 1.3}em` }}>
            <i className={l.file ? "file" : "dir"} aria-hidden />
            <span className="name">{l.name}</span>
            {l.pick && <b>Pick this one</b>}
            {l.note && <small>{l.note}</small>}
          </li>
        ))}
      </ul>
      <p>{foot}</p>
    </figure>
  );
}
