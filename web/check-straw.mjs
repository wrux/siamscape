// Run against an isolated preview. Follow the field walk from Boon to Pim.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Straw Lane timeout');},95000);
try {
  const name='Straw'+Date.now();
  const maker=await join(name,undefined,'buffalo');
  const neighbour=await join('Reed'+Date.now(),undefined,'straw_lane');
  await maker.walk(-125,-325.5);
  await maker.walk(-111,-325.5);
  await maker.walk(-101,-325.5);
  const cane='field_cane_0';
  for (const player of [maker,neighbour]) {
    await player.walk(-105,-322.5);
    assert.equal((await player.act(cane,'borrow_hatchet')).inventory.hatchet,1);
  }
  console.log("Both players reached the stand.");
  const shared=read(neighbour.socket,'snapshot',p=>p.work.some(w=>
    w.object_id===cane && w.owner===maker.id));
  const cut=await maker.act(cane,'cut_bamboo');
  assert.equal(cut.inventory.bamboo,1,cut.journal.at(-1));
  await shared;
  assert.equal((await neighbour.act(cane,'cut_bamboo')).inventory.bamboo,undefined);
  await maker.walk(-101.3,-323.3);
  const woven=await maker.act('field_weaver','weave_basket');
  assert.equal(woven.inventory.basket,1);
  assert.equal(woven.inventory.bamboo,undefined);
  console.log('Boardwalk, shared bamboo, borrowed hatchet and basket weaving passed.');
  for (const [x,z] of [[-100,-321],[-95,-318],[-94,-312],[-94,-306],[-89,-304],[-89,-292],[-84,-290]]) {
    await maker.walk(x,z);
  }
  const sale=read(maker.socket,'player_state');
  maker.send({type:'shop',object_id:'thuriang_trader',
    order:{item:'basket',buy:false,quantity:1,unit_price:6}});
  assert.equal((await sale).state.inventory.baht,6);
  const closed=once(maker.socket,'close');
  maker.socket.close();
  await closed;
  const saved=(await join(name,maker.cookie)).state;
  assert.equal(saved.inventory.baht,6);
  assert.equal(saved.inventory.basket,undefined);
  assert.equal(saved.skill_xp.crafting,24);
  assert.equal(saved.skill_xp.woodcraft,20);
  console.log('Kiln path, basket sale and saved Crafting and Woodcutting XP passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
