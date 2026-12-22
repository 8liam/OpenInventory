/**
 * Records what steam-session, steam-user, globaloffensive and qrcode produce, for the Rust port in
 * crates/steam to match. Nothing connects to Steam: the sockets are stubs that keep the frames.
 *
 *   node scripts/goldens/record-steam.ts
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { recordItems } from "./steam-items.ts";
import { recordFrames } from "./steam-frames.ts";
import { recordEresults, recordQrCodes, recordQrHashes } from "./steam-misc.ts";

const OUTPUT = new URL("../../fixtures/golden/steam/", import.meta.url);

function save(name: string, value: unknown): void {
  writeFileSync(new URL(name, OUTPUT), `${JSON.stringify(value, null, 2)}\n`);
}

mkdirSync(OUTPUT, { recursive: true });
save("items.json", recordItems());
save("qr.json", await recordQrCodes());
save("qr-hashes.json", await recordQrHashes());
save("eresults.json", recordEresults());
save("frames.json", await recordFrames());
// The stubbed clients leave timers running.
process.exit(0);
