import { UNIT_DOTS } from "./app-unit.config";

/** Custom properties for the dots: the full rows, and the dots in the row after them. */
export const dotRows = (count: number): { full: number; rest: number } => ({
  full: Math.floor(count / UNIT_DOTS.perRow),
  rest: count % UNIT_DOTS.perRow,
});
