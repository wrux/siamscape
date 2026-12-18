// Two new characters on an isolated test preview.
import assert from 'node:assert/strict';
import {once} from 'node:events';
import {join, read, closePlayers} from './test-players.mjs';

async function check(site, center, z, spacing, merchant, exit) {
  const [west,east,pan,trader,bins,griddle] = site==='palm_lane'
    ? ['lane_west','lane_east','lane_pan','lane_merchant','lane_bins','lane_griddle']
    : ['sap_west','sap_east','sugar_pan','sugar_trader','sugar_bins','sugar_griddle'];
  const timer = setTimeout(() => { throw Error('Sugar grove timeout'); }, 70000);
  const name = 'Palm' + Date.now();
  try {
    const cook = await join(name, undefined, site);
    const picker = await join('Leaf' + Date.now(), undefined, site);
    await Promise.all([cook, picker].map(player => player.walk(center-spacing,z-2.45)));
    // Another visiting player may already have emptied a rack.
    await read(cook.socket,'snapshot',p=>!p.work.some(w=>[west,east].includes(w.object_id)));
    const sap = await cook.act(west,'collect_sap');
    assert.deepEqual(sap.inventory, {palm_sap:1});
    assert.equal(sap.skill_xp.herblore,12);
    const shared = await read(picker.socket,'snapshot');
    assert.ok(shared.work.some(w => w.object_id === west && w.owner === null));
    const blocked = await picker.act(west,'collect_sap');
    assert.deepEqual(blocked.inventory, {});
    await picker.walk(center+spacing,z-2.45);
    assert.deepEqual((await picker.act(east,'collect_sap')).inventory, {palm_sap:1});
    await picker.walk(merchant,z+2.45);
    const sale = read(picker.socket,'player_state');
    picker.send({type:'shop', object_id:trader, order:{item:'palm_sap', buy:false, quantity:1, unit_price:1}});
    assert.deepEqual((await sale).state.inventory,{baht:1});
    await cook.walk(center,z-2.45);
    const sugar = await cook.act(pan,'simmer_sap');
    assert.deepEqual(sugar.inventory,{palm_sugar:1});
    assert.equal(sugar.skill_xp.street_wok,12);
    await cook.walk(center,z+2.45);
    const missing = await cook.act(griddle,'make_sweet_rice');
    assert.deepEqual(missing.inventory,sugar.inventory);
    await cook.walk(center-spacing,z+2.45);
    assert.equal((await cook.act(bins,'scoop_rice')).inventory.sticky_rice,1);
    await cook.walk(center,z+2.45);
    const meal = await cook.act(griddle,'make_sweet_rice');
    assert.deepEqual(meal.inventory,{sweet_rice:1});
    assert.equal(meal.skill_xp.street_wok,34);
    const closed = once(cook.socket,'close');
    cook.socket.close();
    await closed;
    const back = await join(name,cook.cookie,site);
    assert.deepEqual(back.state.inventory,meal.inventory);
    assert.equal(back.state.skill_xp.street_wok,34);
    back.send({type:'toggle_run'});
    await back.walk(exit,z);
    const energy = async () => (await read(back.socket,'snapshot')).players.find(p=>p.id===back.id).run.energy;
    const before = await energy();
    assert.ok(before < 100);
    const update = read(back.socket,'player_state');
    back.send({type:'restore_energy',item_id:'sweet_rice'});
    const {state} = await update;
    assert.deepEqual(state.inventory,{});
    assert.match(state.journal.at(-1),/eat Sweet Rice/);
    assert.equal(await energy(),100);
    console.log(site,'Both racks, shared depletion, ingredient checks, 12 Herblore XP, 34 Cooking XP, reconnect and eating on the road passed.');
  } finally {
    clearTimeout(timer);
    closePlayers();
  }
}

await check('sugar_grove', -64, 256, 4, -61.5, -42);
await check('palm_lane', -437, -640, 3.3, -433.7, -415);
