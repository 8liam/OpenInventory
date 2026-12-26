import { PLATFORMS, RELEASE_API, RELEASE_API_HEADERS } from "./download.config";
import type { ReleaseFiles } from "./download.types";

interface ReleaseAsset {
  name: string;
  browser_download_url: string;
}

const isAsset = (value: unknown): value is ReleaseAsset =>
  typeof value === "object" &&
  value !== null &&
  "name" in value &&
  typeof value.name === "string" &&
  "browser_download_url" in value &&
  typeof value.browser_download_url === "string";

/** Picks each platform's file out of GitHub's answer. */
export function releaseFiles(payload: unknown): ReleaseFiles {
  if (typeof payload !== "object" || payload === null || !("assets" in payload)) return {};
  const assets = Array.isArray(payload.assets) ? payload.assets.filter(isAsset) : [];
  const files: ReleaseFiles = {};
  for (const { id, asset } of PLATFORMS) {
    const file = assets.find(({ name }) => asset.test(name));
    if (file) files[id] = file.browser_download_url;
  }
  return files;
}

/** Never throws: without an answer the buttons keep pointing at the releases page. */
export async function fetchReleaseFiles(): Promise<ReleaseFiles> {
  try {
    const response = await fetch(RELEASE_API, { headers: RELEASE_API_HEADERS });
    if (!response.ok) throw new Error(`GitHub responded ${response.status}`);
    return releaseFiles(await response.json());
  } catch (error) {
    console.warn("[download] release lookup failed:", error);
    return {};
  }
}
