// Run with the isolated test database and demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Tools check timed out');},65000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const player=await join(name,cookie,'temple');
  const spectator=await join('Tools'+Date.now(),undefined,'temple');
  const buy=async(item,unit_price)=>{
    const receipt=read(player.socket,'shop');
    const updated=read(player.socket,'player_state');
    player.send({type:'shop',object_id:'counter_forged',order:{item,quantity:1,buy:true,unit_price}});
    assert.match((await receipt).notice,/Bought 1/);
    return (await updated).state;
  };
  await player.walk(-23,2.4);
  assert.equal((await buy('forged_pickaxe',12)).inventory.forged_pickaxe,1);
  const tools=await buy('forged_hatchet',12);
  assert.equal(tools.inventory.baht,2476);
  await player.walk(-22.6,10);
  const job=p=>p.work.find(w=>w.object_id==='ore-rock');
  const active=p=>job(p)?.owner===player.id;
  const paid=read(player.socket,'player_state',p=>p.state.inventory.copper===21);
  player.send({type:'interact',object_id:'ore-rock',interaction_id:'mine',repeat:true});
  const first=job(await read(player.socket,'snapshot',active));
  const other=job(await read(spectator.socket,'snapshot',active));
  assert.equal(first.work_ms,2250);
  assert.equal(first.work_ms,other.work_ms);
  assert.equal(first.gathering.total,3);
  assert.equal((await paid).state.skill_xp.mining,8518);
  const recovery=job(await read(spectator.socket,'snapshot',p=>job(p)?.owner===null));
  assert.ok(recovery.remaining>5 && recovery.remaining<=5.41);
  const next=job(await read(spectator.socket,'snapshot',active));
  assert.equal(next.work_ms,first.work_ms);
  assert.equal(next.gathering.completed,1);
  await player.walk(-24,11);
  const closed=once(player.socket,'close');
  player.socket.close();
  await closed;
  const again=await join(name,cookie,'paddies');
  assert.equal(again.state.inventory.forged_hatchet,1);
  assert.equal(again.state.inventory.forged_pickaxe,1);
  assert.equal(again.state.inventory.copper,21);
  await again.walk(-7.5,-205);
  const harvested=await again.act('trail_tamarind_1','cut_tamarind');
  assert.equal(harvested.inventory.tamarind_log,1);
  assert.equal(harvested.skill_xp.woodcraft,18338);
  assert.equal(harvested.inventory.hatchet,undefined);
  await again.walk(-9.5,-205);
  const burned=await again.act('trail_tamarind_3','burn_tamarind');
  assert.equal(burned.skill_xp.firemaking,4560);
  assert.equal(burned.inventory.tamarind_log,undefined);
  // A buyer can visit every seller from its corresponding city arrival.
  for (const [city,tier,x,z] of [
    ['ayutthaya','tempered',0,-110],
    ['sukhothai','inlaid',-128,-243],
    ['lamphun','folded',-256,-366],
    ['chiang-mai','blue',-256,-466],
    ['chiang-rai','meteor',-128,-622],
    ['luang-prabang','temple',128,-492],
  ]) {
    again.send({type:'teleport',city});
    await read(again.socket,'snapshot',p=>p.players.some(v=>v.id===again.id &&
      Math.hypot(v.position[0]-x,v.position[2]-z)<7));
    await again.walk(x,z);
    again.send({type:'shop',object_id:'counter_'+tier});
    const opened=await read(again.socket,'shop');
    assert.equal(opened.notice,'',city);
  }
  console.log('All seven tool counters reachable.');
  console.log('Tool purchases, timed rounds, spectator clocks, recovery, reconnect, Tamarind and hearth passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
