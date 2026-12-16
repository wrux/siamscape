import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timeout = setTimeout(() => { throw Error('Carp Landing timeout'); }, 120000);
const start = 'carp_landing';
const name = 'Carp' + Date.now();
const pim = (player, action) => player.act('pim_landing', action);
const watch = player => player.act('carp_lookout', 'spot_carp');
const west = player => player.act('carp_west', 'feed_carp');
const ready = (player, id) => read(player.socket, 'snapshot', frame =>
  !frame.work.some(w => w.object_id === id));
const active = (frame, id) => frame.work.some(w =>
  w.object_id === id && w.owner === null && w.remaining > 0);
try {
  const a = await join(name, undefined, start);
  const b = await join('River' + Date.now(), undefined, start);
  await ready(a, 'carp_west');
  await ready(a, 'carp_east');
  for (const player of [a, b]) {
    await player.walk(-141, -660);
    assert.equal((await pim(player, 'accept_carp')).quest_steps.golden_carp, 0);
    assert.match((await pim(player, 'report_carp')).journal.at(-1), /Feed a shoal/);
    await player.walk(-143, -661);
    await ready(player, 'carp_rice');
    assert.equal((await player.act('carp_rice', 'scoop_rice')).inventory.sticky_rice, 1);
    await player.walk(-145.5, -663);
  }
  const fed = await west(a);
  assert.equal(fed.quest_steps.golden_carp, 1);
  assert.equal(fed.inventory.sticky_rice ?? 0, 0);
  await read(b.socket, 'snapshot', p => active(p, 'carp_west'));
  const busy = await west(b);
  assert.equal(busy.inventory.sticky_rice, 1);
  assert.equal(busy.quest_steps.golden_carp, 0);
  await a.walk(-142.05, -663);
  assert.match((await watch(a)).journal.at(-1), /Feed both/);
  await b.walk(-138.65, -663);
  assert.equal((await b.act('carp_east', 'feed_carp')).skill_xp.fishing, 12);
  await read(a.socket, 'snapshot', p => active(p, 'carp_east') && active(p, 'carp_west'));
  assert.equal((await watch(a)).quest_steps.golden_carp, 2);
  await read(b.socket, 'snapshot', p => active(p, 'carp_lookout'));
  await b.walk(-142.05, -663);
  assert.equal((await watch(b)).quest_steps.golden_carp, 1);
  await a.walk(-141, -660);
  const reward = await pim(a, 'report_carp');
  assert.equal(reward.skill_xp.fishing, 66);
  assert.equal(reward.inventory.baht, 12);
  assert.equal(reward.completions.golden_carp, 1);
  a.socket.close();
  await once(a.socket, 'close');
  const resumed = await join(name, a.cookie, start);
  assert.equal(resumed.state.completions.golden_carp, 1);
  assert.equal(resumed.state.skill_xp.fishing, 66);
  await resumed.walk(-141, -660);
  assert.equal((await pim(resumed, 'accept_carp')).quest_steps.golden_carp, 0);
  await ready(b, 'carp_lookout');
  assert.equal((await watch(b)).quest_steps.golden_carp, 2);
  // A returning player can do the entire second round alone.
  await resumed.walk(-143, -661);
  for (const count of [1, 2]) {
    await ready(resumed, 'carp_rice');
    assert.equal((await resumed.act('carp_rice', 'scoop_rice')).inventory.sticky_rice, count);
  }
  await resumed.walk(-145.5, -663);
  await ready(resumed, 'carp_west');
  assert.equal((await west(resumed)).quest_steps.golden_carp, 1);
  await resumed.walk(-138.65, -663);
  await ready(resumed, 'carp_east');
  const second = await resumed.act('carp_east', 'feed_carp');
  assert.equal(second.quest_steps.golden_carp, 1);
  assert.equal(second.inventory.sticky_rice ?? 0, 0);
  await resumed.walk(-142.05, -663);
  assert.equal((await watch(resumed)).quest_steps.golden_carp, 2);
  await resumed.walk(-141, -660);
  const solo = await pim(resumed, 'report_carp');
  assert.equal(solo.completions.golden_carp, 2);
  assert.equal(solo.inventory.baht, 24);
  assert.equal(solo.skill_xp.fishing, 144);
  console.log('Shared shoals, individual quest steps, recovery, rewards and solo replay passed.');
} finally {
  clearTimeout(timeout);
  closePlayers();
}
