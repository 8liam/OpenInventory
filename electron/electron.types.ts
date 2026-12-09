export type RunningServer = {
  readonly url: string;
  stop: () => void;
};

export type StartServerOptions = {
  /** Runs once, as soon as the first server process is forked and before it answers. */
  readonly onSpawn: (url: string) => void;
  readonly onGiveUp: () => void;
};

export type ServerChild = {
  once: (event: "exit", listener: () => void) => void;
  kill: () => boolean;
};

export type RestartPolicy = {
  readonly maxAttempts: number;
  readonly delayMs: number;
  readonly stableUptimeMs: number;
};

export type SupervisorOptions = {
  readonly spawn: () => ServerChild;
  /** Resolves once the server answers; rejects if it exits or takes too long. */
  readonly waitUntilServing: (hasExited: () => boolean) => Promise<void>;
  readonly policy: RestartPolicy;
  readonly onGiveUp: () => void;
};
