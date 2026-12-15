import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timeout = setTimeout(() => { throw Error('Moon Garden timeout'); }, 80000);
const start = 'moon_garden';
const name = 'Moon' + Date.now();
const calm = player => player.act('moon_moth', 'calm_moth');
const lit = (frame, object) => frame.work.some(w =>
  w.object_id === object && w.interaction_id === 'kindle_beacon' &&
  w.owner === null && w.remaining > 0);
try {
  const a = await join(name, undefined, start);
  const b = await join('Lotus' + Date.now(), undefined, start);
  await read(a.socket, 'snapshot', p => !p.work.some(w => w.object_id.startsWith('moon_')));
  await Promise.all([a.walk(-544, -635.7), b.walk(-540, -641)]);
  assert.equal((await a.act('moon_west', 'kindle_beacon')).skill_xp.firemaking, 16);
  await read(b.socket, 'snapshot', p => lit(p, 'moon_west'));
  const early = await calm(b);
  assert.match(early.journal.at(-1), /both beacons/);
  assert.equal(early.skill_xp.warden ?? 0, 0);
  await b.walk(-536, -635.7);
  assert.equal((await b.act('moon_east', 'kindle_beacon')).skill_xp.firemaking, 16);
  await read(a.socket, 'snapshot', p => lit(p, 'moon_west') && lit(p, 'moon_east'));
  await Promise.all([a.walk(-540.6, -641), b.walk(-539.4, -641)]);
  assert.equal((await calm(a)).skill_xp.warden, 36);
  await read(b.socket, 'snapshot', p => p.work.some(w => w.object_id === 'moon_moth' && w.owner === null));
  const resting = await calm(b);
  assert.equal(resting.skill_xp.warden ?? 0, 0);
  assert.match(resting.journal.at(-1), /Try again/);
  a.socket.close();
  await once(a.socket, 'close');
  const saved = (await join(name, a.cookie, start)).state;
  assert.equal(saved.skill_xp.warden, 36);
  assert.equal(saved.skill_xp.firemaking, 16);
  await read(b.socket, 'snapshot', p => !p.work.some(w => w.object_id === 'moon_moth'));
  assert.equal((await calm(b)).skill_xp.warden, 36);
  console.log('Two beacons, shared moth recovery, private XP and saved progress passed.');
} finally {
  clearTimeout(timeout);
  closePlayers();
}
