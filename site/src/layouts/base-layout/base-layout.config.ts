import { LINKS, SITE } from "../../data/site.config";

export const LAYOUT = { skip: "Skip to content", mainId: "main" } as const;

/** Later layers win. Said once in the head, because the build may put the component files in any order. */
export const LAYER_ORDER = "@layer base,parts,sections,state;";

/** What search engines read about the app. It describes the app, not the page it is on. */
export const STRUCTURED_DATA = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "SoftwareApplication",
      name: SITE.name,
      applicationCategory: "UtilitiesApplication",
      operatingSystem: "macOS 13 or newer, Windows x64, Linux x64",
      description: SITE.description,
      url: SITE.url,
      image: new URL(SITE.shareImage.path, SITE.url).href,
      downloadUrl: LINKS.latestRelease,
      license: LINKS.license,
      sameAs: [LINKS.repo],
      offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
    },
    { "@type": "WebSite", name: SITE.name, url: SITE.url },
  ],
} as const;
