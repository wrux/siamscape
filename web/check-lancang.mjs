// Use an isolated preview. Independent characters share a garden and bamboo stand.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Lancang test timed out');},80000);
try {
  const name='Cane'+Date.now();
  const maker=await join(name,undefined,'dai_village');
  const picker=await join('Leaf'+Date.now(),undefined,'shade_garden');
  const grower=await join('Rice'+Date.now(),undefined,'dai_village');
  await grower.walk(-80,-784);
  await grower.walk(-75.8,-789);
  const harvest=await grower.act('paddy_-146_-1584_2','pick_rice');
  assert.equal(harvest.inventory.sticky_rice,1);
  console.log('Eastern paddy harvest passed.');
  const walkToTea=p=>p.walk(-163,-752.8);
  const guest=await join('Bush'+Date.now(),undefined,'shade_garden');
  await Promise.all([walkToTea(picker),walkToTea(guest)]);
  const bush='canopy_tea_0_2';
  const picked=await picker.act(bush,'pick_tea');
  assert.equal(picked.skill_xp.herblore,14);
  assert.ok(picked.diary_stamps.includes('pick_tea'));
  assert.deepEqual((await guest.act(bush,'pick_tea')).inventory,{});
  await picker.walk(-165.8,-750);
  const brewed=await picker.act('garden_kettle','brew_tea');
  assert.equal(brewed.inventory.river_tea,2);
  assert.equal(brewed.skill_xp.street_wok,18);
  await picker.walk(-148,-750);
  console.log('Garden gathering, shared recovery and brewing passed.');
  await maker.walk(-89,-763.5);
  const culm='lancang_culm_1';
  assert.equal((await maker.act(culm,'borrow_hatchet')).inventory.hatchet,1);
  assert.equal((await maker.act(culm,'cut_bamboo')).inventory.bamboo,1);
  await maker.walk(-80,-765.85);
  assert.equal((await maker.act('lancang_table','weave_basket')).inventory.basket,1);
  console.log('Bamboo gathering and weaving passed.');
  await maker.walk(-97,-768.9);
  const sale=await maker.act('lancang_fisher','sell_basket');
  assert.equal(sale.inventory.baht,6);
  assert.equal(sale.inventory.basket,undefined);
  await maker.walk(-124,-768);
  const closed=once(maker.socket,'close');
  maker.socket.close();
  await closed;
  const saved=await join(name,maker.cookie);
  assert.equal(saved.state.inventory.baht,6);
  assert.equal(saved.state.skill_xp.crafting,24);
  assert.equal(saved.state.skill_xp.woodcraft,20);
  console.log('Shared tea, hillside descent, bamboo harvest, weaving, basket sale, bridge and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
