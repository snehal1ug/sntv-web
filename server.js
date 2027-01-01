#!/usr/bin/env node
'use strict';

const http = require('http');
const https = require('https');
const fs = require('fs');
const path = require('path');
const net = require('net');
const dns = require('dns').promises;

const ROOT = path.resolve(__dirname);
const PORT = Number(process.env.PORT) || 8080;
const HOST = process.env.HOST || '127.0.0.1';
const DEFAULT_UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36';
const MAX_REDIRECTS = 5;

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
  '.m3u': 'audio/x-mpegurl; charset=utf-8',
  '.m3u8': 'application/vnd.apple.mpegurl; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon'
};

// Block server internals from being downloaded over HTTP.
const BLOCKED_FILES = new Set(['server.js', 'package.json', 'netlify.toml', 'vercel.json', 'start-local.sh', 'sync-from-parent.sh', '.gitignore', '.nojekyll']);
const BLOCKED_PREFIXES = ['functions' + path.sep];

function isPrivateIp(ip) {
  if (!ip) return true;
  if (net.isIPv4(ip)) {
    const parts = ip.split('.').map(Number);
    const [a, b] = parts;
    if (a === 0 || a === 10 || a === 127) return true;
    if (a === 169 && b === 254) return true;
    if (a === 172 && b >= 16 && b <= 31) return true;
    if (a === 192 && b === 168) return true;
    if (a === 100 && b >= 64 && b <= 127) return true;
    return false;
  }
  const low = ip.toLowerCase();
  if (low === '::1' || low === '::' || low.startsWith('fc') || low.startsWith('fd') || low.startsWith('fe80:')) return true;
  if (low.startsWith('::ffff:')) return isPrivateIp(low.slice(7));
  return false;
}

async function assertPublicHttpUrl(rawUrl) {
  let u;
  try { u = new URL(rawUrl); } catch { throw new Error('Invalid URL'); }
  if (u.protocol !== 'http:' && u.protocol !== 'https:') throw new Error('Only http/https allowed');
  const host = u.hostname.replace(/^\[|\]$/g, '');
  if (!host || host === 'localhost' || host.endsWith('.localhost') || host.endsWith('.local')) {
    throw new Error('Private host blocked');
  }
  if (net.isIP(host)) {
    if (isPrivateIp(host)) throw new Error('Private IP blocked');
    return u;
  }
  const addrs = await dns.lookup(host, { all: true });
  if (!addrs.length || addrs.some(a => isPrivateIp(a.address))) {
    throw new Error('Host resolves to private IP');
  }
  return u;
}

function sendCors(res) {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'GET, HEAD, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Range, Content-Type');
}

function rewriteM3u8(body, baseUrl, uaParam) {
  const suffix = uaParam ? '&ua=' + encodeURIComponent(uaParam) : '';
  const toProxy = ref => {
    try {
      const abs = new URL(ref, baseUrl).toString();
      return '/proxy?url=' + encodeURIComponent(abs) + suffix;
    } catch {
      return ref;
    }
  };
  return body.split(/\r?\n/).map(line => {
    const trimmed = line.trim();
    if (!trimmed) return line;
    if (trimmed.startsWith('#')) {
      return line.replace(/URI="([^"]+)"/g, (_, uri) => `URI="${toProxy(uri)}"`);
    }
    return toProxy(trimmed);
  }).join('\n');
}

async function proxyRequest(clientReq, clientRes, targetUrl, ua, redirects = 0) {
  if (redirects > MAX_REDIRECTS) {
    clientRes.writeHead(502, { 'Content-Type': 'text/plain; charset=utf-8' });
    clientRes.end('Too many redirects');
    return;
  }
  let parsed;
  try {
    parsed = await assertPublicHttpUrl(targetUrl);
  } catch (err) {
    clientRes.writeHead(400, { 'Content-Type': 'text/plain; charset=utf-8' });
    clientRes.end('Blocked URL: ' + err.message);
    return;
  }
  const mod = parsed.protocol === 'https:' ? https : http;
  const headers = { 'User-Agent': ua || DEFAULT_UA, 'Accept': '*/*' };
  if (clientReq.headers.range) headers.Range = clientReq.headers.range;

  const upReq = mod.request(parsed, { method: clientReq.method === 'HEAD' ? 'HEAD' : 'GET', headers, timeout: 15000 }, upRes => {
    const code = upRes.statusCode || 502;
    if ([301, 302, 303, 307, 308].includes(code) && upRes.headers.location) {
      upRes.resume();
      const nextUrl = new URL(upRes.headers.location, parsed).toString();
      proxyRequest(clientReq, clientRes, nextUrl, ua, redirects + 1).catch(() => {
        if (!clientRes.headersSent) clientRes.writeHead(502);
        clientRes.end('Redirect failed');
      });
      return;
    }

    sendCors(clientRes);
    const ct = String(upRes.headers['content-type'] || '');
    const isManifest = /mpegurl/i.test(ct) || /\.m3u8?($|\?)/i.test(parsed.pathname);
    if (isManifest && clientReq.method !== 'HEAD') {
      const chunks = [];
      let total = 0;
      const MAX_MANIFEST = 5 * 1024 * 1024;
      upRes.on('data', chunk => {
        total += chunk.length;
        if (total > MAX_MANIFEST) { upReq.destroy(); return; }
        chunks.push(chunk);
      });
      upRes.on('end', () => {
        if (total > MAX_MANIFEST) {
          clientRes.writeHead(502, { 'Content-Type': 'text/plain; charset=utf-8' });
          clientRes.end('Manifest too large');
          return;
        }
        const raw = Buffer.concat(chunks).toString('utf8');
        const rewritten = rewriteM3u8(raw, parsed.toString(), ua);
        clientRes.writeHead(code, {
          'Content-Type': 'application/vnd.apple.mpegurl; charset=utf-8',
          'Cache-Control': 'no-store'
        });
        clientRes.end(rewritten);
      });
      return;
    }

    const outHeaders = { 'Cache-Control': 'no-store' };
    if (ct) outHeaders['Content-Type'] = ct;
    if (upRes.headers['content-length']) outHeaders['Content-Length'] = upRes.headers['content-length'];
    if (upRes.headers['content-range']) outHeaders['Content-Range'] = upRes.headers['content-range'];
    if (upRes.headers['accept-ranges']) outHeaders['Accept-Ranges'] = upRes.headers['accept-ranges'];
    clientRes.writeHead(code, outHeaders);
    upRes.pipe(clientRes);
  });

  upReq.on('timeout', () => { upReq.destroy(new Error('Upstream timeout')); });
  upReq.on('error', err => {
    if (!clientRes.headersSent) {
      sendCors(clientRes);
      clientRes.writeHead(502, { 'Content-Type': 'text/plain; charset=utf-8' });
    }
    clientRes.end('Proxy error: ' + err.message);
  });
  clientReq.on('close', () => upReq.destroy());
  upReq.end();
}

const server = http.createServer((req, res) => {
  const reqUrl = new URL(req.url || '/', `http://${req.headers.host || 'localhost'}`);
  if (req.method === 'OPTIONS') {
    sendCors(res);
    res.writeHead(204);
    res.end();
    return;
  }

  if (reqUrl.pathname === '/__heartbeat' || reqUrl.pathname === '/__bye') {
    res.writeHead(204, { 'Cache-Control': 'no-store' });
    res.end();
    return;
  }

  if (reqUrl.pathname === '/proxy') {
    const target = reqUrl.searchParams.get('url') || '';
    const ua = reqUrl.searchParams.get('ua') || '';
    if (!target) {
      res.writeHead(400, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Missing ?url=');
      return;
    }
    proxyRequest(req, res, target, ua).catch(err => {
      if (!res.headersSent) res.writeHead(500);
      res.end(err.message);
    });
    return;
  }

  if (req.method !== 'GET' && req.method !== 'HEAD') {
    res.writeHead(405);
    res.end('Method not allowed');
    return;
  }

  let decoded;
  try { decoded = decodeURIComponent(reqUrl.pathname); } catch {
    res.writeHead(400); res.end('Bad request'); return;
  }
  const rel = decoded === '/' ? 'index.html' : decoded.replace(/^\/+/, '');
  const fullPath = path.resolve(ROOT, rel);
  if (!fullPath.startsWith(ROOT + path.sep)) {
    res.writeHead(403); res.end('Forbidden'); return;
  }
  const relNorm = path.relative(ROOT, fullPath);
  if (BLOCKED_FILES.has(relNorm) || BLOCKED_PREFIXES.some(p => relNorm.startsWith(p))) {
    res.writeHead(404); res.end('Not found'); return;
  }

  fs.stat(fullPath, (err, st) => {
    if (err || !st.isFile()) {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not found');
      return;
    }
    const ext = path.extname(fullPath).toLowerCase();
    const isVolatile = ext === '.html' || ext === '.m3u' || ext === '.m3u8';
    res.writeHead(200, {
      'Content-Type': MIME[ext] || 'application/octet-stream',
      'Cache-Control': isVolatile ? 'no-cache, must-revalidate' : 'public, max-age=86400',
      'X-Content-Type-Options': 'nosniff',
      'Referrer-Policy': 'no-referrer'
    });
    if (req.method === 'HEAD') { res.end(); return; }
    fs.createReadStream(fullPath).pipe(res);
  });
});

server.listen(PORT, HOST, () => {
  console.log(`SNTV Web running at http://localhost:${PORT}/ (bound to ${HOST}:${PORT})`);
  if (HOST === '0.0.0.0') {
    console.log('LAN mode active — open http://<YOUR-MAC-IP>:' + PORT + '/ on your phone or TV.');
  } else {
    console.log('Tip: run HOST=0.0.0.0 npm start to test from phones/TVs on the same Wi-Fi.');
  }
});
