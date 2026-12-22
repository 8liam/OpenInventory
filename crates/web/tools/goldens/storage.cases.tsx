import type { UserEvent } from "@testing-library/user-event";
import { ItemNoteEditor } from "~/components/item-note-editor/item-note-editor.component";
import { OrganiserPanel } from "~/components/organiser-panel/organiser-panel.component";
import { OrganiserRuleForm } from "~/components/organiser-rule-form/organiser-rule-form.component";
import { PlanPreview } from "~/components/plan-preview/plan-preview.component";
import { TransferBar } from "~/components/transfer-bar/transfer-bar.component";
import type { TransferBarProps } from "~/components/transfer-bar/transfer-bar.types";
import { UnitCard } from "~/components/unit-card/unit-card.component";
import type { UnitCardProps } from "~/components/unit-card/unit-card.types";
import { UnitName } from "~/components/unit-name/unit-name.component";
import { UnitStrip } from "~/components/unit-strip/unit-strip.component";
import { computePlan } from "~/lib/organiser/organiser.plan";
import type { OrganiserRule } from "~/lib/organiser/organiser.types";
import type { ItemView } from "~/lib/items/item.types";
import type { StorageUnit } from "~/lib/storage/storage.types";
import { STEAM_ID_A, STEAM_ID_B } from "~test/fake-api";
import { makeItem } from "~test/fixtures";
import type { GoldenCases } from "./cases.types";

const noop = () => {};
const done = async () => {};

const unit = (id: string, itemCount: number, loaded = true): StorageUnit => ({
  id,
  name: `Unit ${id.toUpperCase()}`,
  itemCount,
  loaded,
});
const UNITS = [unit("a", 10), unit("b", 1000), unit("c", 5)];
const ITEM = makeItem({ id: "1", accountId: STEAM_ID_A });
const IN_UNIT = makeItem({ id: "2", locationId: "a", locationName: "Unit A", note: "keep" });

function card(overrides: Partial<UnitCardProps> = {}) {
  return (
    <UnitCard
      unit={unit("a", 173)}
      items={[
        makeItem({ id: "1", price: 10, imageUrl: "/ten.png" }),
        makeItem({ id: "2", price: null, imageUrl: "/none.png", rarityColor: null }),
        makeItem({ id: "3", price: 50.5, imageUrl: "/fifty.png" }),
        makeItem({ id: "4", price: 99 }),
      ]}
      currency="USD"
      selected={false}
      onSelect={noop}
      onRename={done}
      {...overrides}
    />
  );
}

function bar(selected: readonly ItemView[], overrides: Partial<TransferBarProps> = {}) {
  return <TransferBar selected={selected} units={UNITS} busy={false} onClear={noop} {...overrides} />;
}

async function press(user: UserEvent, container: HTMLElement, name: string): Promise<void> {
  const buttons = Array.from(container.querySelectorAll<HTMLElement>("button, [role=option]"));
  const found = buttons.find(
    (button) => (button.getAttribute("aria-label") ?? button.textContent ?? "").startsWith(name),
  );
  if (!found) throw new Error(`no ${name}`);
  await user.click(found);
}

const rule = (id: string, targetUnitId: string, value: string): OrganiserRule => ({
  id,
  targetUnitId,
  conditions: [
    { kind: "category", value },
    { kind: "name", value: "a" },
  ],
});
const LOOSE = [
  makeItem({ id: "1", category: "Rifle", rarityName: "Covert", collections: ["Dust"] }),
  makeItem({ id: "2", category: "Rifle", locationId: "c", collections: ["Dust", "Ancient"] }),
  makeItem({ id: "3", category: "Knife", locationId: "a" }),
];
const RULES = [rule("r1", "a", "Rifle"), rule("r2", "b", "Knife"), rule("r3", "gone", "Glove")];

function preview(items: readonly ItemView[], rules: readonly OrganiserRule[]) {
  const plan = computePlan({ items, units: UNITS, rules });
  return <PlanPreview plan={plan} rules={rules} unitNames={new Map()} />;
}

function panel(accountId: string, rules: readonly OrganiserRule[], busy = false) {
  window.localStorage.setItem(`openinventory:organiser-rules:${accountId}`, JSON.stringify(rules));
  return (
    <OrganiserPanel
      items={LOOSE}
      itemsReady={!busy}
      units={UNITS}
      accountId={accountId}
      accountName="Alpha"
      busy={busy}
    />
  );
}

export const STORAGE_CASES: GoldenCases = {
  "unit name": { ui: <UnitName name="Unit A" onRename={done} /> },
  "unit name edited": {
    ui: <UnitName name="Unit A" onRename={done} />,
    act: (user, container) => press(user, container, "Rename"),
  },
  "note missing": { ui: <ItemNoteEditor item={ITEM} /> },
  "note there": { ui: <ItemNoteEditor item={IN_UNIT} /> },
  "note edited": {
    ui: <ItemNoteEditor item={IN_UNIT} />,
    act: (user, container) => press(user, container, "Edit note"),
  },
  "unit card": { ui: card() },
  "unit card selected and full": { ui: card({ unit: unit("b", 1000), selected: true }) },
  "unit card nearly full": { ui: card({ unit: unit("b", 951), items: [] }) },
  "unit card loading": { ui: card({ unit: unit("c", 3, false), loading: true }) },
  "unit card not loaded": { ui: card({ unit: unit("c", 0, false), items: [] }) },
  "unit strip": {
    ui: (
      <UnitStrip className="flex gap-2">
        <button type="button">one</button>
      </UnitStrip>
    ),
  },
  "transfer bar": { ui: bar([ITEM], { accountName: "Alpha" }) },
  "transfer bar of two places": { ui: bar([ITEM, IN_UNIT]) },
  "transfer bar of two accounts": {
    ui: bar([ITEM, makeItem({ id: "3", accountId: STEAM_ID_B })]),
  },
  "transfer bar while busy": { ui: bar([ITEM], { busy: true }) },
  "transfer bar with its choices": {
    ui: bar([IN_UNIT]),
    act: (user, container) => press(user, container, "Move to"),
  },
  "transfer bar confirming": {
    ui: bar([IN_UNIT]),
    act: async (user, container) => {
      await press(user, container, "Move to");
      await press(user, container, "Unit C");
      const buttons = Array.from(container.querySelectorAll("button"));
      const move = buttons.find((button) => button.textContent === "Move");
      if (move) await user.click(move);
    },
  },
  "rule form": {
    ui: (
      <OrganiserRuleForm
        units={UNITS}
        suggestions={{ category: ["Knife", "Rifle"], rarity: ["Covert"], collection: [], name: [] }}
        onAdd={noop}
      />
    ),
  },
  "rule form refused": {
    ui: (
      <OrganiserRuleForm
        units={[]}
        suggestions={{ category: [], rarity: [], collection: [], name: [] }}
        onAdd={noop}
      />
    ),
    act: async (user, container) => {
      await press(user, container, "Add condition");
      await press(user, container, "Add rule");
    },
  },
  "plan without rules": { ui: preview(LOOSE, []) },
  "plan with moves": { ui: preview(LOOSE, RULES.slice(0, 1)) },
  "plan with problems": { ui: preview(LOOSE, RULES) },
  "plan without matches": { ui: preview([], RULES.slice(0, 1)) },
  "organiser without rules": { ui: panel("golden-1", []) },
  "organiser ready": { ui: panel("golden-2", RULES.slice(0, 1)) },
  "organiser blocked": { ui: panel("golden-3", RULES) },
  "organiser busy": { ui: panel("golden-4", RULES.slice(0, 1), true) },
};
