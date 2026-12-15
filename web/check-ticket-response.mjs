import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter, once } from 'node:events';
import { accountQueue, forwardTicket } from './ticket-response.mjs';

class Client extends EventEmitter {
  writeHead(status, headers) {
    assert.ok(!this.headersSent);
    this.headersSent = true;
    this.status = status;
    this.headers = headers;
    return this;
  }
  end(body) {
    this.body = JSON.parse(body);
    this.emit('finish');
  }
}

function unavailable(client) {
  assert.equal(client.status, 503);
  assert.deepEqual(client.headers, {'Cache-Control':'no-store', 'Content-Type':'application/json'});
  assert.match(client.body.message, /try again/i);
}

test('an interrupted account response never sends a partial ticket or cookie', async () => {
  const client = new Client();
  const upstream = new Response(new ReadableStream({
    start(controller) {
      controller.enqueue(new TextEncoder().encode('{"ticket":'));
      controller.error(new Error('Connection lost'));
    }
  }), {headers: {'set-cookie': 'guest=partial'}});
  await forwardTicket(client, Promise.resolve(upstream));
  unavailable(client);
});

test('a malformed or empty response is never committed', async () => {
  for (const body of ['', '{"ticket":', '<html>error</html>']) {
    const client = new Client();
    await forwardTicket(client, new Response(body, {headers:{'set-cookie':'bad=value'}}));
    unavailable(client);
  }
});

test('one request at a time, preserving validation errors and keeping cookies separate', async () => {
  const submit = accountQueue();
  const {promise, resolve} = Promise.withResolvers();
  const [first, second, third] = [new Client(), new Client(), new Client()];
  const calls = [];
  submit(first, () => {calls.push(1); return promise;});
  submit(second, () => {calls.push(2); return Response.json({message:'Invalid'}, {status:422});});
  submit(third, () => {calls.push(3); return Response.json({ok:true}, {headers:{'set-cookie':'session=third'}});});
  await Promise.resolve();
  assert.deepEqual(calls, [1]);
  const done = once(third, 'finish');
  resolve(Response.json({ok:true}, {headers:{'set-cookie':'session=first'}}));
  await done;
  assert.deepEqual(calls, [1,2,3]);
  assert.deepEqual(first.headers['Set-Cookie'], ['session=first']);
  assert.equal(second.headers['Set-Cookie'], undefined);
  assert.equal(second.status, 422);
  assert.equal(second.body.message, 'Invalid');
  assert.deepEqual(third.headers['Set-Cookie'], ['session=third']);
});

test('full, cancelled and expired entries never run after a stalled request', async () => {
  const submit = accountQueue({capacity:1, waitMs:10});
  const {promise, reject} = Promise.withResolvers();
  const first = new Client(), cancelled = new Client(), expired = new Client(), excess = new Client();
  let unexpected = 0;
  const skip = () => { unexpected++; };
  submit(first, () => promise);
  submit(cancelled, skip);
  cancelled.emit('close');
  submit(expired, skip);
  submit(excess, skip);
  unavailable(excess);
  await once(expired, 'finish');
  unavailable(expired);
  const last = new Client();
  submit(last, () => Response.json({ok:true}));
  reject(Error('Connection lost'));
  await once(last, 'finish');
  unavailable(first);
  assert.equal(last.status, 200);
  assert.equal(unexpected, 0);
});
