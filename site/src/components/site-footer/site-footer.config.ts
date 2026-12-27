import { LINKS } from "../../data/site.config";

export const SITE_FOOTER = {
  navLabel: "Footer",
  links: [
    { label: "GitHub", href: LINKS.repo },
    { label: "Releases", href: LINKS.releases },
    { label: "Report an issue", href: LINKS.issues },
    { label: "License", href: LINKS.license },
  ],
  legal: "Not affiliated with or endorsed by Valve or Steam. Open source under the MIT license.",
} as const;
