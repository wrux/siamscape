// Use a disposable preview. The garlands and candles are shared by the whole district.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Dawn crossing timed out'); }, 75000);
const name = 'Dawn' + Date.now();
const active = (frame, id) => frame.work.some(w =>
  w.object_id === id && w.owner === null && w.remaining > 0);
try {
  const visitor = await join(name, undefined, 'dawn_court');
  const witness = await join('Phraya' + Date.now(), undefined, 'dawn_court');
  await visitor.walk(-89, 0);
  await visitor.walk(-65, 0);
  await visitor.walk(-44, 0);
  await visitor.walk(-38, 2.5);
  await visitor.walk(-44, 0);
  await visitor.walk(-60, 0);
  await visitor.walk(-72, 0);
  await visitor.walk(-72, 1.5);
  const flowers = await visitor.act('dawn_flowers', 'string_garland');
  assert.equal(flowers.inventory.garland, 1);
  assert.equal(flowers.skill_xp.crafting, 20);
  await read(witness.socket, 'snapshot', p => active(p, 'dawn_flowers'));
  await visitor.walk(-89, 0);
  await visitor.walk(-89, -3.4);
  const lit = await visitor.act('dawn_tray', 'lay_garland');
  assert.deepEqual(lit.inventory, {});
  assert.equal(lit.skill_xp.prayer, 36);
  await read(witness.socket, 'snapshot', p => active(p, 'dawn_tray'));
  const closed = once(visitor.socket, 'close');
  visitor.socket.close();
  await closed;
  const saved = await join(name, visitor.cookie);
  assert.deepEqual(saved.state.skill_xp, {crafting:20, prayer:36});
  assert.deepEqual(saved.state.inventory, {});
  console.log('Chao Phraya round trip, shared flowers, candle and saved offering passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
