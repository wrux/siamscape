// Run against an isolated preview. Cross both lips of the Shell Bay sandbar.
import { once } from 'node:events';
import assert from 'node:assert/strict';
import { closePlayers, join, read } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Shell Bay timeout'); }, 80000);
try {
  const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const angler=await join(name,cookie,'shell_bay');
  const guest=await join('Reef'+Date.now(),undefined,'shell_bay');
  const walkers=[angler,guest];
  for (const [x,z] of [[-82,341], [-82,337], [-82,341], [-103,341]]) {
    await Promise.all(walkers.map(player => player.walk(x,z)));
  }
  const snapshot = await read(walkers[0].socket, 'snapshot');
  for (const {id} of walkers) {
    const [x,,z] = snapshot.players.find(p => p.id === id).position;
    assert.ok(Math.hypot(x+103,z-341)<.1);
  }
  console.log('Both players crossed Shell Bay and reached the village beach together.');
  const before=angler.state;
  const spot='bay_pot_north';
  await Promise.all(walkers.map(p=>p.walk(-94,335.7)));
  await guest.act(spot,'borrow_crab_pot');
  assert.match((await guest.act(spot,'catch_mud_crab')).journal.at(-1),/level 40 Fishing/);
  await angler.act(spot,'borrow_crab_pot');
  const watching=read(guest.socket,'snapshot',p=>p.work.some(w=>w.object_id===spot&&w.owner===angler.id));
  const caught=await angler.act(spot,'catch_mud_crab');
  assert.equal(caught.inventory.mud_crab,1,caught.journal.at(-1));
  await watching;
  await angler.walk(-98.5,337);
  const meal=await angler.act('bay_hearth','cook_mud_crab');
  assert.equal(meal.inventory.dish_mud_crab,1,meal.journal.at(-1));
  await angler.walk(-104,343.2);
  const sale=read(angler.socket,'player_state');
  angler.send({type:'shop',object_id:'bay_cook',
    order:{item:'dish_mud_crab',quantity:1,buy:false,unit_price:17}});
  assert.equal((await sale).state.inventory.baht,before.inventory.baht+17);
  await angler.walk(-97,348.3);
  const second=await angler.act('bay_pot_south','catch_mud_crab');
  assert.equal(second.inventory.mud_crab,1,second.journal.at(-1));
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.inventory.baht,before.inventory.baht+17);
  assert.equal(saved.state.skill_xp.fishing,before.skill_xp.fishing+180);
  assert.equal(saved.state.skill_xp.street_wok,before.skill_xp.street_wok+120);
  console.log('Both crab jetties, shared work, Cooking, sale and saved XP passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
