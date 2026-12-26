import type { StorageUnit } from "../../data/sample/sample.types";

export interface MoveRow {
  row: HTMLElement;
  box: HTMLInputElement;
  thumb: HTMLElement;
  price: number;
  moved: boolean;
}

export interface MoveTarget {
  button: HTMLButtonElement;
  thumbs: HTMLElement;
  /** What the unit held at the start. */
  start: StorageUnit;
  count: number;
  value: number;
}
