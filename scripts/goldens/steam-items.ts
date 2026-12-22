import { EventEmitter } from "node:events";
import { createRequire } from "node:module";
import { ITEM_SAMPLES } from "./steam.config.ts";
import type { ProtoSchema } from "./steam.types.ts";

const require = createRequire(import.meta.url);
const GlobalOffensive = require("globaloffensive") as new (steam: unknown) => EventEmitter & {
  inventory: unknown[];
};
const protos = require("globaloffensive/protobufs/generated/_load.js") as ProtoSchema;

const CS2 = 730;
const GC = { create: 21, welcome: 4004 } as const;
const ITEM_TYPE = 1;

/** Just enough of steam-user for globaloffensive to accept it and listen to GC messages. */
class FakeSteam extends EventEmitter {
  readonly packageName = "steam-user";
  readonly packageVersion = "5.3.0";
}

export function encode(type: string, message: object): Buffer {
  const proto = protos[type];
  if (!proto) throw new Error(`Unknown message ${type}`);
  return Buffer.from(proto.encode(message).finish());
}

/** Each sample's protobuf bytes, and the JSON text the Node app would store for it. */
export function recordItems(): unknown[] {
  return ITEM_SAMPLES.map(({ name, item }) => {
    const steam = new FakeSteam();
    const gc = new GlobalOffensive(steam);
    steam.emit("receivedFromGC", CS2, GC.welcome, encode("CMsgClientWelcome", {}));
    const bytes = encode("CSOEconItem", item);
    steam.emit(
      "receivedFromGC",
      CS2,
      GC.create,
      encode("CMsgSOSingleObject", { type_id: ITEM_TYPE, object_data: bytes }),
    );
    return { name, hex: bytes.toString("hex"), json: JSON.stringify(gc.inventory[0]) };
  });
}
