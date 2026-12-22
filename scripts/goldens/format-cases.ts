/** Sweeps `src/utils/format.ts`. Numbers are written as text, so `-0`, `NaN` and every bit survive. */
import { CURRENCIES } from "../../src/lib/settings/settings.config.ts";
import { COMPACT_FRACTION_DIGITS } from "../../src/utils/format.config.ts";
import {
  formatChance,
  formatCompactMoney,
  formatCompactMoneyTicks,
  formatFloat,
  formatFloatExact,
  formatInteger,
  formatMoney,
  formatMoneyParts,
  formatPercent,
  formatPercentPlain,
  formatRelativeTime,
  formatSignedMoney,
} from "../../src/utils/format.ts";
import { seededRandom } from "./random.ts";

const SEED = 20_260;
/** One currency per shape: two digits, none, three, and a code instead of a symbol. */
const SWEEP_CURRENCIES = ["USD", "JPY", "KWD", "CHF"] as const;
/** Zones that cover whole, half and quarter hour offsets on both sides of UTC, some with DST. */
const TIME_ZONES = [
  "UTC",
  "America/New_York",
  "America/St_Johns",
  "Europe/London",
  "Asia/Kolkata",
  "Asia/Kathmandu",
  "Australia/Lord_Howe",
  "Pacific/Kiritimati",
  "Pacific/Pago_Pago",
] as const;

const DAY_MS = 86_400_000;
const NOW = 1_800_000_000_000;

function text(value: number): string {
  return Object.is(value, -0) ? "-0" : String(value);
}

function withNegatives(values: readonly number[]): number[] {
  return [...new Set(values.flatMap((value) => [value, -value]).map(text))].map(Number);
}

/** Decimals that sit on a rounding boundary, where the nearest double is just above or below. */
function halves(): number[] {
  return [1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 1].flatMap((unit) =>
    [0.5, 1.5, 2.5, 4.5, 5.5, 9.5, 99.5, 100.5, 999.5, 1234.5].map((step) =>
      Number((step * unit).toPrecision(12)),
    ),
  );
}

function magnitudes(): number[] {
  return Array.from({ length: 28 }, (_, index) => index - 7).flatMap((exponent) =>
    [1, 1.2, 1.25, 4.9995, 9.4, 9.5, 9.95, 9.99, 9.995, 9.9995].map((lead) =>
      Number(`${lead}e${exponent}`),
    ),
  );
}

function randomValues(count: number): number[] {
  const random = seededRandom(SEED);
  return Array.from({ length: count }, () => {
    const value = random() * 10 ** Math.floor(random() * 12 - 4);
    return random() < 0.5 ? value : Number(value.toFixed(Math.floor(random() * 5)));
  });
}

const SPECIAL = [0, -0, Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY];

const sweep = [
  ...SPECIAL,
  ...withNegatives([
    ...halves(),
    ...magnitudes(),
    ...[1.005, 1.015, 1.025, 1.045, 8.345, 0.285, 1.255, 2.675, 10.235, 1.4995],
    ...[999.94, 999.95, 999_949, 999_950, 999_999, 999_950_000, 999_949_999, 999_950_000_000],
    ...[Number.MAX_SAFE_INTEGER, Number.MIN_VALUE, Number.MAX_VALUE, 2 ** 53, 0.1 + 0.2],
    ...randomValues(600),
  ]),
];

const everyCurrencySample = [
  ...SPECIAL,
  ...withNegatives([0.001, 0.0049, 0.005, 0.05, 0.5, 1, 1.005, 12.345, 999.995, 1234.5, 999_950]),
  48_213.07,
  1_234_567.891,
];

function floatValues(): number[] {
  const random = seededRandom(SEED + 1);
  const view = new DataView(new ArrayBuffer(4));
  const float32 = Array.from({ length: 1500 }, () => {
    view.setUint32(0, Math.floor(random() * 0x3f800000));
    return random() < 0.4 ? view.getFloat32(0) : Math.fround(random());
  });
  const powers = Array.from({ length: 40 }, (_, index) => 2 ** -index);
  const tens = Array.from({ length: 24 }, (_, index) => Number(`1e-${index}`));
  return [
    ...SPECIAL,
    ...float32,
    ...powers,
    ...tens,
    ...tens.map(Math.fround),
    0.07,
    0.15,
    -0.07,
    12.5,
  ];
}

/** One column per formatter, all over the same list of values. */
function columns(
  values: readonly number[],
  formats: Readonly<Record<string, (value: number) => string>>,
) {
  return {
    values: values.map(text),
    formats: Object.fromEntries(
      Object.entries(formats).map(([name, format]) => [name, values.map((value) => format(value))]),
    ),
  };
}

function perCurrency(
  currencies: readonly string[],
  format: (value: number, currency: string) => string,
): Record<string, (value: number) => string> {
  return Object.fromEntries(
    currencies.map((currency) => [currency, (value: number) => format(value, currency)]),
  );
}

function compactByDigits(): Record<string, (value: number) => string> {
  return Object.fromEntries(
    Array.from({ length: COMPACT_FRACTION_DIGITS.max + 1 }, (_, digits) => [
      String(digits),
      (value: number) => formatCompactMoney(value, "USD", digits),
    ]),
  );
}

function moneyParts() {
  return CURRENCIES.flatMap((currency) =>
    everyCurrencySample.map((value) => {
      const { sign, whole, fraction } = formatMoneyParts(value, currency);
      return [currency, text(value), sign, whole, fraction];
    }),
  );
}

function ticks() {
  const lists = [
    [0, 1, 2, 3],
    [1000, 1010, 1020, 1030],
    [1_000_000, 1_000_100, 1_000_200],
    [1_000_000, 1_000_000.001],
    [5, 5],
    [0.01, 0.02, 0.03],
    [-1500, 0, 1500],
    [],
  ];
  return ["USD", "CHF"].flatMap((currency) =>
    lists.map((values) => ({
      currency,
      values: values.map(text),
      labels: formatCompactMoneyTicks(values, currency),
    })),
  );
}

function relativeTimes() {
  const steps = [0, 1, 29_999, 59_999, 60_000, 119_999, 120_000, 3_599_999, 3_600_000, 7_199_999];
  const days = [1, 1.5, 2, 6.99, 30, 365, 999, 1000, 12_345].map((count) => count * DAY_MS);
  return [-DAY_MS, -1, ...steps, DAY_MS - 1, ...days].map((elapsed) => [
    NOW - elapsed,
    NOW,
    formatRelativeTime(NOW - elapsed, NOW),
  ]);
}

/** `format.ts` builds its date formatters once, so each zone needs its own copy of the module. */
async function dates() {
  const random = seededRandom(SEED + 2);
  const edges = [0, -1, 951_782_400_000, 951_868_799_999, 1_709_164_800_000, 4_102_444_800_000];
  const noon = [1_767_225_599_999, 1_767_225_600_000, 1_767_268_800_000, 1_767_265_200_000];
  const past = [-2_208_988_800_000, -11_644_473_600_000, 253_402_300_799_999];
  const timestamps = [
    ...edges,
    ...noon,
    ...past,
    ...Array.from({ length: 250 }, () =>
      Math.floor(random() * 3_000_000_000_000 - 500_000_000_000),
    ),
  ];
  const rows: (readonly [number, number, string, string])[] = [];
  const original = process.env.TZ;
  for (const zone of TIME_ZONES) {
    process.env.TZ = zone;
    const format = (await import(
      `../../src/utils/format.ts?zone=${zone}`
    )) as typeof import("../../src/utils/format.ts");
    for (const timestamp of timestamps) {
      const offset = -new Date(timestamp).getTimezoneOffset();
      // Old local mean time offsets carry seconds, which getTimezoneOffset rounds away.
      if (timestamp < 0 && zone !== "UTC") continue;
      rows.push([
        timestamp,
        offset === 0 ? 0 : offset,
        format.formatDate(timestamp),
        format.formatDateTime(timestamp),
      ]);
    }
  }
  if (original === undefined) delete process.env.TZ;
  else process.env.TZ = original;
  return rows;
}

export async function formatGolden() {
  return {
    money: columns(sweep, perCurrency(SWEEP_CURRENCIES, formatMoney)),
    signed: columns(sweep, perCurrency(SWEEP_CURRENCIES, formatSignedMoney)),
    compact: columns(sweep, perCurrency(SWEEP_CURRENCIES, formatCompactMoney)),
    compactDigits: columns(sweep, compactByDigits()),
    moneyAll: columns(everyCurrencySample, perCurrency(CURRENCIES, formatMoney)),
    signedAll: columns(everyCurrencySample, perCurrency(CURRENCIES, formatSignedMoney)),
    compactAll: columns(everyCurrencySample, perCurrency(CURRENCIES, formatCompactMoney)),
    plain: columns(sweep, {
      percent: formatPercent,
      percentPlain: formatPercentPlain,
      chance: formatChance,
      integer: formatInteger,
      float: formatFloat,
      floatExact: formatFloatExact,
    }),
    floats: columns(floatValues(), { float: formatFloat, floatExact: formatFloatExact }),
    parts: moneyParts(),
    ticks: ticks(),
    relative: relativeTimes(),
    dates: await dates(),
  };
}
