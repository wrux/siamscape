import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Grove encounter timeout');},65000);
try {
  const a=await join('Stripe'+Date.now(),undefined,'carvers');
  const b=await join('Jade'+Date.now(),undefined,'carvers');
  await Promise.all([a,b].map(player=>player.walk(-281.35,-384)));
  const object_id='tiger_east', interaction_id='challenge_tiger';
  a.send({type:'interact',object_id,interaction_id});
  await read(b.socket,'snapshot',p=>p.work.some(w=>w.object_id===object_id&&w.owner===a.id&&w.bout));
  const rejected=await b.act(object_id,interaction_id);
  assert.ok(!rejected.inventory.tiger_seal);
  const {state}=await read(a.socket,'player_state',p=>p.state.inventory.tiger_seal===1);
  assert.equal(state.skill_xp.warden,15);
  assert.equal(state.skill_xp.vitality,15);
  assert.equal(state.skill_xp.muay_thai,45);
  await read(b.socket,'snapshot',p=>p.work.some(w=>w.object_id===object_id&&w.owner===null));
  assert.match((await b.act(object_id,interaction_id)).journal.at(-1), /Try again/);
  await a.walk(-281,-386);
  await a.act('mulberry_0','borrow_hatchet');
  await read(a.socket,'snapshot',p=>!p.work.some(w=>w.object_id==='mulberry_0'));
  assert.equal((await a.act('mulberry_0','cut_mulberry')).inventory.mulberry_wood,1);
  await a.walk(-275.65,-387);
  const sash=await a.act('grove_table','bind_tiger');
  assert.equal(sash.inventory.tiger_sash,1);
  assert.ok(!sash.inventory.tiger_seal);
  a.send({type:'set_worn',item_id:'tiger_sash',worn:true});
  assert.deepEqual((await read(a.socket,'player_state')).state.worn,['tiger_sash']);
  await read(b.socket,'snapshot',p=>!p.work.some(w=>w.object_id===object_id));
  b.send({type:'interact',object_id,interaction_id});
  await read(a.socket,'snapshot',p=>p.work.some(w=>w.object_id===object_id&&w.owner===b.id));
  console.log('Shared tiger, XP, sash and respawn passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
