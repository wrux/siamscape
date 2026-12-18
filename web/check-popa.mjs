// Run on an isolated preview with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Popa Stair timeout');},75000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const visitor=await join(name,cookie,'popa');
  const witness=await join('Hill'+Date.now(),undefined,'popa');
  const before=visitor.state;
  await witness.walk(-391,-653);
  await visitor.walk(-391,-653);
  await visitor.walk(-411.4,-656);
  await visitor.act('popa_gold_0','borrow_pickaxe');
  const gated=await visitor.act('popa_gold_0','mine_gold');
  assert.match(gated.journal.at(-1),/level 40 Mining/);
  assert.equal(gated.inventory.gold,undefined);
  await visitor.walk(-399,-653);
  const sale=read(visitor.socket,'player_state');
  visitor.send({type:'shop',object_id:'popa_buyer',
    order:{buy:true,item:'gold_leaf',quantity:1,unit_price:31}});
  const bought=(await sale).state;
  assert.equal(bought.inventory.gold_leaf,1);
  assert.equal(bought.inventory.baht,before.inventory.baht-31);
  await visitor.walk(-391,-653);
  await visitor.walk(-391,-659);
  const half=await read(witness.socket,'snapshot',p=>p.players.some(v=>v.id===visitor.id));
  assert.equal(half.players.find(v=>v.id===visitor.id).position[1],6);
  await visitor.walk(-391,-666.5);
  const top=await read(witness.socket,'snapshot',p=>p.players.some(v=>v.id===visitor.id));
  assert.equal(top.players.find(v=>v.id===visitor.id).position[1],12);
  const offering=await visitor.act('popa_leaf','gild_shrine');
  assert.equal(offering.skill_xp.prayer,before.skill_xp.prayer+42);
  assert.equal(offering.inventory.gold_leaf,undefined);
  await read(witness.socket,'snapshot',p=>p.work.some(w=>w.object_id==='popa_leaf' && w.owner===null));
  await visitor.walk(-391,-645);
  await visitor.walk(-391.5,-631.7);
  await visitor.act('popa_tamarind_1','borrow_hatchet');
  const cut=await visitor.act('popa_tamarind_1','cut_tamarind');
  assert.equal(cut.skill_xp.woodcraft,before.skill_xp.woodcraft+38);
  assert.equal(cut.inventory.tamarind_log,1);
  const closed=once(visitor.socket,'close');
  visitor.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.skill_xp.prayer,offering.skill_xp.prayer);
  assert.equal(saved.state.inventory.tamarind_log,1);
  console.log('Mining gate, leaf merchant, stair heights, shared gilding, tamarind and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
