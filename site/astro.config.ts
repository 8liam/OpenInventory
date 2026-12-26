import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";
import { SITE } from "./src/data/site.config";

export default defineConfig({
  site: SITE.url,
  integrations: [sitemap({ filter: (page) => !page.includes("/404") })],
  build: { inlineStylesheets: "always" },
  vite: { server: { allowedHosts: [".ts.net"] } },
});
