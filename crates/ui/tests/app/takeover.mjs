// The data's part of the scripts in crates/ui/packaging/tests, which install and start the apps:
//
//   node takeover.mjs login                 before the Electron app starts
//   node takeover.mjs fill <debug port>     while it runs
//   node takeover.mjs check <port>...       while the new app runs, with the ports it listens on

import { check, until } from "./app.mjs";
import { checkClosedServer, checkSettingsCameOver, fill, saveLogin } from "./data.mjs";

/** The app listens on another port too, for a second start of it. */
function originAmong(ports) {
  return until("one of the ports is the server", 30, async () => {
    for (const port of ports) {
      const origin = `http://127.0.0.1:${port}`;
      const signal = AbortSignal.timeout(2000);
      const isServer = await fetch(`${origin}/healthz`, { signal }).then(({ ok }) => ok, () => false);
      if (isServer) return origin;
    }
  });
}

const [step, ...ports] = process.argv.slice(2);
if (step === "login") await saveLogin();
else if (step === "fill") await fill(ports[0]);
else {
  check(step === "check", "the step is one of the three");
  checkSettingsCameOver();
  await checkClosedServer(await originAmong(ports));
}
