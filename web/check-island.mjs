// Use an isolated test database. Verify the walk from Silk Landing to Cloth Quay.
import { once } from 'node:events';
import assert from 'node:assert/strict';
import { closePlayers, join, read } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Island trade timeout'); }, 65000);
try {
  const name = 'Indigo' + Date.now();
  const weaver = await join(name, undefined, 'silk_landing');
  const shopper = await join('Cloth' + Date.now(), undefined, 'cloth_quay');
  const order = {item:'river_silk', buy:false, quantity:1, unit_price:5};
  const trade = player => player.send({type:'shop', object_id:'island_draper', order});
  trade(weaver);
  assert.match((await read(weaver.socket,'shop')).notice, /closer/);
  await weaver.walk(2.55,-109);
  assert.equal((await weaver.act('silk_frame','take_silk')).inventory.raw_silk,2);
  await weaver.walk(2.35,-102.8);
  assert.equal((await weaver.act('indigo_vats','dip_silk')).inventory.river_silk,1);
  await weaver.walk(14,-116);
  const snapshot = await read(shopper.socket,'snapshot');
  assert.ok(snapshot.players.some(p=>p.id===weaver.id));
  const sale = read(weaver.socket,'player_state');
  trade(weaver);
  assert.deepEqual((await sale).state.inventory,{baht:5,raw_silk:1});
  const disconnected = once(weaver.socket,'close');
  weaver.socket.close();
  await disconnected;
  const returning = await join(name,weaver.cookie);
  assert.deepEqual(returning.state.inventory,{baht:5,raw_silk:1});
  console.log('Verified island trade distance, silk dyeing, shared quay and saved sale.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
