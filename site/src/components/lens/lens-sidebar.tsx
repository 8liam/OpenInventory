import {
  ArrowLeftRight,
  Boxes,
  Eye,
  Laptop,
  LayoutDashboard,
  Package,
  PackageOpen,
  Settings,
} from "lucide-react";
import type { ComponentType } from "react";
import { APP_SHELL, NAV_ITEMS } from "~/components/app-shell/app-shell.config";
import { Logo } from "~/components/logo/logo.component";
import { COPY } from "~/lib/copy/copy.config";
import { LENS_SIDEBAR_ACCOUNT } from "./lens.config";
import type { LensId } from "./lens.types";

const ICONS: Record<
  (typeof NAV_ITEMS)[number]["icon"],
  ComponentType<{ size?: number; strokeWidth?: number }>
> = {
  dashboard: LayoutDashboard,
  items: Boxes,
  storage: Package,
  cases: PackageOpen,
  terminals: Laptop,
  tradeup: ArrowLeftRight,
  watchlist: Eye,
  settings: Settings,
};

const LENS_IDS: readonly string[] = [
  "dashboard",
  "items",
  "storage",
  "cases",
  "tradeup",
] satisfies readonly LensId[];
const isLensId = (key: string): key is LensId => LENS_IDS.includes(key);

type LensSidebarProps = {
  readonly active: LensId;
  readonly onChoose: (id: LensId) => void;
};

/**
 * The app's sidebar, drawn from its own nav config and classes so the demo reads as the whole
 * window. Always visible: the canvas is desktop-sized even on a phone, so no `md:` prefixes.
 * The tablist above is the accessible control; these mirror it for pointer users.
 */
export function LensSidebar({ active, onChoose }: LensSidebarProps) {
  return (
    <aside className="flex w-56 shrink-0 flex-col border-r" aria-hidden="true">
      <div className="px-4 py-4">
        <Logo />
      </div>
      <nav className={APP_SHELL.sidebarNavClass}>
        {NAV_ITEMS.map(({ key, icon }) => {
          const Icon = ICONS[icon];
          const lens = isLensId(key) ? key : null;
          return (
            <button
              key={key}
              type="button"
              tabIndex={-1}
              disabled={!lens}
              data-status={lens === active ? "active" : undefined}
              className={`${APP_SHELL.sidebarLinkClass} disabled:cursor-default`}
              onClick={() => lens && onChoose(lens)}
            >
              <Icon size={15} strokeWidth={1.75} />
              {COPY.nav[key]}
            </button>
          );
        })}
      </nav>
      <div className="border-t px-3 py-3">
        <p className="flex min-w-0 items-center gap-2 font-semibold">
          <span className="size-2 shrink-0 rounded-full bg-accent" />
          <span className="truncate">{LENS_SIDEBAR_ACCOUNT.name}</span>
        </p>
        <p className="mt-0.5 truncate pl-4 text-xs text-muted-foreground">
          {LENS_SIDEBAR_ACCOUNT.hint}
        </p>
      </div>
    </aside>
  );
}
