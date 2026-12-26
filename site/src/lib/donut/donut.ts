import type { Slice } from "../../data/sample/sample.types";
import { DONUT } from "./donut.config";
import type { Arc } from "./donut.types";

/** Stroke dashes that draw each slice on a circle with a path length of 100. */
export function donutArcs(slices: readonly Slice[]): Arc[] {
  const total = slices.reduce((sum, slice) => sum + slice.value, 0);
  let start = 0;
  return slices.map(({ value, color }) => {
    const share = (value / total) * 100;
    const arc = {
      color,
      dash: `${Math.max(DONUT.smallest, share - DONUT.gap).toFixed(2)} 100`,
      offset: (-start).toFixed(2),
    };
    start += share;
    return arc;
  });
}
