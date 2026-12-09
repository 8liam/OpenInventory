import { INSPECT_LINK } from "../server/items/inspect-link.config.ts";

export const APP_NAME = "OpenInventory";

export const SERVER_HOST = "127.0.0.1";

/** The server port is saved so the app's origin, and its localStorage, survive relaunches. */
export const SERVER_PORT = {
  fileName: "server-port.json",
  min: 1024,
  max: 65_535,
} as const;

export const WINDOW = {
  width: 1360,
  height: 900,
  minWidth: 960,
  minHeight: 640,
  backgroundColor: "#0b0b0f",
} as const;

/** macOS: content runs under the title bar; traffic lights float over the sidebar. */
export const MAC_WINDOW = {
  titleBarStyle: "hiddenInset",
  trafficLightPosition: { x: 16, y: 14 },
} as const;

/** Hardening for the renderer: it only ever shows the local web app, so it gets no Node and no permissions. */
export const WEB_PREFERENCES = {
  contextIsolation: true,
  nodeIntegration: false,
  sandbox: true,
  webSecurity: true,
  allowRunningInsecureContent: false,
} as const;

/**
 * Permissions the renderer may be granted; everything else is denied. Fullscreen is
 * the only one the app uses (the highlight video's own fullscreen control).
 */
export const ALLOWED_PERMISSIONS: readonly string[] = ["fullscreen"];

/** URL schemes that may be handed to the OS browser. */
export const EXTERNAL_PROTOCOLS: readonly string[] = ["https:", "http:"];

/**
 * The one non-web link that may leave the app: CS2's inspect command. Steam passes the whole tail to
 * the game as launch arguments, so after the exact prefix only the server's uppercase hex is allowed.
 */
export const INSPECT_LINK_RULE = {
  prefix: INSPECT_LINK.urlPrefix,
  payload: /^[0-9A-F]+$/,
} as const;

/** Appended to the user agent so the web app can adapt its chrome (see index.html). */
export const DESKTOP_UA_TOKEN = "OpenInventoryDesktop";

export const SERVER_PROCESS = {
  /** Paths relative to the app root; the package is unpacked (no asar) so these are plain files. */
  entry: ["electron-dist", "server.mjs"],
  webDir: ["dist"],
  dataSubdir: "data",
  startupTimeoutMs: 20_000,
  pollIntervalMs: 10,
  serviceName: "openinventory-server",
} as const;

/** Recovery for a server that dies after startup. */
export const SERVER_RESTART = {
  maxAttempts: 3,
  delayMs: 500,
  /** A server that stayed up this long gets a fresh set of attempts. */
  stableUptimeMs: 60_000,
} as const;

export const SERVER_STRINGS = {
  stopped: "The local server stopped and could not be restarted. OpenInventory will close.",
} as const;

const SELF_INSTALL_PLATFORMS: readonly NodeJS.Platform[] = ["win32", "linux"];

export const UPDATER = {
  releasesUrl: "https://github.com/8liam/OpenInventory/releases/latest",
  checkIntervalMs: 6 * 60 * 60 * 1000,
  /** Platforms that can install updates themselves (macOS needs a signed app for that). */
  selfInstallPlatforms: SELF_INSTALL_PLATFORMS,
} as const;

export const UPDATER_STRINGS = {
  readyTitle: "Update ready",
  readyMessage: (version: string) => `OpenInventory ${version} has been downloaded.`,
  readyDetail: "Restart now to install it, or it will install the next time you quit.",
  restart: "Restart now",
  later: "Later",
  availableTitle: "Update available",
  availableMessage: (version: string) => `OpenInventory ${version} is available.`,
  availableDetail: "Download the latest release to update.",
  download: "Open download page",
  dismiss: "Not now",
  startupFailed: "OpenInventory could not start its local server.",
} as const;
