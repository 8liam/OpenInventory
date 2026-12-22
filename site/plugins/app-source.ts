import { fileURLToPath } from "node:url";
import path from "node:path";
import type { Plugin } from "vite";
import { APP_PATCHES, APP_SRC_DIR, HEADING_SHIFT } from "./app-source.config";

const SITE_ROOT = fileURLToPath(new URL("..", import.meta.url));
const APP_SRC = path.resolve(SITE_ROOT, APP_SRC_DIR);
const APP_COMPONENTS = path.join(APP_SRC, "components") + path.sep;
const PATCHES = new Map(APP_PATCHES.map((patch) => [path.join(APP_SRC, patch.file), patch]));
const HEADING_OPEN = /<h([123])(\s|>)/g;
const HEADING_CLOSE = /<\/h([123])>/g;

function isAppFile(id: string): boolean {
  return id.startsWith(APP_SRC + path.sep);
}

/**
 * Applies the landing-only patches in `app-source.config.ts` to the copied app UI at transform
 * time. The build fails loudly if a patch no longer matches the copy.
 */
export function appSource(): Plugin {
  return {
    name: "openinventory-app-source",
    enforce: "pre",
    transform(code, rawId) {
      const id = rawId.split("?")[0] ?? rawId;
      if (!isAppFile(id)) return null;
      let out = code;
      const patch = PATCHES.get(id);
      for (const { from, to } of patch?.replacements ?? []) {
        if (!out.includes(from)) {
          this.error(
            `app patch no longer matches ${patch?.file}: ${JSON.stringify(from.slice(0, 70))}. Update site/plugins/app-source.config.ts.`,
          );
        }
        out = out.replaceAll(from, to);
      }
      if (id.startsWith(APP_COMPONENTS) && id.endsWith(".tsx")) {
        out = out
          .replace(
            HEADING_OPEN,
            (_, level: string, tail: string) => `<h${HEADING_SHIFT[level]}${tail}`,
          )
          .replace(HEADING_CLOSE, (_, level: string) => `</h${HEADING_SHIFT[level]}>`);
      }
      return out === code ? null : { code: out, map: null };
    },
  };
}
