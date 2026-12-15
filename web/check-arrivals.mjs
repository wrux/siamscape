// Disposable preview only. Each visitor creates a new account and a character.
import { api, credentials } from './test-login.mjs';
import assert from 'node:assert/strict';

const port = process.env.SIAMSCAPE_WEB_PORT;
assert.ok(port && process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'),
  'Set the web port and use an isolated test database');
const origin = 'http://127.0.0.1:' + port;
const start = performance.now();
const arrivals = await Promise.allSettled(Array.from({length:20}, async (_, i) => {
  const user = credentials();
  const {cookie, recovery} = await api(origin, 'register', user);
  assert.equal(recovery.length, 40);
  const elapsed = performance.now() - start;
  const name = 'Arrival' + i;
  const {character_id} = await api(origin, 'ticket', {name, username:user.username}, cookie);
  const session = await api(origin, 'session', {}, cookie);
  assert.equal(session.username, user.username);
  assert.deepEqual(session.characters.map(c => c.name), [name]);
  return {elapsed, character_id};
}));
const successes = arrivals.filter(a => a.status === 'fulfilled').map(a => a.value);
const failures = arrivals.filter(a => a.status === 'rejected');
console.log(successes.length, 'of', arrivals.length, 'arrivals. Last successful registration after',
  Math.round(Math.max(0,...successes.map(a => a.elapsed))), 'ms.');
if (failures.length) throw failures[0].reason;
assert.equal(new Set(successes.map(a => a.character_id)).size, arrivals.length);
