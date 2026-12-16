// Two new characters on an isolated test preview.
import assert from 'node:assert/strict';
import {once} from 'node:events';
import {join, read, closePlayers} from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Sugar grove timeout'); }, 70000);
const name = 'Palm' + Date.now();
try {
  const cook = await join(name, undefined, 'sugar_grove');
  const picker = await join('Leaf' + Date.now(), undefined, 'sugar_grove');
  await Promise.all([cook, picker].map(player => player.walk(-68,253.55)));
  const sap = await cook.act('sap_west','collect_sap');
  assert.deepEqual(sap.inventory, {palm_sap:1});
  assert.equal(sap.skill_xp.herblore,12);
  const shared = await read(picker.socket,'snapshot');
  assert.ok(shared.work.some(w => w.object_id === 'sap_west' && w.owner === null));
  const blocked = await picker.act('sap_west','collect_sap');
  assert.deepEqual(blocked.inventory, {});
  await picker.walk(-60,253.55);
  assert.deepEqual((await picker.act('sap_east','collect_sap')).inventory, {palm_sap:1});
  await picker.walk(-61.5,258);
  const sale = read(picker.socket,'player_state');
  picker.send({type:'shop', object_id:'sugar_trader', order:{item:'palm_sap', buy:false, quantity:1, unit_price:1}});
  assert.deepEqual((await sale).state.inventory,{baht:1});
  await cook.walk(-64,253.55);
  const sugar = await cook.act('sugar_pan','simmer_sap');
  assert.deepEqual(sugar.inventory,{palm_sugar:1});
  assert.equal(sugar.skill_xp.street_wok,12);
  await cook.walk(-64,258.45);
  const missing = await cook.act('sugar_griddle','make_sweet_rice');
  assert.deepEqual(missing.inventory,sugar.inventory);
  await cook.walk(-68,258.45);
  assert.equal((await cook.act('sugar_bins','scoop_rice')).inventory.sticky_rice,1);
  await cook.walk(-64,258.45);
  const meal = await cook.act('sugar_griddle','make_sweet_rice');
  assert.deepEqual(meal.inventory,{sweet_rice:1});
  assert.equal(meal.skill_xp.street_wok,34);
  const closed = once(cook.socket,'close');
  cook.socket.close();
  await closed;
  const back = await join(name,cook.cookie,'sugar_grove');
  assert.deepEqual(back.state.inventory,meal.inventory);
  assert.equal(back.state.skill_xp.street_wok,34);
  back.send({type:'toggle_run'});
  await back.walk(-42,256);
  const energy = async () => (await read(back.socket,'snapshot')).players.find(p=>p.id===back.id).run.energy;
  const before = await energy();
  assert.ok(before < 100);
  const update = read(back.socket,'player_state');
  back.send({type:'restore_energy',item_id:'sweet_rice'});
  const {state} = await update;
  assert.deepEqual(state.inventory,{});
  assert.match(state.journal.at(-1),/eat Sweet Rice/);
  assert.equal(await energy(),100);
  console.log('Both racks, shared depletion, ingredient checks, 12 Herblore XP, 34 Cooking XP, reconnect and eating on the road passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
