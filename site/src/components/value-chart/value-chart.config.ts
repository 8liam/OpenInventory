/** `share` is the part of the account's total value. */
export const SERIES = [
  { id: "total", label: "Total", share: 1 },
  { id: "inventory", label: "Inventory", share: 0.91 },
  { id: "units", label: "Storage units", share: 0.09 },
] as const;

export const RANGES = [
  { days: 7, label: "1W" },
  { days: 30, label: "1M" },
  { days: 90, label: "3M" },
  { days: 150, label: "All time" },
] as const;

export const START = { series: SERIES[0], range: RANGES[3] } as const;

export const VALUE_CHART = {
  seriesLabel: "Series",
  rangeLabel: "Range",
  chartLabel: "Value history of the sample account",
  /** Past this part of the width the readout sits left of the pointer. */
  flipFrom: 0.75,
  readoutGap: 10,
} as const;
