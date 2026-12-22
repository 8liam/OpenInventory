import { ArrowLeftRight, Inbox, Star } from "lucide-react";
import { Button } from "~/components/button/button.component";
import { ChipRow } from "~/components/chip-row/chip-row.component";
import { Chip } from "~/components/chip/chip.component";
import { DangerDialog } from "~/components/danger-dialog/danger-dialog.component";
import { EmptyState } from "~/components/empty-state/empty-state.component";
import { FilteredEmpty } from "~/components/filtered-empty/filtered-empty.component";
import { LoadError } from "~/components/load-error/load-error.component";
import { Logo } from "~/components/logo/logo.component";
import { Metric } from "~/components/metric/metric.component";
import { MetricSkeleton } from "~/components/metric/metric.skeleton";
import { PageHeader } from "~/components/page-header/page-header.component";
import { Panel } from "~/components/panel/panel.component";
import { Pill } from "~/components/pill/pill.component";
import { Reveal } from "~/components/reveal/reveal.component";
import { SegmentedControl } from "~/components/segmented-control/segmented-control.component";
import { SettingsRow } from "~/components/settings-row/settings-row.component";
import { SettingsSection } from "~/components/settings-section/settings-section.component";
import { Skeleton } from "~/components/skeleton/skeleton.component";
import type { GoldenCases } from "./cases.types";

const noop = () => {};
const DIALOG = {
  title: "Remove thing?",
  warning: "This cannot be undone.",
  effects: ["First effect", "Second effect"],
  acknowledgement: "I understand",
  confirmLabel: "Remove",
  workingLabel: "Removing",
  cancelLabel: "Back",
  onConfirm: async () => {},
  onClose: noop,
} as const;
const OPTIONS = [
  { id: "a", label: "Alpha" },
  { id: "b", label: "Bravo" },
  { id: "c", label: "Charlie" },
] as const;

export const PRIMITIVE_CASES: GoldenCases = {
  "button secondary": { ui: <Button>Save</Button> },
  "button primary small": {
    ui: (
      <Button variant="primary" small className="mt-2" aria-label="Save it" title="Save">
        <Star size={12} />
        Save
      </Button>
    ),
  },
  "button destructive disabled submit": {
    ui: (
      <Button variant="destructive" type="submit" disabled>
        Go
      </Button>
    ),
  },
  "button ghost": { ui: <Button variant="ghost">Go</Button> },
  "button destructive outline": { ui: <Button variant="destructiveOutline">Go</Button> },
  "chip plain": {
    ui: (
      <Chip icon={Star} title="More info" tone="accent" className="max-w-20">
        Fav
      </Chip>
    ),
  },
  "chip clickable": {
    ui: (
      <Chip ariaLabel="Open note" tone="success" onClick={noop}>
        Note
      </Chip>
    ),
  },
  "chip removable": {
    ui: (
      <Chip tone="warning" onRemove={noop} removeLabel="Remove tag" removing>
        Tag
      </Chip>
    ),
  },
  "chip row": {
    ui: (
      <ChipRow className="mt-4">
        <span>one</span>
      </ChipRow>
    ),
  },
  "pill idle": {
    ui: (
      <Pill active={false} disabled onClick={noop}>
        Rifles
      </Pill>
    ),
  },
  "pill active": {
    ui: (
      <Pill active onClick={noop}>
        Rifles
      </Pill>
    ),
  },
  "segmented control": {
    ui: <SegmentedControl ariaLabel="Mode" value="b" options={OPTIONS} onChange={noop} />,
  },
  "panel titled": {
    ui: (
      <Panel title="History" action={<button type="button">More</button>} className="lg:col-span-3">
        body
      </Panel>
    ),
  },
  "panel plain": { ui: <Panel>body</Panel> },
  skeleton: { ui: <Skeleton className="h-4 rounded-sm" style={{ width: 40 }} /> },
  "empty state": { ui: <EmptyState icon={Inbox} title="Nothing here" body="Try later" /> },
  "filtered empty": {
    ui: <FilteredEmpty title="No match" body="Hidden" actionLabel="Clear" onAction={noop} />,
  },
  "load error": { ui: <LoadError message="Server down" onRetry={noop} /> },
  "load error retrying": {
    ui: <LoadError title="Items failed" message="Server down" retrying onRetry={noop} />,
  },
  logo: { ui: <Logo compactBelow360 className="px-2" /> },
  metric: { ui: <Metric label="Total" value="$10" detail="+5%" tone="positive" /> },
  "metric bare": { ui: <Metric label="Total" value="$10" /> },
  "metric skeleton": { ui: <MetricSkeleton label="Total" /> },
  "page header": {
    ui: (
      <PageHeader title="Items" description="All of them" account="Alpha">
        <button type="button">Export</button>
      </PageHeader>
    ),
  },
  "page header bare": { ui: <PageHeader title="Items" /> },
  "settings row": {
    ui: (
      <SettingsRow label="Currency" labelId="cur" description="Pick one" detail={<p>extra</p>}>
        <button type="button">Control</button>
      </SettingsRow>
    ),
  },
  "settings row stacked": {
    ui: (
      <SettingsRow label="Only label" stacked>
        <i>x</i>
      </SettingsRow>
    ),
  },
  "settings section": {
    ui: (
      <SettingsSection title="Pricing" description="How" action={<b>Add</b>}>
        <p>row</p>
      </SettingsSection>
    ),
  },
  "settings section plain": {
    ui: (
      <SettingsSection title="Cards" plain>
        <p>cards here</p>
      </SettingsSection>
    ),
  },
  "reveal open": { ui: <Reveal open>hello</Reveal> },
  "reveal closed": { ui: <Reveal open={false}>hello</Reveal> },
  "danger dialog open": { ui: <DangerDialog open {...DIALOG} /> },
  "danger dialog closed": { ui: <DangerDialog open={false} {...DIALOG} /> },
  "danger dialog acknowledged": {
    ui: <DangerDialog open {...DIALOG} />,
    act: async (user, container) => {
      const box = container.querySelector("input");
      if (box) await user.click(box);
    },
  },
  "icon with a class": { ui: <ArrowLeftRight size={16} strokeWidth={1.75} className="shrink-0" /> },
};
