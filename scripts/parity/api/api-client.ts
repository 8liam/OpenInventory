/** Raw HTTP, so a suite controls Host, Origin and every other header. */
import { request, type IncomingHttpHeaders, type IncomingMessage } from "node:http";
import { once } from "node:events";
import { gunzipSync } from "node:zlib";
import { SERVER } from "../parity.config.ts";
import type { ApiRequest, ApiStep, RecordedResponse } from "./api.types.ts";

const JSON_TYPE = "application/json";
const HOST_TOKEN = "{host}";
const FRAME_END = "\n\n";
const STREAM_TIMEOUT_MS = 20_000;
/** Set by the HTTP stack of whichever server answers, not by the app. */
const TRANSPORT_HEADERS = new Set(["date", "connection", "keep-alive", "transfer-encoding"]);

function open(port: number, step: ApiRequest): Promise<IncomingMessage> {
  const text = step.body === undefined ? (step.rawBody ?? "") : JSON.stringify(step.body);
  const payload = Buffer.from(text.padEnd(step.padTo ?? 0));
  const host = `${SERVER.host}:${port}`;
  const headers: Record<string, string> = {
    host,
    connection: "close",
    ...(step.body === undefined ? {} : { "content-type": JSON_TYPE }),
    ...(payload.length ? { "content-length": String(payload.length) } : {}),
  };
  for (const [name, value] of Object.entries(step.headers ?? {}))
    headers[name] = value.replaceAll(HOST_TOKEN, host);
  const method = step.method ?? (payload.length > 0 ? "POST" : "GET");
  return new Promise((resolve, reject) => {
    // `path` goes out untouched; a URL object would resolve `..` before it left.
    const req = request({ host: SERVER.host, port, method, path: step.path, headers }, resolve);
    // A refused body is answered before it is read, so a late write error is not a failure.
    req.on("error", reject);
    req.end(payload);
  });
}

function keptHeaders(raw: IncomingHttpHeaders): Record<string, string> {
  const kept = Object.entries(raw)
    .filter(([name, value]) => value !== undefined && !TRANSPORT_HEADERS.has(name))
    // A gzipped length depends on the compressor, and an empty body's may be left out.
    .filter(
      ([name, value]) =>
        name !== "content-length" || (raw["content-encoding"] === undefined && value !== "0"),
    )
    .map(([name, value]) => [name, String(value)] as const);
  return Object.fromEntries(kept.sort(([a], [b]) => (a < b ? -1 : 1)));
}

function parseBody(raw: Buffer, headers: IncomingHttpHeaders): unknown {
  const text = (headers["content-encoding"] === "gzip" ? gunzipSync(raw) : raw).toString("utf8");
  if (text === "") return null;
  return headers["content-type"]?.startsWith(JSON_TYPE) ? (JSON.parse(text) as unknown) : text;
}

function parseFrame(frame: string): unknown {
  return frame.startsWith("data: ") ? { data: JSON.parse(frame.slice(6)) as unknown } : frame;
}

async function readStream(
  port: number,
  res: IncomingMessage,
  { then, keepAlive }: NonNullable<ApiStep["stream"]>,
): Promise<unknown[]> {
  let buffered = "";
  const next = async (): Promise<unknown> => {
    while (!buffered.includes(FRAME_END)) {
      const [chunk] = await once(res, "data", { signal: AbortSignal.timeout(STREAM_TIMEOUT_MS) });
      buffered += String(chunk);
    }
    const end = buffered.indexOf(FRAME_END);
    const frame = buffered.slice(0, end);
    buffered = buffered.slice(end + FRAME_END.length);
    return parseFrame(frame);
  };
  const frames = [await next()];
  for (const step of then) {
    // Listen first: the frame may arrive before the answer to the request that caused it.
    const frame = next();
    const answer = await open(port, step);
    answer.resume();
    frames.push(await frame);
  }
  if (keepAlive) frames.push(await next());
  return frames;
}

export async function send(port: number, step: ApiStep): Promise<RecordedResponse> {
  const res = await open(port, step);
  const recorded = { status: res.statusCode ?? 0, headers: keptHeaders(res.headers) };
  if (step.stream) {
    const body = await readStream(port, res, step.stream);
    res.destroy();
    return { ...recorded, body };
  }
  const chunks: Buffer[] = [];
  for await (const chunk of res) chunks.push(chunk as Buffer);
  return { ...recorded, body: parseBody(Buffer.concat(chunks), res.headers) };
}
