import type { Slice } from "../../data/sample/sample.types";

export interface DonutChartProps {
  slices: readonly Slice[];
  label: string;
  value: string;
}
