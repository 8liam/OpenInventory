import { LINKS, SECTIONS } from "../../data/site.config";

export const SITE_HEADER = {
  navLabel: "Main",
  sections: [
    { label: "The app", id: SECTIONS.app },
    { label: "Storage units", id: SECTIONS.units },
    { label: "Questions", id: SECTIONS.faq },
  ],
  github: { label: "GitHub", href: LINKS.repo },
  download: "Download",
} as const;
