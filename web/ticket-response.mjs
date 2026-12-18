const headers = {'Content-Type': 'application/json', 'Cache-Control': 'no-store'};

function unavailable(res, message) {
  if (res.destroyed || res.writableEnded) return;
  if (res.headersSent) res.destroy();
  else res.writeHead(503, headers).end(JSON.stringify({message}));
}

// Finish reading the account service's response before committing either the status or cookie.
// A timeout can still fire after fetch resolves but before the last chunk arrives.
export async function forwardTicket(res, upstream) {
  try {
    const response = await upstream;
    const body = await response.text();
    // Don't forward a truncated session or a development server error page.
    if (!JSON.parse(body) || response.status >= 500) throw Error('Invalid account response');
    const cookies = response.headers.getSetCookie();
    const fields = cookies.length ? {...headers, 'Set-Cookie': cookies} : headers;
    if (!res.destroyed) res.writeHead(response.status, fields).end(body);
  } catch {
    unavailable(res, 'Account service unavailable. Please try again.');
  }
}

// Account requests run one at a time. Wait here before starting the upstream
// timeout so a request cannot expire in the service's backlog and execute later.
export function accountQueue({capacity = 32, waitMs = 6000} = {}) {
  const pending = new Set();
  const busy = 'Account service busy. Please try again in a moment.';
  let active = false;

  async function drain() {
    if (active) return;
    active = true;
    try {
      for (const job of pending) {
        job.remove();
        if (!job.res.destroyed) {
          await forwardTicket(job.res, Promise.resolve().then(job.send));
        }
      }
    } finally {
      active = false;
    }
  }

  return (res, send) => {
    if (res.destroyed) return;
    if (pending.size >= capacity) return unavailable(res, busy);
    const job = {res, send, remove};
    function remove() {
      clearTimeout(timer);
      res.off('close', remove);
      pending.delete(job);
    }
    const timer = setTimeout(() => {
      remove();
      unavailable(res, busy);
    }, waitMs);
    res.once('close', remove);
    pending.add(job);
    void drain();
  };
}
