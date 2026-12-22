// Records the arithmetic of @tanstack/virtual-core for the options the app uses, for the Rust
// virtual list to be compared with. Run from the repository root, with its node_modules installed:
//   node --import ./test/setup/register.ts crates/web/tools/goldens/virtual-list.ts
import { writeFileSync } from "node:fs";
import { Virtualizer } from "@tanstack/react-virtual";

const OUT = "fixtures/golden/web/virtual-list.json";

type Input = {
  readonly count: number;
  readonly estimate: number;
  readonly gap: number;
  readonly paddingStart: number;
  readonly paddingEnd: number;
  readonly overscan: number;
  /** Sizes measured before the question is asked, as [index, size]. */
  readonly measured: readonly (readonly [number, number])[];
  readonly offset: number;
  readonly outer: number;
};

const TABLE = {
  count: 1000,
  estimate: 40,
  gap: 0,
  paddingStart: 0,
  paddingEnd: 0,
  overscan: 12,
  measured: [],
  offset: 0,
  outer: 600,
} satisfies Input;
const GRID = {
  ...TABLE,
  count: 50,
  estimate: 300,
  gap: 12,
  paddingStart: 16,
  paddingEnd: 16,
  overscan: 3,
  measured: [[0, 280], [1, 333], [4, 310]],
} satisfies Input;

const INPUTS: readonly Input[] = [
  TABLE,
  { ...TABLE, offset: 1 },
  { ...TABLE, offset: 40 },
  { ...TABLE, offset: 9_999.5 },
  { ...TABLE, offset: 39_400 },
  { ...TABLE, offset: 80_000 },
  { ...TABLE, count: 0 },
  { ...TABLE, count: 1 },
  { ...TABLE, count: 3 },
  { ...TABLE, outer: 0 },
  GRID,
  { ...GRID, offset: 15 },
  { ...GRID, offset: 641 },
  { ...GRID, offset: 1_500, outer: 77 },
  { ...GRID, offset: 14_000 },
  { ...GRID, count: 0 },
];

/** A virtualizer over a scroller that never moves: `shifts` collects what it would write. */
function setUp(input: Input) {
  const shifts: number[] = [];
  const element = {
    ownerDocument: { defaultView: { requestAnimationFrame: () => 0, cancelAnimationFrame() {} } },
    scrollHeight: 0,
    clientHeight: input.outer,
  };
  const virtualizer = new Virtualizer<Element, Element>({
    count: input.count,
    getScrollElement: () => element as unknown as Element,
    estimateSize: () => input.estimate,
    gap: input.gap,
    paddingStart: input.paddingStart,
    paddingEnd: input.paddingEnd,
    overscan: input.overscan,
    initialOffset: input.offset,
    observeElementRect: (_, report) => report({ width: 800, height: input.outer }),
    observeElementOffset: () => {},
    scrollToFn: (_offset, { adjustments = 0 }) => void shifts.push(adjustments),
  });
  for (const [index, size] of input.measured) virtualizer.itemSizeCache.set(index, size);
  virtualizer._willUpdate();
  virtualizer.getVirtualItems();
  element.scrollHeight = Math.max(virtualizer.getTotalSize(), input.outer);
  shifts.length = 0;
  return { virtualizer, shifts };
}

function record(input: Input) {
  const { virtualizer } = setUp(input);
  const items = virtualizer.getVirtualItems();
  const targets = [0, 1, 7, input.count - 2, input.count - 1].filter(
    (index, position, all) => index >= 0 && index < input.count && all.indexOf(index) === position,
  );
  return {
    input,
    total: virtualizer.getTotalSize(),
    items: items.map(({ index, start, size }) => [index, start, size]),
    scrollTo: targets.map((index) => [index, virtualizer.getOffsetForIndex(index)?.[0]]),
  };
}

/** How far the scroll position moves when the item at `index` turns out to be `size` tall. */
function recordShift(offset: number, index: number, size: number, backward: boolean) {
  const { virtualizer, shifts } = setUp({ ...GRID, offset });
  virtualizer.scrollDirection = backward ? "backward" : "forward";
  virtualizer.resizeItem(index, size);
  return { offset, index, size, backward, shift: shifts.reduce((sum, shift) => sum + shift, 0) };
}

const shifts = [];
for (const offset of [0, 641, 2_000])
  for (const index of [0, 1, 2, 4, 9])
    for (const backward of [false, true])
      for (const size of [280, 355]) shifts.push(recordShift(offset, index, size, backward));

writeFileSync(OUT, `${JSON.stringify({ layouts: INPUTS.map(record), grid: GRID, shifts }, null, 2)}\n`);
console.log(`${INPUTS.length} layouts, ${shifts.length} shifts`);
process.exit(0);
