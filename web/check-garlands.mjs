import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Garland check timed out'); }, 90000);
const name = 'Bloom' + Date.now();
const active = (frame, id) => frame.work.some(w =>
  w.object_id === id && w.owner === null && w.remaining > 0);
const offer = (who, where) => who.act('tray_' + where, 'lay_garland');
const string = (who, where) => who.act('flowers_' + where, 'string_garland');

try {
  const a = await join(name, undefined, 'parasol');
  const b = await join('Petal' + Date.now(), undefined, 'parasol');
  await read(a.socket, 'snapshot', p => !p.work.some(w =>
    /^(flowers|tray)_/.test(w.object_id)));
  await a.walk(-262.8, -507.9);
  const empty = await offer(a, 'sw');
  assert.match(empty.journal.at(-1), /need Marigold Garland/);
  assert.deepEqual(empty.skill_xp, {});
  assert.ok(!(await read(b.socket, 'snapshot')).work.some(w => w.object_id === 'tray_sw'));

  await Promise.all([a,b].map(p => p.walk(-259, -496)));
  const made = await string(a, 'sw');
  assert.deepEqual(made.inventory, {garland:1});
  assert.equal(made.skill_xp.crafting, 20);
  const visible = expected => read(b.socket, 'snapshot', p =>
    p.players.some(v => v.id === a.id && (v.worn ?? []).join() === expected));
  a.send({type:'set_worn', item_id:'garland', worn:true});
  assert.deepEqual((await read(a.socket, 'player_state')).state.worn, ['garland']);
  await visible('garland');
  await read(b.socket, 'snapshot', p => active(p, 'flowers_sw'));
  const picked = await string(b, 'sw');
  assert.match(picked.journal.at(-1), /Try again/);
  assert.deepEqual(picked.inventory, {});
  await b.walk(-253, -496);
  assert.equal((await string(b, 'se')).inventory.garland, 1);

  await Promise.all([a,b].map(p => p.walk(-262.8, -507.9)));
  const lit = await offer(a, 'sw');
  assert.deepEqual(lit.inventory, {});
  assert.equal(lit.skill_xp.prayer, 36);
  assert.deepEqual(lit.worn ?? [], []);
  await visible('');
  await read(b.socket, 'snapshot', p => active(p, 'tray_sw'));
  const taken = await offer(b, 'sw');
  assert.equal(taken.inventory.garland, 1);
  assert.deepEqual(taken.skill_xp, {crafting:20});
  await b.walk(-262.8, -516.1);
  assert.equal((await offer(b, 'nw')).skill_xp.prayer, 36);
  await read(a.socket, 'snapshot', p => active(p, 'tray_sw') && active(p, 'tray_nw'));

  a.socket.close();
  await once(a.socket, 'close');
  const saved = await join(name, a.cookie, 'parasol');
  assert.deepEqual(saved.state.skill_xp, {crafting:20, prayer:36});
  assert.deepEqual(saved.state.inventory, {});
  await read(saved.socket, 'snapshot', p => active(p, 'tray_sw'));
  await read(saved.socket, 'snapshot', p => !active(p, 'flowers_sw'));
  await saved.walk(-259, -496);
  assert.equal((await string(saved, 'sw')).skill_xp.crafting, 40);
  await read(saved.socket, 'snapshot', p => !active(p, 'tray_sw'));
  await saved.walk(-262.8, -507.9);
  assert.equal((await offer(saved, 'sw')).skill_xp.prayer, 72);
  console.log('Shared blooms and candles, independent rewards, reconnect and reuse passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
