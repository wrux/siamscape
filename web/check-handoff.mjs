// Run on an isolated preview with a test accounts database.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Bamboo handoff timed out'); }, 45000);
try {
  const name = 'Reed' + Date.now();
  const first = await join(name, undefined, 'buffalo');
  const second = await join('Palm' + Date.now(), undefined, 'buffalo');
  await Promise.all([first, second].map(p => p.walk(-124.4, -306)));
  const spot = 'bend_bamboo';
  const work = packet => packet.work.find(w => w.object_id === spot);
  const cut = () => second.act(spot, 'cut_bamboo');
  const notice = 'Another player took the spot. 1/3 rounds done.';
  const checkHarvest = state => {
    assert.equal(state.inventory.bamboo, 1);
    assert.equal(state.skill_xp.woodcraft, 20);
  };
  first.send({type:'interact', object_id:spot, interaction_id:'cut_bamboo', repeat:true});
  checkHarvest((await read(first.socket, 'player_state')).state);
  const denied = await cut();
  assert.equal(denied.inventory.bamboo, undefined);
  assert.equal(denied.journal.at(-1), 'Try again later.');
  const available = await read(second.socket, 'snapshot', p => work(p)?.gathering?.yielding);
  assert.equal(work(available).gathering.player, first.id);

  const interrupted = read(first.socket, 'player_state');
  const claimed = read(first.socket, 'snapshot', p => work(p)?.owner === second.id);
  const harvest = cut();
  const {state, player_id} = await interrupted;
  assert.equal(player_id, first.id);
  checkHarvest(state);
  assert.equal(state.journal.at(-1), notice);
  assert.equal(work(await claimed).gathering, undefined);
  const winner = await harvest;
  checkHarvest(winner);
  assert.ok(!winner.journal.includes(notice));
  const closed = once(first.socket, 'close');
  first.socket.close();
  await closed;
  const saved = (await join(name, first.cookie, 'buffalo')).state;
  checkHarvest(saved);
  assert.equal(saved.journal.filter(line => line === notice).length, 1);
  console.log('Blocked early click, shared bamboo handoff, private notice and saved rewards passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
