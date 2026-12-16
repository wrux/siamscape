// Use an isolated Laravel test database with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { api } from './test-login.mjs';
import { join, read, closePlayers } from './test-players.mjs';

const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const timer = setTimeout(() => { throw Error('Temple herb check timed out'); }, 65000);
try {
  const {name, cookie} = await api(origin, 'demo');
  const player = await join(name, cookie, 'bagan');
  const visitor = await join('Bud' + Date.now(), undefined, 'temple');
  const initial = player.state.skill_xp.herblore;
  await visitor.walk(-17.5, -2);
  const ginger = 'wat_flower-pot_7';
  const locked = await visitor.act(ginger, 'pick_ginger');
  assert.match(locked.journal.at(-1), /level 8 Herblore/);
  assert.deepEqual(locked.inventory, {});
  await player.walk(-517, -631);
  await player.act('clay_south', 'dig_clay');
  await player.walk(-516.6, -641);
  const jars = await player.act('tablet_kiln', 'fire_jar');
  assert.equal(jars.inventory.clay_jar, 2);
  assert.equal(jars.inventory.red_clay, undefined);
  assert.equal(jars.skill_xp.crafting, player.state.skill_xp.crafting + 16);
  console.log('Bagan clay, two empty jars and the first herb level gate passed.');
  const travel = async (x,z) => {
    player.send({type:'teleport_to', point:[x,z]});
    await read(player.socket,'snapshot', p=>p.players.some(a=>a.id===player.id &&
      Math.hypot(a.position[0]-x,a.position[2]-z)<0.05));
  };
  await travel(-17.5,-2);
  const busy = read(visitor.socket,'snapshot', p=>p.work.some(w=>w.object_id===ginger && w.owner===player.id));
  const result = player.act(ginger,'pick_ginger');
  await busy;
  const picked = await result;
  assert.equal(picked.inventory.herb_ginger,1);
  assert.equal(picked.skill_xp.herblore,initial+8);
  await read(visitor.socket,'snapshot', p=>p.work.some(w=>w.object_id===ginger && w.owner===null));
  const early = await player.act(ginger,'pick_ginger');
  assert.deepEqual(early.inventory,picked.inventory);
  await player.walk(-18.2,-5);
  const paste = await player.act('medicine','prepare_ginger');
  assert.equal(paste.inventory.jar_ginger,1);
  assert.equal(paste.inventory.clay_jar,1);
  assert.equal(paste.skill_xp.herblore,initial+38);
  const missing = await player.act('medicine','prepare_ginger');
  assert.deepEqual(missing.inventory,paste.inventory);
  assert.equal(missing.skill_xp.herblore,initial+38);
  await player.walk(-17.5,-9);
  await player.act('wat_flower-pot_6','pick_lemongrass');
  await player.walk(-18.2,-5);
  const oil = await player.act('medicine','prepare_lemongrass');
  assert.equal(oil.inventory.jar_lemongrass,1);
  assert.equal(oil.inventory.clay_jar,undefined);
  assert.equal(oil.skill_xp.herblore,initial+91);
  console.log('Shared harvest, missing ingredient, paste and oil passed.');
  await travel(2,13);
  const sale = read(player.socket,'shop');
  const update = read(player.socket,'player_state');
  player.send({type:'shop',object_id:'da_supplies',order:{item:'clay_jar',quantity:1,buy:true,unit_price:4}});
  assert.match((await sale).notice,/Bought/);
  const purchased = (await update).state;
  assert.equal(purchased.inventory.clay_jar,1);
  assert.equal(purchased.inventory.baht,oil.inventory.baht-4);
  const closed = once(player.socket,'close');
  player.socket.close();
  await closed;
  const back = await join(name,cookie,'temple');
  assert.equal(back.state.skill_xp.herblore,initial+91);
  assert.deepEqual(back.state.inventory,purchased.inventory);
  console.log('Da’s jar sale and private harvest progress survived reconnect.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
