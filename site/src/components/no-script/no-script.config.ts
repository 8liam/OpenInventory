import { linkedPanelCss } from "../../lib/tabs/tabs";
import { APP_TOUR } from "../app-tour/app-tour.config";
import { HERO_TABS } from "../hero/hero.config";

/**
 * Styles for visitors without JavaScript. Tabs become links to their panels, every text is open,
 * and the controls that could not do anything are left out.
 */
export const NO_SCRIPT_CSS = [
  ".needs-script{display:none!important}",
  "[role=tabpanel]{scroll-margin-top:30vh}",
  ".app-tour__list small{max-height:none;margin-top:8px;visibility:visible}",
  linkedPanelCss(
    HERO_TABS.group,
    HERO_TABS.tabs.map(({ view }) => view),
    { open: "background:var(--lime);color:#0b1407", closed: "background:none;color:#cdd6ce" },
  ),
  linkedPanelCss(
    APP_TOUR.group,
    APP_TOUR.parts.map(({ view }) => view),
    { open: "--part:var(--text)", closed: "--part:#a9b4ab" },
  ),
  ".app-tour__list [role=tab] b{color:var(--part)}",
].join("");
