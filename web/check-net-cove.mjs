// Use a separate preview database with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';
import { api } from './test-login.mjs';

const timer=setTimeout(()=>{throw Error('Lift Net Cove timeout');},65000);
try {
  const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
  const {name,cookie}=await api(origin,'demo',{});
  const angler=await join(name,cookie,'net_cove');
  const watcher=await join('Cove'+Date.now(),undefined,'net_cove');
  const before=angler.state;
  await watcher.walk(-111.34,434);
  await watcher.act('cove_net_1','borrow_fine_net');
  const denied=await watcher.act('cove_net_1','catch_anchovy');
  assert.match(denied.journal.at(-1),/level 15 Fishing/);
  await angler.walk(-114.12,425);
  await angler.act('cove_net_0','borrow_fine_net');
  const north=p=>p.work.find(w=>w.object_id==='cove_net_0');
  const watching=read(watcher.socket,'snapshot',p=>north(p)?.owner===angler.id);
  const caught=await angler.act('cove_net_0','catch_anchovy');
  assert.ok(north(await watching).remaining>0);
  const recovery=await read(watcher.socket,'snapshot',p=>north(p)?.owner===null);
  assert.ok(north(recovery).remaining>0);
  assert.ok(!recovery.work.some(w=>w.object_id==='cove_net_1'));
  assert.equal(caught.skill_xp.fishing,before.skill_xp.fishing+40);
  assert.equal(caught.inventory.anchovy,(before.inventory.anchovy||0)+1);
  await angler.walk(-122,430.2);
  const meal=await angler.act('cove_rack','cook_anchovy');
  assert.equal(meal.inventory.dish_anchovy,(before.inventory.dish_anchovy||0)+1);
  assert.equal(meal.skill_xp.street_wok,before.skill_xp.street_wok+55);
  await read(watcher.socket,'snapshot',p=>!north(p));
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.inventory.dish_anchovy,meal.inventory.dish_anchovy);
  assert.equal(saved.state.skill_xp.fishing,caught.skill_xp.fishing);
  console.log('Both nets, level gate, shared lift and recovery, drying and saved catch passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
