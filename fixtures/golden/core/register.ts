import { readFileSync } from "node:fs";
import { register, registerHooks } from "node:module";
import { fileURLToPath } from "node:url";

// Same module hooks as the test suite (`~/` alias, extensionless imports) without its DOM.
register("../../../test/setup/loader.ts", import.meta.url);

// The site's mocks import JSON the way Vite allows, with no import attribute.
registerHooks({
  load: (url, context, next) =>
    url.endsWith(".json") && url.includes("/site/src/mock/")
      ? {
          format: "module",
          source: `export default ${readFileSync(fileURLToPath(url), "utf8")}`,
          shortCircuit: true,
        }
      : next(url, context),
});
