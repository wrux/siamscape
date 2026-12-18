// Run against an isolated test database after starting the browser preview.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{ throw Error('Sesame test timed out'); },75000);
const name='Sesame'+Date.now();
const west='sesame_0_west', east='sesame_0_east';
try {
  const cook=await join(name,undefined,'palm_lane');
  const neighbour=await join('Pods'+Date.now(),undefined,'palm_lane');
  await Promise.all([cook,neighbour].map(p=>p.walk(-436.5,-650.3)));
  const work=p=>p.work.find(w=>w.object_id===west);
  const observed=read(neighbour.socket,'snapshot',p=>work(p)?.owner===cook.id);
  const seeds=await cook.act(west,'pick_sesame');
  await observed;
  assert.deepEqual(seeds.inventory,{sesame:1});
  assert.equal(seeds.skill_xp.herblore,8);
  const harvested=await read(neighbour.socket,'snapshot',p=>work(p)?.owner===null);
  assert.ok(!harvested.work.some(w=>w.object_id===east));
  const returned=read(neighbour.socket,'snapshot',p=>!work(p));
  assert.deepEqual((await neighbour.act(west,'pick_sesame')).inventory,{});
  await neighbour.walk(-432.5,-650.3);
  assert.deepEqual((await neighbour.act(east,'pick_sesame')).inventory,{sesame:1});
  await cook.walk(-437,-637.55);
  assert.deepEqual((await cook.act('lane_griddle','toast_sesame')).inventory,seeds.inventory);
  await cook.walk(-440.3,-642.45);
  await cook.act('lane_west','collect_sap');
  await cook.walk(-437,-642.45);
  assert.deepEqual((await cook.act('lane_pan','simmer_sap')).inventory,{sesame:1,palm_sugar:1});
  await cook.walk(-437,-637.55);
  const sweet=await cook.act('lane_griddle','toast_sesame');
  assert.deepEqual(sweet.inventory,{sesame_brittle:1});
  assert.equal(sweet.skill_xp.street_wok,36);
  assert.equal(sweet.skill_xp.herblore,20);
  const closed=once(cook.socket,'close');
  cook.socket.close();
  await closed;
  const back=await join(name,cook.cookie,'palm_lane');
  assert.deepEqual(back.state.inventory,sweet.inventory);
  assert.equal(back.state.skill_xp.street_wok,36);
  back.send({type:'toggle_run'});
  await back.walk(-415,-640);
  const energy=async()=> (await read(back.socket,'snapshot')).players.find(p=>p.id===back.id).run.energy;
  assert.ok(await energy()<100);
  const ate=read(back.socket,'player_state');
  back.send({type:'restore_energy',item_id:'sesame_brittle'});
  assert.deepEqual((await ate).state.inventory,{});
  assert.equal(await energy(),100);
  await returned;
  await neighbour.walk(-436.5,-650.3);
  assert.deepEqual((await neighbour.act(west,'pick_sesame')).inventory,{sesame:2});
  console.log('Sesame harvest, shared bed states, regrowth, ingredients, XP, persistence and eating passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
