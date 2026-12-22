import type { EventEmitter } from "node:events";
import { createRequire } from "node:module";
import { setTimeout as sleep } from "node:timers/promises";
import { CASKET_ID, HOSTNAME, STEAM_ID, text, u32 } from "./steam.config.ts";
import { encode as encodeGc } from "./steam-items.ts";
import type { ProtoSchema, RecordedFrame } from "./steam.types.ts";

const require = createRequire(import.meta.url);
const os = require("node:os") as { platform: () => string; hostname: () => string };
const crypto = require("node:crypto") as { randomBytes: (size: number) => Buffer };

const PROTO_MASK = 0x80000000;
const EMSG = { logonResponse: 751, loggedOff: 757, serviceResponse: 147, fromGc: 5453 } as const;
const ERESULT = { ok: 1, tryAnotherCm: 48 } as const;
const SESSION_ID = 1234567;
const CS2 = 730;
const HEARTBEAT_SECONDS = 1;
const RELOGIN_WAIT_MS = 1300;

type Connection = { connectionType: string; connectionId: number };
type User = EventEmitter & {
  _connection: unknown;
  _doConnection: () => Promise<void>;
  _sendLogOn: () => Promise<void>;
  _handleNetMessage: (frame: Buffer, connection: Connection) => void;
  logOn: (details: object) => void;
  logOff: () => void;
  gamesPlayed: (apps: number[]) => void;
  sendToGC: (app: number, type: number, header: object, body: Buffer) => void;
};
type Gc = {
  addToCasket: (casket: string, item: string) => void;
  removeFromCasket: (casket: string, item: string) => void;
  getCasketContents: (casket: string, done: () => void) => void;
};

function jwt(claims: object): string {
  const part = (value: object) => Buffer.from(JSON.stringify(value)).toString("base64url");
  return `${part({ typ: "JWT", alg: "none" })}.${part(claims)}.c2lnbmF0dXJl`;
}

const REFRESH_TOKEN = jwt({ iss: "steam", sub: STEAM_ID, aud: ["client", "web", "derive"] });
const ACCESS_TOKEN = jwt({ iss: "r:1", sub: STEAM_ID, aud: ["client", "web"] });

function frame(schema: ProtoSchema, emsg: number, type: string, body: object, header = {}): Buffer {
  const encode = (name: string, value: object) => {
    const proto = schema[name];
    if (!proto) throw new Error(`Unknown message ${name}`);
    return Buffer.from(proto.encode(value).finish());
  };
  const head = encode("CMsgProtoBufHeader", {
    steamid: STEAM_ID,
    client_sessionid: SESSION_ID,
    ...header,
  });
  const prefix = Buffer.alloc(8);
  prefix.writeUInt32LE((emsg | PROTO_MASK) >>> 0, 0);
  prefix.writeUInt32LE(head.length, 4);
  return Buffer.concat([prefix, head, encode(type, body)]);
}

const emsgOf = (sent: Buffer) => (sent.readUInt32LE(0) & ~PROTO_MASK) >>> 0;

/** Drives a stubbed steam-user and globaloffensive through one session and keeps what they send. */
async function recordClient(): Promise<{ frames: RecordedFrame[]; cookies: string[] }> {
  const SteamUser = require("steam-user") as new (options: object) => User;
  const GlobalOffensive = require("globaloffensive") as new (steam: unknown) => Gc;
  const schema = require("steam-user/protobufs/generated/_load.js") as ProtoSchema;
  const frames: RecordedFrame[] = [];
  let sent: Buffer[] = [];
  /** Keeps the frames sent since the last call that have this message number. */
  const keep = (name: string, emsg: number) => {
    const match = sent.find((bytes) => emsgOf(bytes) === emsg);
    if (!match) throw new Error(`${name}: no message ${emsg} was sent`);
    frames.push({ name, hex: match.toString("hex") });
    sent = [];
  };

  const user = new SteamUser({ dataDirectory: null, enablePicsCache: false });
  const connection = {
    connectionType: "WS",
    connectionId: 1,
    send: (bytes: Buffer) => sent.push(Buffer.from(bytes)),
    end: () => undefined,
  };
  user._doConnection = async () => {
    user._connection = connection;
    await user._sendLogOn();
  };
  const receive = (emsg: number, type: string, body: object, header = {}) =>
    user._handleNetMessage(frame(schema, emsg, type, body, header), connection);
  const logonOk = {
    eresult: ERESULT.ok,
    heartbeat_seconds: HEARTBEAT_SECONDS,
    cell_id: 52,
    client_instance_id: "987654321",
  };

  user.logOn({ refreshToken: REFRESH_TOKEN });
  await sleep(50);
  keep("logon", 5514);

  const webSession = new Promise<string[]>((resolve) =>
    user.once("webSession", (_id: string, cookies: string[]) => resolve(cookies)),
  );
  receive(EMSG.logonResponse, "CMsgClientLogonResponse", logonOk);
  await sleep(50);
  const call = sent.find((bytes) => emsgOf(bytes) === 151);
  if (!call) throw new Error("no access token request was sent");
  keep("access token request", 151);
  const { CMsgProtoBufHeader } = schema as unknown as {
    CMsgProtoBufHeader: { decode: (bytes: Buffer) => { jobid_source: { toString: () => string } } };
  };
  const job = CMsgProtoBufHeader.decode(call.subarray(8, 8 + call.readUInt32LE(4))).jobid_source;
  receive(
    EMSG.serviceResponse,
    "CAuthentication_AccessToken_GenerateForApp_Response",
    { access_token: ACCESS_TOKEN },
    {
      jobid_target: job.toString(),
      eresult: ERESULT.ok,
      target_job_name: "Authentication.GenerateAccessTokenForApp#1",
    },
  );
  const cookies = await webSession;

  await sleep(HEARTBEAT_SECONDS * 1000);
  keep("heartbeat", 703);

  const gc = new GlobalOffensive(user);
  user.gamesPlayed([CS2]);
  keep("games played", 5410);
  await sleep(600);
  keep("gc hello", 5452);
  const casket = encodeGc("CSOEconItem", {
    id: CASKET_ID,
    def_index: 1201,
    attribute: [{ def_index: 270, value_bytes: u32(1) }],
  });
  const welcome = encodeGc("CMsgClientWelcome", {
    outofdate_subscribed_caches: [{ objects: [{ type_id: 1, object_data: [casket] }] }],
  });
  const gcHeader = Buffer.alloc(8);
  gcHeader.writeUInt32LE((4004 | PROTO_MASK) >>> 0, 0);
  receive(EMSG.fromGc, "CMsgGCClient", {
    appid: CS2,
    msgtype: (4004 | PROTO_MASK) >>> 0,
    payload: Buffer.concat([gcHeader, welcome]),
  });
  gc.addToCasket(CASKET_ID, "30355550001");
  keep("casket add", 5452);
  gc.removeFromCasket(CASKET_ID, "30355550001");
  keep("casket remove", 5452);
  gc.getCasketContents(CASKET_ID, () => undefined);
  keep("casket load", 5452);
  user.sendToGC(CS2, 1006, {}, text("raw body"));
  keep("raw gc message", 5452);
  user.gamesPlayed([]);
  keep("games stopped", 5410);

  receive(EMSG.loggedOff, "CMsgClientLoggedOff", { eresult: ERESULT.tryAnotherCm });
  sent = [];
  await sleep(RELOGIN_WAIT_MS);
  keep("second logon", 5514);
  receive(EMSG.logonResponse, "CMsgClientLogonResponse", logonOk);
  await sleep(50);
  user.logOff();
  keep("logoff", 706);
  return { frames, cookies };
}

/** The QR sign-in requests, sent through steam-session's own websocket transport. */
async function recordQrSignIn(): Promise<RecordedFrame[]> {
  const { LoginSession, EAuthTokenPlatformType } = await import("steam-session");
  const entry = require.resolve("steam-session");
  const { default: Transport } = require(
    entry.replace(/index\.js$/, "transports/WebSocketCMTransport.js"),
  ) as { default: new () => { _websocket: unknown; sendRequest: (request: object) => unknown } };
  const load = require(entry.replace(/index\.js$/, "protobuf-generated/load.js")) as {
    default?: ProtoSchema;
  } & ProtoSchema;
  const schema = (load.default ?? load) as ProtoSchema;
  const names = ["qr begin", "qr poll", "qr poll with a new client id"];
  const answers = [
    {
      type: "CAuthentication_BeginAuthSessionViaQR_Response",
      body: {
        client_id: "111",
        request_id: Buffer.from("request-id"),
        interval: 0.01,
        challenge_url: "https://s.team/q/1/111",
        allowed_confirmations: [{ confirmation_type: 4 }],
      },
    },
    {
      type: "CAuthentication_PollAuthSessionStatus_Response",
      body: { new_client_id: "222", had_remote_interaction: true },
    },
    {
      type: "CAuthentication_PollAuthSessionStatus_Response",
      body: { refresh_token: REFRESH_TOKEN, account_name: "golden" },
    },
  ];
  const frames: RecordedFrame[] = [];
  const transport = new Transport();
  transport._websocket = {
    state: 2, // websocket13 State.Connected
    disconnect: () => undefined,
    send: (bytes: Buffer) => {
      frames.push({ name: names[frames.length] ?? "extra", hex: bytes.toString("hex") });
    },
  };
  const session = new LoginSession(EAuthTokenPlatformType.SteamClient, {
    transport: {
      sendRequest(request: object) {
        // Nothing answers on the stub socket, so this promise only ever times out.
        Promise.resolve(transport.sendRequest(request)).catch(() => undefined);
        const answer = answers.shift();
        const proto = answer && schema[answer.type];
        if (!proto) throw new Error("No answer left for this request");
        return Promise.resolve({
          result: ERESULT.ok,
          responseData: Buffer.from(proto.encode(answer.body).finish()),
        });
      },
      close: () => undefined,
    } as never,
  });
  const done = new Promise((resolve) => session.once("authenticated", () => resolve(undefined)));
  await session.startWithQR();
  await done;
  return frames;
}

export async function recordFrames(): Promise<unknown> {
  os.platform = () => "linux";
  os.hostname = () => HOSTNAME;
  Math.random = () => 0.5;
  crypto.randomBytes = (size) => Buffer.alloc(size, 0x5a);
  const signIn = await recordQrSignIn();
  const { frames, cookies } = await recordClient();
  return {
    steamId: STEAM_ID,
    hostname: HOSTNAME,
    sessionId: SESSION_ID,
    refreshToken: REFRESH_TOKEN,
    accessToken: ACCESS_TOKEN,
    cookies,
    frames: [...signIn, ...frames],
  };
}
