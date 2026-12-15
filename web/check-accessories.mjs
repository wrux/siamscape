import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timeout = setTimeout(() => { throw Error('Accessory route timeout'); }, 90000);
const name = 'Weaver' + Date.now();
try {
  let maker = await join(name, undefined, 'hatyai');
  const viewer = await join('Viewer' + Date.now(), undefined, 'hatyai');
  async function observe(expected) {
    const frame = await read(viewer.socket, 'snapshot', p => p.players.some(actor =>
      actor.id === maker.id && (actor.worn ?? []).join() === expected.join()));
    const visible = frame.players.find(actor => actor.id === maker.id);
    assert.equal(visible.inventory, undefined);
  }
  async function wear(item_id) {
    maker.send({type:'set_worn', item_id, worn:true});
    const {state} = await read(maker.socket, 'player_state');
    assert.deepEqual(state.worn, [item_id]);
    await observe([item_id]);
    return state;
  }
  await maker.walk(-126.5,523);
  await maker.act('naree','accept_fan');
  await maker.walk(-131,522);
  await maker.act('market_prints','read_prints');
  await maker.walk(-147.5,521);
  await maker.act('canal_bird','find_plumes');
  await maker.walk(-125.85,522);
  await maker.act('fan_table','make_fan');
  assert.equal((await wear('dance_fan')).inventory.dance_fan, 1);

  for (const player of [maker, viewer]) player.send({type:'teleport',city:'chiang-mai'});
  await read(maker.socket, 'snapshot', p => p.players.some(actor =>
    actor.id === viewer.id && actor.position[2] === -466));
  await observe(['dance_fan']);
  await maker.walk(-256,-490);
  await maker.walk(-253.4,-501);
  await maker.act('paper_lane','lift_paper');
  await maker.walk(-252.8,-504.2);
  await maker.act('lane_culms','cut_bamboo');
  await maker.walk(-258.8,-503);
  await maker.act('shade_bench','paint_parasol');
  const dressed = await wear('paper_parasol');
  assert.deepEqual(dressed.inventory, {dance_fan:1, paper_parasol:1});
  maker.socket.close();
  await once(maker.socket,'close');
  maker = await join(name, maker.cookie);
  assert.deepEqual(maker.state.worn, ['paper_parasol']);
  await observe(['paper_parasol']);
  await maker.walk(-258.5,-515.5);
  const displayed = await maker.act('west_post','open_parasol');
  assert.deepEqual(displayed.inventory, {dance_fan:1});
  assert.deepEqual(displayed.worn ?? [], []);
  await observe([]);
  await wear('dance_fan');
  maker.send({type:'teleport',city:'hatyai'});
  await read(maker.socket, 'snapshot', p => p.players.some(actor =>
    actor.id === maker.id && actor.position[2] === 522));
  await maker.walk(-126.5,523);
  const delivered = await maker.act('naree','give_fan');
  assert.deepEqual(delivered.worn ?? [], []);
  assert.equal(delivered.quests.borrowed_colours, 'completed');
  assert.deepEqual(delivered.inventory, {baht:20});
  console.log('Crafted gear, remote visibility, swaps, rejoin and final item use passed.');
} finally {
  clearTimeout(timeout);
  closePlayers();
}
