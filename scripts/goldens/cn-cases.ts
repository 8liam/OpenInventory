/**
 * Records what `cn` does with the classes this app uses, and with a sample of every class group
 * tailwind-merge knows, so a class nobody uses yet still resolves the same way.
 *
 * Class lists repeat a lot, so rows point into `classes` by index. An `output` of null means every
 * class survived in order.
 */
import { fileURLToPath } from "node:url";
import { getDefaultConfig } from "tailwind-merge";
import { createClassGroupUtils } from "tailwind-merge/unstable-do-not-import";
import { cn } from "../../src/utils/cn.ts";
import { classesByFolder, overrideClasses } from "./class-strings.ts";
import { seededRandom } from "./random.ts";

const COMPONENTS = fileURLToPath(new URL("../../src/components/", import.meta.url));
const ROUTES = fileURLToPath(new URL("../../src/routes/", import.meta.url));
const SEED = 4_242;
const TRIPLE_COUNT = 4000;

/** Values that between them satisfy or miss every validator in tailwind-merge. */
const SAMPLE_VALUES = [
  "4",
  "2.5",
  "1/2",
  "50%",
  "md",
  "3xl",
  "accent-ink",
  "[10px]",
  "[0.9]",
  "[600]",
  "[length:var(--x)]",
  "[color:var(--x)]",
  "[number:var(--x)]",
  "[position:var(--x)]",
  "[url(/a.png)]",
  "[0_1px_2px_#000]",
  "[family-name:Inter]",
  "[rgb(1_2_3)]",
  "[oklch(50%_0.1_20)]",
  "[color-mix(in_srgb,red_40%,blue)]",
  "[inset_0_-.5rem_#000]",
  "[repeating-linear-gradient(red,blue)]",
  "[xcalc(1)]",
  "[0]",
  "[-0x1f]",
  "1.5xl",
  "0b12",
  "[calc(100%-1rem)]",
  "(--x)",
  "(length:--x)",
  "(image:--x)",
  "(size:--x)",
  "(position:--x)",
  "(weight:--x)",
  "(family-name:--x)",
] as const;

/** Modifiers, important marks, postfixes and spacing, which the plain sweeps do not reach. */
const SPECIAL_CASES: readonly (readonly (string | null | false)[])[] = [
  [],
  [null],
  [false, "p-2", null, "p-3"],
  ["", "  p-2   p-2 ", "\n\tp-4\n"],
  ["unknown unknown p-1 unknown"],
  ["hover:focus:p-1", "focus:hover:p-2"],
  ["hover:[&>a]:focus:p-1", "[&>a]:hover:focus:p-2"],
  ["*:hover:p-1", "hover:*:p-2"],
  ["before:hover:p-1", "hover:before:p-2", "before:hover:p-3"],
  ["p-1!", "!p-2", "p-3"],
  ["!px-1", "p-2!", "px-3"],
  ["hover:p-1!", "hover:!p-2"],
  ["text-sm/6", "leading-4"],
  ["leading-4", "text-sm/6"],
  ["leading-4", "text-sm"],
  ["text-sm/[1.2]", "text-lg"],
  ["bg-foreground/[0.07]", "bg-card"],
  ["bg-red-500/50", "bg-(--chart-1)"],
  ["w-1/2", "w-full"],
  ["w-full", "w-1/2"],
  ["-mt-2", "mt-4"],
  ["mt-4", "-mt-2"],
  ["-inset-1", "top-2"],
  ["top-2", "-inset-1"],
  ["[mask-image:none]", "[mask-image:url(a:b)]"],
  ["[mask-image:none]", "[color:red]"],
  ["hover:[color:red]", "[color:red]", "[color:blue]"],
  ["[--x:1px]", "[--x:2px]"],
  ["[&>a]:p-1", "[&>a]:p-2"],
  ["group/item", "group/row"],
  ["@container/storage", "@container"],
  ["@container", "@container/storage"],
  ["@container-size/storage", "@container-normal"],
  ["@container/a", "@container/b"],
  ["line-clamp-2 block overflow-hidden", "line-clamp-1"],
  ["line-clamp-1", "block overflow-hidden"],
  ["touch-pan-x touch-pan-left touch-pinch-zoom", "touch-none"],
  ["tabular-nums lining-nums", "normal-nums"],
  ["normal-nums", "tabular-nums"],
  ["size-4", "w-2 h-2"],
  ["w-2 h-2", "size-4"],
  ["data-[a=b:c]:p-1", "data-[a=b:c]:p-2"],
  ["supports-(--x:y):p-1", "supports-(--x:y):p-2"],
  ["p-", "-", "p-1-", "--p-1", "[]", "[a]", "[:a]", "!", "a:", ":p-1"],
  ["p-1", "p-0x10", "p-1e3", "p-Infinity", "p-abc"],
  ["figure", "font-display", "font-mono", "font-medium"],
  ["border-control", "border-2", "border-dashed", "border-x-accent-edge"],
  ["text-[13px]", "text-muted-foreground", "text-xs", "text-accent-ink"],
  ["shadow-[inset_2px_0_0_var(--accent-ink)]", "shadow-accent", "shadow-none"],
  ["bg-[url(x)]", "bg-[length:10px]", "bg-[#fff]", "bg-center", "bg-[position:var(--p)]"],
];

function tokensOf(classes: string): string[] {
  return classes.split(/\s+/).filter(Boolean);
}

/** `output`, or null when it is every class of `list` in order. */
function changed(list: readonly string[], output: string): string | null {
  return output === list.join(" ") ? null : output;
}

/** Every class a group definition can spell, with sample values standing in for validators. */
function spell(definition: unknown, prefix: string): string[] {
  if (typeof definition === "string") {
    return [definition === "" ? prefix : [prefix, definition].filter(Boolean).join("-")];
  }
  if (typeof definition === "function") {
    return SAMPLE_VALUES.map((value) => [prefix, value].filter(Boolean).join("-"));
  }
  if (typeof definition !== "object" || definition === null) return [];
  return Object.entries(definition).flatMap(([key, group]: [string, unknown]) =>
    Array.isArray(group)
      ? group.flatMap((item: unknown) => spell(item, [prefix, key].filter(Boolean).join("-")))
      : [],
  );
}

function everyGroup(): string[][] {
  return Object.values(getDefaultConfig().classGroups).map((group) => [
    ...new Set(group.flatMap((definition) => spell(definition, ""))),
  ]);
}

/** For each class: which of `probes`, all placed before it, it removes. */
function removals(classes: readonly string[], probes: readonly string[]) {
  return classes.map((last) => [
    last,
    probes.flatMap((first, index) => (cn(first, last) === last ? [index] : [])),
  ]);
}

export function cnGolden() {
  const folders = [...classesByFolder(COMPONENTS), ...classesByFolder(ROUTES)];
  const overrides = overrideClasses(COMPONENTS);
  const classes = [...new Set([...folders.flatMap((folder) => folder.classes), ...overrides])];
  const indexOf = new Map(classes.map((value, index) => [value, index]));
  const row = (parts: readonly string[]) => [
    parts.map((part) => indexOf.get(part) ?? -1),
    changed(parts.flatMap(tokensOf), cn(...parts)),
  ];

  const random = seededRandom(SEED);
  const pick = (from: readonly string[]) => from[Math.floor(random() * from.length)] ?? "";
  const triples = Array.from({ length: TRIPLE_COUNT }, () => {
    const folder = folders[Math.floor(random() * folders.length)]?.classes ?? [];
    return row([pick(folder), pick(folder), pick(overrides)]);
  });

  const appTokens = [...new Set(classes.flatMap(tokensOf))];
  const groups = everyGroup();
  const probes = groups.map((group) => group[0] ?? "");
  const { getClassGroupId } = createClassGroupUtils(getDefaultConfig());
  return {
    classes,
    single: classes.map((value) => row([value])),
    pairs: folders.flatMap((folder) =>
      folder.classes.flatMap((base) => folder.classes.map((other) => row([base, other]))),
    ),
    triples,
    special: SPECIAL_CASES.map((inputs) => [inputs, cn(...inputs)]),
    appTokens,
    appRemovals: removals(appTokens, appTokens),
    probes,
    probeRemovals: removals(probes, probes),
    samples: [...new Set(groups.flat())].map((sample) => [sample, getClassGroupId(sample) ?? null]),
  };
}
