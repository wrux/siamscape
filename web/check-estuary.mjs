// Run against an isolated preview. Visit the Pak Nam crossing with two players.
import { once } from 'node:events';
import assert from 'node:assert/strict';
import { closePlayers, join, read } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Pak Nam timeout'); }, 80000);
try {
  const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const angler=await join(name,cookie,'pak_nam');
  const guest=await join('Estuary'+Date.now(),undefined,'pak_nam');
  const walkers=[angler,guest];
  for (const [x,z] of [[-32,256], [-43,256], [-32,256], [-22,256]]) {
    await Promise.all(walkers.map(player => player.walk(x,z)));
  }
  const snapshot = await read(walkers[0].socket, 'snapshot');
  for (const {id} of walkers) {
    const [x,,z] = snapshot.players.find(p => p.id === id).position;
    assert.ok(Math.hypot(x+22,z-256)<.1);
  }
  console.log('Both players crossed the lower Chao Phraya in both directions.');
  const before=angler.state;
  const spot='estuary_crab_0';
  await Promise.all(walkers.map(p=>p.walk(-22.6,265)));
  await guest.act(spot,'borrow_crab_pot');
  assert.match((await guest.act(spot,'catch_mud_crab')).journal.at(-1),/level 40 Fishing/);
  await angler.act(spot,'borrow_crab_pot');
  const watching=read(guest.socket,'snapshot',p=>p.work.some(w=>w.object_id===spot&&w.owner===angler.id));
  const caught=await angler.act(spot,'catch_mud_crab');
  assert.equal(caught.inventory.mud_crab,1,caught.journal.at(-1));
  await watching;
  await angler.walk(-19.5,260);
  const meal=await angler.act('estuary_hearth','cook_mud_crab');
  assert.equal(meal.inventory.dish_mud_crab,1,meal.journal.at(-1));
  await angler.walk(-22.6,270);
  const second=await angler.act('estuary_crab_1','catch_mud_crab');
  assert.equal(second.inventory.mud_crab,1,second.journal.at(-1));
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.inventory.dish_mud_crab,1);
  assert.equal(saved.state.skill_xp.fishing,before.skill_xp.fishing+180);
  assert.equal(saved.state.skill_xp.street_wok,before.skill_xp.street_wok+120);
  console.log('Both crab jetties, shared work, Cooking and saved XP passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
