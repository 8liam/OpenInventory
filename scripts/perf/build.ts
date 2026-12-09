/** Bundles `<root>` into a runnable Electron app dir whose server uses the fake Steam gateway. */
import { build, type BuildOptions, type Plugin } from "esbuild";
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { OUT_DIR } from "./perf.config.ts";

const here = (file: string) => fileURLToPath(new URL(file, import.meta.url));

const fakeSteam: Plugin = {
  name: "fake-steam",
  setup(builder) {
    builder.onResolve({ filter: /steam\.real\.ts$/ }, () => ({ path: here("fake-gateway.ts") }));
    builder.onResolve({ filter: /accounts\.bootstrap\.ts$/ }, () => ({
      path: here("fake-bootstrap.ts"),
    }));
  },
};

export async function buildBenchApp(root: string): Promise<string> {
  const appDir = join(root, OUT_DIR, "app");
  const out = join(appDir, "electron-dist");
  await rm(appDir, { recursive: true, force: true });
  await mkdir(out, { recursive: true });
  const shared = {
    bundle: true,
    packages: "external",
    platform: "node",
    format: "esm",
    target: "node24",
    logLevel: "warning",
    absWorkingDir: root,
  } satisfies BuildOptions;
  await build({
    ...shared,
    entryPoints: ["server/index.ts"],
    outfile: join(out, "server.mjs"),
    plugins: [fakeSteam],
  });
  await build({
    ...shared,
    entryPoints: ["electron/main.ts"],
    outfile: join(out, "main.mjs"),
    external: ["electron"],
  });
  await cp(join(root, "dist"), join(appDir, "dist"), { recursive: true });
  await writeFile(
    join(appDir, "package.json"),
    JSON.stringify({ name: "openinventory-bench", type: "module", main: "electron-dist/main.mjs" }),
  );
  return appDir;
}
