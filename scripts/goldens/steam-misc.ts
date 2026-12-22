import { createRequire } from "node:module";
import QRCode from "qrcode";
import { QR_TEXTS } from "./steam.config.ts";

const require = createRequire(import.meta.url);

/** The module matrix (rows of 0 and 1) and the SVG text the server sends for each input. */
export function recordQrCodes(): Promise<unknown[]> {
  return Promise.all(
    QR_TEXTS.map(async (text) => {
      const { size, data } = QRCode.create(text).modules;
      const cells = Array.from(data, Number).join("");
      const rows = Array.from({ length: size }, (_, row) =>
        cells.slice(row * size, (row + 1) * size),
      );
      return { text, rows, svg: await QRCode.toString(text, { type: "svg", margin: 1 }) };
    }),
  );
}

/** EResult names by number, from the enum steam-user builds its error messages with. */
export function recordEresults(): Record<string, string> {
  const names = require("steam-user/enums/EResult.js") as Record<string, string | number>;
  return Object.fromEntries(
    Object.entries(names).filter(
      (entry): entry is [string, string] => typeof entry[1] === "string",
    ),
  );
}
