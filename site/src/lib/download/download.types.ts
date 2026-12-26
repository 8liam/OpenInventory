export type SystemId = "macos" | "windows" | "linux";
export type MacPlatformId = "mac-arm64" | "mac-x64";
export type PlatformId = MacPlatformId | "win-x64" | "linux-x64";

export interface Platform {
  id: PlatformId;
  system: SystemId;
  /** Matches the release file for this platform. */
  asset: RegExp;
}

/** Links to the newest release's files. A platform without a file is left out. */
export type ReleaseFiles = Partial<Record<PlatformId, string>>;
