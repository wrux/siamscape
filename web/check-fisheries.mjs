// Run with the isolated test database and demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Fisheries check timed out');},65000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const start='jetty_silver_barb';
  const angler=await join(name,cookie,start);
  const guest=await join('Fish'+Date.now(),undefined,start);
  const spot='fish_silver_barb_0', other='fish_silver_barb_1';
  const cast='catch_silver_barb';
  const initial=angler.state;
  const rice=initial.inventory.sticky_rice;
  await Promise.all([angler,guest].map(p=>p.walk(-232.5,-408)));
  await guest.act(spot,'borrow_rod');
  const gated=await guest.act(spot,cast);
  assert.match(gated.journal.at(-1),/level 5 Fishing/);
  if(!initial.inventory.rod) {
    const noRod=await angler.act(spot,cast);
    assert.match(noRod.journal.at(-1),/Bamboo Rod/);
    await angler.act(spot,'borrow_rod');
  }
  const job=(p,id)=>p.work.find(w=>w.object_id===id);
  const busy=p=>job(p,spot)?.owner===angler.id;
  angler.send({type:'interact',object_id:spot,interaction_id:cast,repeat:true});
  const queued=job(await read(guest.socket,'snapshot',busy),spot);
  assert.equal(queued.gathering.total,3);
  await angler.walk(-233.5,-410);
  await read(guest.socket,'snapshot',p=>!job(p,spot));
  await angler.walk(-232.5,-408);
  const first=await angler.act(spot,cast);
  assert.equal(first.inventory.sticky_rice,rice-1);
  assert.equal(first.inventory.rod,1);
  assert.equal(first.skill_xp.fishing,initial.skill_xp.fishing+20);
  assert.equal(first.inventory.silver_barb,1);
  await read(guest.socket,'snapshot',p=>job(p,spot)?.owner===null);
  const denied=await angler.act(spot,cast);
  assert.equal(denied.inventory.sticky_rice,rice-1);
  await angler.walk(-232.5,-412);
  const second=angler.act(other,cast);
  await read(guest.socket,'snapshot',p=>job(p,spot)?.owner===null && job(p,other)?.owner===angler.id);
  assert.equal((await second).inventory.silver_barb,2);
  await angler.walk(-233.5,-414);
  const bait=await angler.act('bait_silver_barb','scoop_rice');
  assert.equal(bait.inventory.sticky_rice,rice-1);
  await angler.walk(-234.25,-410);
  angler.send({type:'interact',object_id:'grill_silver_barb',interaction_id:'cook_silver_barb',repeat:true});
  const cooked=(await read(angler.socket,'player_state',p=>p.state.inventory.dish_silver_barb===(initial.inventory.dish_silver_barb??0)+2)).state;
  assert.equal(cooked.inventory.silver_barb,undefined);
  assert.equal(cooked.skill_xp.street_wok,initial.skill_xp.street_wok+80);
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const again=await join(name,cookie,start);
  assert.equal(again.state.inventory.rod,1);
  assert.equal(again.state.inventory.dish_silver_barb,cooked.inventory.dish_silver_barb);
  assert.equal(again.state.skill_xp.fishing,initial.skill_xp.fishing+40);
  console.log('Fishing gates, bait, interrupted cast, paired spots, cooking batch and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
