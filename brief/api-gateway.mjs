#!/usr/bin/env node
// Local-only companion for brief/API.html.
// Serves the brief static files and proxies /rpc, /api/* and /health to the
// LiveHub daemon, injecting the vault bearer token.
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.dirname(fileURLToPath(import.meta.url));

function arg(name, fallback) {
  const index = process.argv.indexOf(`--${name}`);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

if (process.argv.includes("--help") || process.argv.includes("-h")) {
  console.log(`Usage: node brief/api-gateway.mjs [options]

Options:
  --vault <path>    vault directory (default: ./vault)
  --daemon <url>    LiveHub daemon base URL (default: http://127.0.0.1:8787)
  --port <port>     local gateway port (default: 8790)

Open: http://127.0.0.1:8790/API.html?same-origin=1

The gateway binds 127.0.0.1 only and injects vault/session-token as a
Bearer token. It is a local development/test tool, not a public proxy.`);
  process.exit(0);
}

const port = Number(arg("port", "8790"));
const daemon = new URL(arg("daemon", "http://127.0.0.1:8787"));
const vault = path.resolve(arg("vault", "vault"));
const tokenPath = path.join(vault, "session-token");

if (!Number.isInteger(port) || port < 1 || port > 65535) {
  console.error("Invalid --port");
  process.exit(1);
}
if (!fs.existsSync(tokenPath)) {
  console.error(`session token not found: ${tokenPath}`);
  console.error("Start livehubd first or pass --vault <vault>.");
  process.exit(1);
}

const token = fs.readFileSync(tokenPath, "utf8").trim();
if (!token) {
  console.error(`session token is empty: ${tokenPath}`);
  process.exit(1);
}

const allowedHosts = new Set([`127.0.0.1:${port}`, `localhost:${port}`]);
const allowedOrigins = new Set([
  `http://127.0.0.1:${port}`,
  `http://localhost:${port}`,
]);

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".gif": "image/gif",
  ".webp": "image/webp",
  ".ico": "image/x-icon",
};

function send(res, status, body, headers = {}) {
  res.writeHead(status, { "content-type": "text/plain; charset=utf-8", ...headers });
  res.end(body);
}

const server = http.createServer(async (req, res) => {
  try {
    const host = req.headers.host ?? "";
    if (!allowedHosts.has(host)) {
      send(res, 403, "unexpected Host");
      return;
    }

    const url = new URL(req.url ?? "/", `http://127.0.0.1:${port}`);
    const isApi =
      url.pathname === "/rpc" ||
      url.pathname === "/health" ||
      url.pathname.startsWith("/api/");

    if (isApi) {
      const origin = req.headers.origin;
      if (origin && !allowedOrigins.has(origin)) {
        send(res, 403, "unexpected Origin");
        return;
      }
      const target = new URL(url.pathname + url.search, daemon);
      const headers = { ...req.headers };
      delete headers.host;
      delete headers.origin;
      delete headers.referer;
      headers.authorization = `Bearer ${token}`;

      const upstream = http.request(
        target,
        { method: req.method, headers },
        (upstreamRes) => {
          res.writeHead(upstreamRes.statusCode ?? 502, upstreamRes.headers);
          upstreamRes.pipe(res);
        },
      );
      upstream.on("error", (error) => {
        if (!res.headersSent) send(res, 502, `daemon unavailable: ${error.message}`);
        else res.end();
      });
      req.pipe(upstream);
      return;
    }

    if (req.method !== "GET" && req.method !== "HEAD") {
      send(res, 405, "method not allowed");
      return;
    }

    let pathname;
    try {
      pathname = decodeURIComponent(url.pathname);
    } catch (_) {
      send(res, 400, "invalid path");
      return;
    }
    if (pathname === "/") pathname = "/API.html";
    const file = path.resolve(ROOT, "." + pathname);
    if (file !== ROOT && !file.startsWith(ROOT + path.sep)) {
      send(res, 403, "forbidden");
      return;
    }

    const stat = await fs.promises.stat(file).catch(() => null);
    if (!stat || !stat.isFile()) {
      send(res, 404, "not found");
      return;
    }
    const type = MIME[path.extname(file).toLowerCase()] ?? "application/octet-stream";
    res.writeHead(200, {
      "content-type": type,
      "cache-control": "no-store",
      "content-length": stat.size,
    });
    if (req.method === "HEAD") {
      res.end();
      return;
    }
    fs.createReadStream(file).pipe(res);
  } catch (error) {
    if (!res.headersSent) send(res, 500, `gateway error: ${error.message}`);
    else res.end();
  }
});

server.listen(port, "127.0.0.1", () => {
  console.log(`LiveHub API gateway: http://127.0.0.1:${port}`);
  console.log(`  daemon: ${daemon.origin}`);
  console.log(`  vault:  ${vault}`);
  console.log(`  open:   http://127.0.0.1:${port}/API.html?same-origin=1`);
  console.log("Loopback only. Do not expose this tool to a public network.");
});
