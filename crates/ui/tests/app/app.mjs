// Drives an app from outside, for `handover.mjs`.

import { spawn, spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const IS_WINDOWS = process.platform === "win32";
const PICTURES = process.env.PICTURES ?? "window";

/** The system folder with every app's settings, which Electron calls `appData`. */
function settingsFolder() {
  if (IS_WINDOWS) return process.env.APPDATA;
  if (process.platform === "darwin") return join(homedir(), "Library", "Application Support");
  return process.env.XDG_CONFIG_HOME ?? join(homedir(), ".config");
}

export const USER_DATA = join(settingsFolder(), "openinventory");

export function check(holds, what) {
  if (!holds) throw new Error(`Failed: ${what}`);
  console.log(`ok: ${what}`);
}

export async function until(what, seconds, probe, gaveUp) {
  const deadline = Date.now() + seconds * 1000;
  let last;
  while (Date.now() < deadline && !gaveUp?.()) {
    try {
      const found = await probe();
      if (found) return found;
    } catch (error) {
      last = error;
    }
    await sleep(250);
  }
  throw new Error(`Never came: ${what}`, { cause: last });
}

const running = new Set();

/** Starts a program and keeps what it logs. */
export function start(command, { args = [], env = {} } = {}) {
  console.log(`starting ${command} ${args.join(" ")}`);
  const child = spawn(command, args, {
    stdio: ["ignore", "inherit", "pipe"],
    env: { ...process.env, ...env },
  });
  const app = { child, log: "" };
  child.stderr.setEncoding("utf8").on("data", (text) => {
    app.log += text;
    process.stderr.write(text);
  });
  app.exited = new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code, signal) => {
      running.delete(child);
      resolve(signal ?? code);
    });
  });
  running.add(child);
  return app;
}

export function killAll() {
  for (const child of running) child.kill("SIGKILL");
}

export async function exitOf({ exited }, seconds) {
  return Promise.race([exited, sleep(seconds * 1000, "still running", { ref: false })]);
}

/** Asks an app to quit the way its system does: a signal, or closing its window. */
export function quit({ child }) {
  if (IS_WINDOWS) spawnSync("taskkill", ["/PID", String(child.pid)], { stdio: "inherit" });
  else child.kill("SIGTERM");
}

export function says(app, text, times = 1) {
  const isSaid = () => app.log.split(text).length > times;
  return until(`the log says "${text}"`, 60, isSaid, () => !running.has(app.child));
}

/** What the system calls the app's window. A Mac tells only programs that may read the screen. */
export function windowTitle({ child }) {
  const [command, ...args] = IS_WINDOWS
    ? ["powershell", "-NoProfile", "-Command", `(Get-Process -Id ${child.pid}).MainWindowTitle`]
    : ["xdotool", "search", "--pid", String(child.pid), "--name", ".", "getwindowname"];
  const { stdout, stderr, error } = spawnSync(command, args, { encoding: "utf8" });
  return stdout?.trim() || `${stderr}${error ?? ""}`;
}

const POWERSHELL_PLACE = `Add-Type -AssemblyName System.Windows.Forms
Add-Type '[DllImport("user32.dll")] public static extern bool GetWindowRect(System.IntPtr window, int[] edges);' -Name Place -Namespace User32
$edges = New-Object int[] 4
if (-not [User32.Place]::GetWindowRect((Get-Process -Id $env:APP).MainWindowHandle, $edges)) { exit 1 }
$free = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
ConvertTo-Json -Compress @{ window = $edges; free = @($free.Left, $free.Top, $free.Right, $free.Bottom) }`;

/** Where Windows has the app's window with its title bar, and what the taskbar leaves free: the
 * left, top, right and bottom edge of each. */
export function windowPlace({ child }) {
  const { stdout, stderr } = spawnSync("powershell", ["-NoProfile", "-Command", POWERSHELL_PLACE], {
    encoding: "utf8",
    env: { ...process.env, APP: String(child.pid) },
  });
  if (!stdout.trim()) throw new Error(`No place of the window: ${stderr}`);
  return JSON.parse(stdout);
}

const POWERSHELL_PICTURE = `Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$area = [System.Windows.Forms.SystemInformation]::VirtualScreen
$picture = New-Object System.Drawing.Bitmap $area.Width, $area.Height
[System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
$picture.Save($env:PICTURE)`;

/** For a person to look at. A picture that cannot be taken fails nothing. */
export async function picture(name) {
  // What was just opened may still have to be drawn.
  await sleep(3000);
  const file = join(PICTURES, `${name}.png`);
  const [command, ...args] = {
    win32: ["powershell", "-NoProfile", "-Command", POWERSHELL_PICTURE],
    darwin: ["screencapture", "-x", file],
    linux: ["import", "-window", "root", file],
  }[process.platform];
  const { status } = spawnSync(command, args, {
    stdio: "inherit",
    env: { ...process.env, PICTURE: file },
  });
  console.log(status === 0 ? `picture: ${file}` : `no picture of ${name}`);
}
