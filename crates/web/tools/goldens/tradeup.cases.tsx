import { RarityPicker } from "~/components/rarity-picker/rarity-picker.component";
import { TradeUpFinderControls } from "~/components/tradeup-finder-controls/tradeup-finder-controls.component";
import { TradeUpFinderResults } from "~/components/tradeup-finder-results/tradeup-finder-results.component";
import { TradeUpInputs } from "~/components/tradeup-inputs/tradeup-inputs.component";
import type { TradeUpInputsProps } from "~/components/tradeup-inputs/tradeup-inputs.types";
import { TradeUpItemTile } from "~/components/tradeup-item-tile/tradeup-item-tile.component";
import { TradeUpOutcomes } from "~/components/tradeup-outcomes/tradeup-outcomes.component";
import { TradeUpSkeleton } from "~/components/tradeup-skeleton/tradeup-skeleton.component";
import { TradeUpSummary } from "~/components/tradeup-summary/tradeup-summary.component";
import type {
  TradeUpFinderResult,
  TradeUpOddsResponse,
  TradeUpOutcome,
} from "~/lib/items/item.types";
import { REMOTE_STATUS, STORAGE_API } from "~/lib/storage/storage.config";
import type { RemoteData } from "~/lib/storage/storage.types";
import { makeItem } from "~test/fixtures";
import { Route } from "~/routes/tradeup";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { BROKEN, NEVER, page, type Replies, served } from "./page";

const noop = () => {};
const RARITIES = [
  { id: "a", label: "Consumer", color: "#999999" },
  { id: "b", label: "Industrial", color: "#5599ff" },
  { id: "c", label: "Mil-spec", color: "#3355ff" },
] as const;

const HOWL: TradeUpOutcome = {
  name: "M4A4 | Howl",
  imageUrl: "https://images.test/howl.png",
  rarityColor: "#eb4b4b",
  probability: 0.75,
  float: 0.1,
  wearName: "Minimal Wear",
  price: 40,
};
const ASIIMOV: TradeUpOutcome = {
  ...HOWL,
  name: "AWP | Asiimov",
  imageUrl: null,
  rarityColor: null,
  probability: 0.0005,
  price: 4.5,
};
const UNPRICED: TradeUpOutcome = { ...HOWL, name: "Karambit", probability: 0.2495, price: null };

type Odds = Extract<TradeUpOddsResponse, { ok: true }>;

function odds(outcomes: readonly TradeUpOutcome[]): Odds {
  return {
    ok: true,
    inputCount: 10,
    selected: 10,
    averageFloat: 0.2,
    inputCost: 20,
    expectedValue: 25.5,
    chanceToProfit: 0.4,
    currency: "USD",
    outcomes: [...outcomes],
  };
}

const REDLINE = makeItem({ id: "a", collections: ["The Phoenix Collection"] });
const FADE = makeItem({
  id: "b",
  name: "Glock-18 | Fade",
  marketHashName: null,
  rarityColor: null,
  rarityName: null,
  wear: null,
  wearName: null,
  price: null,
  locationName: "Unit A",
  collections: ["The Assault Collection"],
});
const STAT_TRAK = makeItem({ id: "c", name: "AWP | Asiimov", isStatTrak: true });

function inputs(overrides: Partial<TradeUpInputsProps> = {}): GoldenCase {
  return {
    ui: (
      <TradeUpInputs
        candidates={[REDLINE, FADE, STAT_TRAK]}
        selectedIds={new Set()}
        inputCount={3}
        currency="USD"
        onToggle={noop}
        onAutoFill={noop}
        onClear={noop}
        {...overrides}
      />
    ),
  };
}

const CONTRACTS: readonly TradeUpFinderResult[] = [
  {
    inputIds: ["a", "a2", "b"],
    inputs: [REDLINE, { ...REDLINE, id: "a2", price: 13 }, FADE],
    inputCost: 25.5,
    expectedValue: 31.88,
    profit: 6.38,
    odds: odds([HOWL, ASIIMOV]),
  },
  {
    inputIds: ["c"],
    inputs: [STAT_TRAK],
    inputCost: 0,
    expectedValue: -1,
    profit: -1,
    odds: { ok: false, reason: "No outcomes" },
  },
];

function results(contracts: readonly TradeUpFinderResult[]): GoldenCase["ui"] {
  const finder = {
    status: REMOTE_STATUS.ready,
    data: { results: [...contracts], currency: "USD", searched: 100 },
  } as const;
  return <TradeUpFinderResults finder={finder} onOpen={noop} />;
}

const FAILED: RemoteData<never> = {
  status: REMOTE_STATUS.error,
  message: "boom",
  retry: noop,
  retrying: false,
};

function tradeUpPage(
  candidates: string,
  finder: string,
  steps?: GoldenCase["act"],
  odds = "odds",
): GoldenCase {
  const replies: Replies = {
    [STORAGE_API.tradeUp]: candidates,
    [STORAGE_API.tradeUpFinder]: finder,
    [STORAGE_API.tradeUpOdds]: odds,
  };
  return served(page(Route, "/tradeup"), replies, steps);
}

const pick: GoldenCase["act"] = async (user, container) => {
  const first = container.querySelector("li input[type=checkbox]");
  if (first) await user.click(first);
};

export const TRADE_UP_CASES: GoldenCases = {
  "rarity picker": {
    ui: <RarityPicker label="Input rarity" options={RARITIES} value="b" onChange={noop} />,
  },
  "rarity picker with an unknown value": {
    ui: <RarityPicker label="Input rarity" options={RARITIES} value="z" onChange={noop} />,
  },
  "finder controls": {
    ui: (
      <TradeUpFinderControls
        statTrak="all"
        onStatTrakChange={noop}
        includeStorage={false}
        onIncludeStorageChange={noop}
      />
    ),
  },
  "tile of an input": {
    ui: <TradeUpItemTile {...HOWL} probability={undefined} currency="USD" count={3} />,
  },
  "tile of a gain": { ui: <TradeUpItemTile {...HOWL} currency="USD" inputCost={20} /> },
  "tile of a loss": { ui: <TradeUpItemTile {...ASIIMOV} currency="EUR" inputCost={20} /> },
  "tile without a price": { ui: <TradeUpItemTile {...UNPRICED} currency="USD" inputCost={20} /> },
  outcomes: {
    ui: <TradeUpOutcomes outcomes={[HOWL, ASIIMOV, UNPRICED]} inputCost={20} currency="USD" />,
  },
  "outcomes empty": { ui: <TradeUpOutcomes outcomes={[]} inputCost={0} currency="USD" /> },
  skeleton: { ui: <TradeUpSkeleton /> },
  summary: {
    ui: (
      <TradeUpSummary
        result={odds([HOWL, ASIIMOV])}
        inputs={[REDLINE, FADE, { ...REDLINE, id: "a2" }]}
      />
    ),
  },
  "summary partly priced": {
    ui: <TradeUpSummary result={odds([HOWL, UNPRICED])} inputs={[STAT_TRAK]} />,
  },
  "inputs without picks": inputs(),
  "inputs with one pick": inputs({ selectedIds: new Set(["a"]) }),
  "inputs full": inputs({ selectedIds: new Set(["a", "b"]), inputCount: 2 }),
  "inputs without candidates": inputs({ candidates: [] }),
  "inputs nothing matches": {
    ...inputs(),
    act: async (user, container) => {
      const search = container.querySelector<HTMLElement>("input[type=search]");
      if (search) await user.type(search, "zz");
    },
  },
  "finder loading": {
    ui: <TradeUpFinderResults finder={{ status: REMOTE_STATUS.loading }} onOpen={noop} />,
  },
  "finder failed": { ui: <TradeUpFinderResults finder={FAILED} onOpen={noop} /> },
  "finder empty": { ui: results([]) },
  "finder results": { ui: results(CONTRACTS) },
  "finder contract open": {
    ui: results(CONTRACTS),
    act: async (user, container) => {
      const toggle = container.querySelector("button");
      if (toggle) await user.click(toggle);
    },
  },
  // The page keeps responses, so a page that has to wait or fail comes before one that loads.
  "page loading": tradeUpPage(NEVER, NEVER),
  "page failed": tradeUpPage(BROKEN, BROKEN),
  "page refused": tradeUpPage("refused", "noContracts"),
  "page full": tradeUpPage("candidates", "contracts"),
  "page with a pick": tradeUpPage("candidates", "contracts", pick),
  "page with refused odds": tradeUpPage("candidates", "contracts", pick, "refused"),
  "page with failed odds": tradeUpPage("candidates", "contracts", pick, BROKEN),
};
