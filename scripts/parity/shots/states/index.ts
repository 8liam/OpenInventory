import type { ShotState } from "../shots.types.ts";
import { CONDITION_STATES } from "./conditions.ts";
import { INTERACTION_STATES } from "./interactions.ts";
import { ROUTE_STATES } from "./routes.ts";

export const STATES: readonly ShotState[] = [
  ...ROUTE_STATES,
  ...INTERACTION_STATES,
  ...CONDITION_STATES,
];
