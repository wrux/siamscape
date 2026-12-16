// Use an isolated preview with demo accounts enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';
import { api } from './test-login.mjs';

const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const timer = setTimeout(() => { throw Error('Seven Feathers test timed out'); }, 60000);
try {
  const {name,cookie} = await api(origin,'demo');
  const maker = await join(name,cookie,'exchange');
  const visitor = await join('Wing'+Date.now(),undefined,'exchange');
  await maker.walk(1.7,-4);
  const started = await maker.act('kwan','join_feathers');
  assert.equal(started.quests.seven_feathers,'started');
  await Promise.all([maker.walk(-3.65,-10),visitor.walk(-3.65,-10)]);
  const locked = await visitor.act('stall_03','lift_spice_token');
  assert.match(locked.journal.at(-1),/level 15 Thieving/);
  const work = read(visitor.socket,'snapshot',p=>p.work.some(
    w=>w.owner===maker.id && w.interaction_id==='lift_spice_token'));
  const swipe = maker.act('stall_03','lift_spice_token');
  await work;
  const busy = await visitor.act('stall_03','lift_basil');
  assert.match(busy.journal.at(-1),/already working/);
  const earned = await swipe;
  assert.equal(earned.inventory.spice_token,1);
  assert.equal(earned.skill_xp.streetwise,started.skill_xp.streetwise+48);
  const empty = await visitor.act('stall_03','lift_basil');
  assert.equal(empty.journal.at(-1),'Try again later.');
  assert.deepEqual(empty.inventory,locked.inventory);
  await maker.walk(3.65,-10);
  const silk = await maker.act('stall_04','lift_silk_token');
  assert.match(silk.journal.at(-1),/level 25 Thieving/);
  await maker.walk(1.7,-4);
  const partial = await maker.act('kwan','finish_feathers');
  assert.deepEqual(partial.inventory,earned.inventory);
  assert.equal(partial.quests.seven_feathers,'started');
  const closed = once(maker.socket,'close');
  maker.socket.close();
  await closed;
  const back = await join(name,cookie,'exchange');
  assert.deepEqual(back.state.inventory,earned.inventory);
  assert.equal(back.state.quests.seven_feathers,'started');
  console.log('Token gates, shared stock, hidden restock time, incomplete set and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
