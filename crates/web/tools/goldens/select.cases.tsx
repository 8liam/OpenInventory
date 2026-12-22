import { ArrowLeftRight } from "lucide-react";
import { Select } from "~/components/select/select.component";
import type { SelectOption } from "~/components/select/select.types";
import type { GoldenCase, GoldenCases } from "./cases.types";

const FEW: readonly SelectOption[] = [
  { id: "a", label: "Alpha", detail: "3", leading: <i>*</i> },
  { id: "b", label: "Bravo", hint: "second", triggerLabel: "B", triggerDetail: "…1234" },
  { id: "c", label: "Charlie", disabled: true },
];
const MANY: readonly SelectOption[] = Array.from({ length: 9 }, (_, index) => ({
  id: `id-${index}`,
  label: `Option ${index}`,
}));

const open: NonNullable<GoldenCase["act"]> = async (user, container) => {
  const trigger = container.querySelector("button");
  if (trigger) await user.click(trigger);
};

function pick(options: readonly SelectOption[], value: string) {
  return (
    <Select
      ariaLabel="Pick"
      value={value}
      options={options}
      onChange={() => {}}
      className="w-40"
      describedBy="note"
    />
  );
}

export const SELECT_CASES: GoldenCases = {
  closed: { ui: pick(FEW, "b") },
  "closed with a leading view": { ui: pick(FEW, "a") },
  "nothing chosen": { ui: pick(FEW, "zz") },
  disabled: {
    ui: <Select ariaLabel="Pick" value="a" options={FEW} onChange={() => {}} disabled />,
  },
  "icon trigger": {
    ui: (
      <Select
        ariaLabel="Switch"
        value="a"
        options={FEW}
        onChange={() => {}}
        iconTrigger={ArrowLeftRight}
      />
    ),
  },
  "open list": { ui: pick(FEW, "b"), act: open },
  "open with search": { ui: pick(MANY, "id-2"), act: open },
  "search with one hit": {
    ui: pick(MANY, "id-2"),
    act: async (user, container) => {
      await open(user, container);
      await user.keyboard("option 7");
    },
  },
  "search with no hits": {
    ui: pick(MANY, "id-2"),
    act: async (user, container) => {
      await open(user, container);
      await user.keyboard("zzz");
    },
  },
};
