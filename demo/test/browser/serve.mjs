// Serves a built site (site/dist) as the deploy does for these tests: routes to index.html, and
// the "/*" block of its _headers (the CSP above all) on every response.
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, normalize } from 'node:path';

const TYPES = {
  '.html': 'text/html; charset=utf-8', '.mjs': 'text/javascript', '.js': 'text/javascript', '.json': 'application/json',
  '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.txt': 'text/plain',
};

/** The headers of the `/*` block of a Cloudflare _headers file. */
export function siteHeaders(text) {
  const out = {};
  let inAll = false;
  for (const line of text.split('\n')) {
    if (!line.startsWith(' ') && line.trim() !== '') inAll = line.trim() === '/*';
    else if (inAll && line.includes(': ')) {
      const [name, ...value] = line.trim().split(': ');
      out[name] = value.join(': ');
    }
  }
  if (out['Content-Security-Policy'] === undefined) throw new Error('_headers: no Content-Security-Policy for /*');
  return out;
}

export async function serve(dist) {
  const headers = siteHeaders(readFileSync(join(dist, '_headers'), 'utf8'));
  const requests = [];
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    requests.push(path);
    let file = normalize(join(dist, path));
    if (!file.startsWith(dist)) return void res.writeHead(403).end();
    if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html');
    if (!existsSync(file)) return void res.writeHead(404, headers).end();
    res.writeHead(200, { ...headers, 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream', 'Cache-Control': 'no-cache' });
    res.end(readFileSync(file));
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  return { origin: `http://127.0.0.1:${server.address().port}`, requests, close: () => new Promise((r) => server.close(r)) };
}
