import { readFileSync } from "node:fs";

/** One file of `data/`, the responses both this recorder and the Rust tests feed to components. */
export function readData<T>(name: string): T {
  return JSON.parse(readFileSync(new URL(`./data/${name}.json`, import.meta.url), "utf8")) as T;
}
