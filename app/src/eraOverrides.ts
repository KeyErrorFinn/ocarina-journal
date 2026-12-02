import { ERAS } from "./data/eras";
import type { ReportFile } from "./report";

/** A report whose entries named in data/eras.ts get the age written there, which was confirmed in play and so wins over
 *  what the game's placement files say. */
export function withEras(file: ReportFile): ReportFile {
  return {
    ...file,
    report: {
      ...file.report,
      categories: file.report.categories.map((c) => ({
        ...c,
        entries: c.entries.map((e) => (ERAS[e.id] ? { ...e, eras: ERAS[e.id] } : e)),
      })),
    },
  };
}
