// Run on an isolated preview with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Kok valley timeout');},75000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const pilgrim=await join(name,cookie,'works_star_stone');
  const guest=await join('Kok'+Date.now(),undefined,'kok_bank');
  await guest.walk(-125.5,-685);
  guest.send({type:'shop',object_id:'kok_cart'});
  assert.equal((await read(guest.socket,'shop')).notice,'');
  await guest.walk(-128,-663);
  await pilgrim.walk(-123.5,-604.5);
  const sale=read(pilgrim.socket,'player_state');
  pilgrim.send({type:'shop',object_id:'buyer_star_stone',
    order:{buy:true,item:'inlaid_bell',quantity:1,unit_price:49}});
  const bought=(await sale).state;
  assert.equal(bought.inventory.inlaid_bell,1);
  assert.equal(bought.inventory.baht,pilgrim.state.inventory.baht-49);
  const closed=once(pilgrim.socket,'close');
  pilgrim.socket.close();
  await closed;
  const visitor=await join(name,cookie,'chom_thong');
  await visitor.walk(-168,-648);
  const elevation=await read(guest.socket,'snapshot',p=>p.players.some(v=>v.id===visitor.id));
  assert.equal(elevation.players.find(v=>v.id===visitor.id).position[1],3);
  await visitor.walk(-166.2,-654);
  const shared=read(guest.socket,'snapshot',p=>p.work.some(
    w=>w.object_id==='summit_bells' && w.owner===visitor.id));
  const offering=visitor.act('summit_bells','offer_inlaid_bell');
  await shared;
  const result=await offering;
  assert.equal(result.inventory.inlaid_bell,undefined);
  assert.equal(result.skill_xp.prayer,bought.skill_xp.prayer+48);
  await read(guest.socket,'snapshot',p=>p.work.some(
    w=>w.object_id==='summit_bells' && w.owner===null));
  const done=once(visitor.socket,'close');
  visitor.socket.close();
  await done;
  const saved=await join(name,cookie);
  assert.equal(saved.state.skill_xp.prayer,result.skill_xp.prayer);
  assert.equal(saved.state.inventory.inlaid_bell,undefined);
  console.log('Kok cart, bridge, hill elevation, bell purchase, shared shrine and saved Prayer XP passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
