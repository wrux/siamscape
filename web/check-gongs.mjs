import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Gong court timeout'); }, 60000);
const name = 'Court' + Date.now();
const learn = p => p.act('dao_court', 'learn_call');
const play = (p, note) => p.act('gong_' + note, 'strike_' + note);
try {
  const a = await join(name, undefined, 'gongs');
  const b = await join('Note' + Date.now(), undefined, 'gongs');
  await a.walk(-256.6, -531.5);
  assert.equal((await learn(a)).quest_steps.morning_call, 0);
  await a.walk(-253.3, -535);
  const early = await play(a, 'sun');
  assert.equal(early.quest_steps.morning_call, 0);
  assert.deepEqual(early.skill_xp, {});

  await Promise.all([a,b].map(p => p.walk(-258.8, -534)));
  const sound = read(b.socket, 'snapshot', f => f.work.some(w =>
    w.object_id === 'gong_rain' && w.owner === null && w.remaining > 2.55));
  assert.equal((await play(a, 'rain')).quest_steps.morning_call, 1);
  await sound;
  const busy = await play(b, 'rain');
  assert.match(busy.journal.at(-1), /Try again/);
  assert.deepEqual(busy.skill_xp, {});
  await a.walk(-259.5, -536.2);
  assert.equal((await play(a, 'leaf')).quest_steps.morning_call, 2);
  a.socket.close();
  await once(a.socket, 'close');
  const resumed = await join(name, a.cookie, 'gongs');
  assert.equal(resumed.state.quest_steps.morning_call, 2);
  await resumed.walk(-253.3, -535);
  const done = await play(resumed, 'sun');
  assert.equal(done.quests.morning_call, 'completed');
  assert.deepEqual(done.skill_xp, {prayer:48});
  const free = await play(b, 'rain');
  assert.match(free.journal.at(-1), /rolling note/);
  assert.deepEqual(free.skill_xp, {});
  await resumed.walk(-256.6, -531.5);
  assert.equal((await learn(resumed)).quest_steps.morning_call, 0);
  console.log('Free play, shared recovery, note order, saved progress, reward and replay passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
