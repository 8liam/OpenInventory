import { METRICS, type MetricId } from "./perf.config.ts";

export function percentile(values: readonly number[], p: number): number {
  const sorted = [...values].sort((a, b) => a - b);
  return (
    sorted[Math.min(sorted.length - 1, Math.ceil((p / 100) * sorted.length) - 1)] ?? Number.NaN
  );
}

export const median = (values: readonly number[]) => percentile(values, 50);

/** Weighted performance points (max 70) for a set of measurements. */
export function performanceScore(values: Readonly<Record<MetricId, number>>): number {
  let total = 0;
  for (const [id, metric] of Object.entries(METRICS) as [MetricId, (typeof METRICS)[MetricId]][]) {
    const share = (metric.poor - values[id]) / (metric.poor - metric.good);
    total += metric.weight * Math.min(1, Math.max(0, share));
  }
  return total;
}
