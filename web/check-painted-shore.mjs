// Run on the isolated preview with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';
import { api } from './test-login.mjs';

const timer=setTimeout(()=>{throw Error('Painted Shore timeout');},65000);
try {
  const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
  const {name,cookie}=await api(origin,'demo',{});
  const angler=await join(name,cookie,'painted_shore');
  const walker=await join('Strand'+Date.now(),undefined,'salt_gardens');
  const before=angler.state;
  await walker.walk(-123,383);
  await walker.walk(-112,385);
  await walker.walk(-103,389);
  await walker.act('shore_net_1','borrow_fine_net');
  const denied=await walker.act('shore_net_1','catch_anchovy');
  assert.match(denied.journal.at(-1),/level 15 Fishing/);
  await angler.walk(-103,385);
  await angler.act('shore_net_0','borrow_fine_net');
  const watching=read(walker.socket,'snapshot',p=>p.work.some(w=>w.object_id==='shore_net_0'&&w.owner===angler.id));
  const caught=await angler.act('shore_net_0','catch_anchovy');
  await watching;
  assert.equal(caught.skill_xp.fishing,before.skill_xp.fishing+40);
  assert.equal(caught.inventory.anchovy,1);
  await angler.walk(-112,385.2);
  const meal=await angler.act('shore_rack','cook_anchovy');
  assert.equal(meal.inventory.dish_anchovy,1);
  assert.equal(meal.skill_xp.street_wok,before.skill_xp.street_wok+55);
  await angler.walk(-115,385);
  const paid=read(angler.socket,'player_state');
  angler.send({type:'shop',object_id:'shore_trader',
    order:{item:'dish_anchovy',quantity:1,buy:false,unit_price:9}});
  const state=(await paid).state;
  assert.equal(state.inventory.baht,before.inventory.baht+9);
  assert.equal(state.inventory.dish_anchovy,undefined);
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.inventory.baht,state.inventory.baht);
  assert.equal(saved.state.skill_xp.fishing,caught.skill_xp.fishing);
  assert.equal(saved.state.skill_xp.street_wok,meal.skill_xp.street_wok);
  console.log('Salt Gardens approach, both jetties, shared catch, drying rack, trade and reconnect passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
