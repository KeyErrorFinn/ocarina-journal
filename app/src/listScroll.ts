import { useCallback, type RefObject } from "react";

/** Attach once the list has content so its scroll offset can be restored before paint. */
export function useListScroll(positions: RefObject<Record<string, number>>, key: string) {
  return useCallback(
    (el: HTMLDivElement | null) => {
      if (!el) return;
      el.scrollTop = positions.current[key] ?? 0;
      return () => {
        positions.current[key] = el.scrollTop;
      };
    },
    [key, positions],
  );
}
