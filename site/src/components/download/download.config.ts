import type { DownloadSystem } from "./download.types";

export const DOWNLOAD = {
  title: "Download OpenInventory.",
  lede: "The packages are not signed, so your OS will warn you on the first launch.",
  firstLaunch: "First launch",
} as const;

export const SYSTEMS: readonly DownloadSystem[] = [
  {
    id: "macos",
    icon: "apple",
    name: "macOS",
    needs: "13 or newer, Apple silicon or Intel",
    file: ".dmg",
    launchTitle: "On macOS",
    launch: "Launch it once, then allow it in System Settings under Privacy & Security.",
  },
  {
    id: "windows",
    icon: "windows",
    name: "Windows",
    needs: "x64",
    file: ".exe",
    launchTitle: "On Windows",
    launch: "When Windows warns you, click More info, then Run anyway.",
  },
  {
    id: "linux",
    icon: "linux",
    name: "Linux",
    needs: "x64, with a graphics driver for Vulkan",
    file: ".AppImage",
    launchTitle: "On Linux",
    launch: "Mark the AppImage executable with chmod +x, then run it.",
  },
];
