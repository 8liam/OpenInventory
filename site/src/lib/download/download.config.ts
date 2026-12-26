import type { Platform } from "./download.types";

export const RELEASE_API = "https://api.github.com/repos/8liam/OpenInventory/releases/latest";
export const RELEASE_API_HEADERS = { Accept: "application/vnd.github+json" } as const;

export const PLATFORMS: readonly Platform[] = [
  { id: "mac-arm64", system: "macos", asset: /mac-arm64\.dmg$/ },
  { id: "mac-x64", system: "macos", asset: /mac-x64\.dmg$/ },
  { id: "win-x64", system: "windows", asset: /win-x64\.exe$/ },
  { id: "linux-x64", system: "linux", asset: /linux-x86_64\.AppImage$/ },
];

/** Pattern the WebGL renderer string matches on Apple silicon. */
export const APPLE_SILICON_RENDERER = /apple (m\d|gpu)/i;

/** The lookup starts when the download section is this close to the screen. */
export const LOOKUP_MARGIN = "600px";
