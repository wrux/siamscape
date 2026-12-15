import { test } from 'node:test';
import assert from 'node:assert/strict';
import { forwardTicket } from './ticket-response.mjs';

test('an interrupted account response never sends a partial ticket or cookie', async () => {
  const writes = [];
  const client = {
    writeHead(status, headers) {
      writes.push({status, headers});
      this.headersSent = true;
      return this;
    },
    end(body) { this.body = body; }
  };
  const upstream = new Response(new ReadableStream({
    start(controller) {
      controller.enqueue(new TextEncoder().encode('{"ticket":'));
      controller.error(new Error('Connection lost'));
    }
  }), {headers: {'set-cookie': 'guest=partial'}});
  await forwardTicket(client, Promise.resolve(upstream));
  assert.deepEqual(writes, [{status: 503, headers: {'Cache-Control': 'no-store'}}]);
  assert.equal(client.body, undefined);
});
