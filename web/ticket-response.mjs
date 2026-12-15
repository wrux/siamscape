// Finish reading Laravel's response before committing either the status or cookie.
// A timeout can still fire after fetch resolves but before the last chunk arrives.
export async function forwardTicket(res, upstream) {
  try {
    const response = await upstream;
    const body = await response.text();
    const headers = {'Content-Type': 'application/json', 'Cache-Control': 'no-store'};
    const cookies = response.headers.getSetCookie();
    if (cookies.length) headers['Set-Cookie'] = cookies;
    if (!res.destroyed) res.writeHead(response.status, headers).end(body);
  } catch {
    if (res.destroyed || res.writableEnded) return;
    if (res.headersSent) res.destroy();
    else res.writeHead(503, {'Cache-Control': 'no-store'}).end();
  }
}
