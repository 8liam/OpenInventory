export interface HistoryPoint {
  time: number;
  value: number;
  /** Position in the chart's own units, see `CHART`. */
  x: number;
  y: number;
}

export interface HistoryChart {
  points: HistoryPoint[];
  line: string;
  area: string;
  /** From the top of the scale to the bottom. */
  ticks: string[];
  dates: string[];
}
