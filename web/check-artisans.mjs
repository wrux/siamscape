// Run against a disposable Laravel test world with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Artisan check timed out'); }, 50000);
const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
try {
  const response = await fetch(origin + '/api/demo', {
    method:'POST', headers:{origin, 'content-type':'application/json'}, body:'{}'
  });
  assert.equal(response.status, 200);
  const cookie = response.headers.getSetCookie().map(v => v.split(';')[0]).find(v => v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name} = await response.json();
  const maker = await join(name, cookie, 'carvers');
  const visitor = await join('Lek'+Date.now(), undefined, 'carvers');
  const apply = async packet => {
    const changed = read(maker.socket, 'player_state');
    maker.send(packet);
    return (await changed).state;
  };
  const trade = async (object_id, item, unit_price, quantity, buy=true) => {
    const reply = read(maker.socket, 'shop');
    const changed = apply({type:'shop', object_id, order:{item,quantity,buy,unit_price}});
    assert.match((await reply).notice, buy ? /Bought/ : /Sold/);
    return changed;
  };
  await maker.walk(-276,-381.7);
  const loan = await maker.act('grove_inlay','borrow_work_hammer');
  assert.equal(loan.inventory.work_hammer,1);
  const locked = await maker.act('grove_inlay','make_padauk_chest');
  assert.match(locked.journal.at(-1),/level 50 Crafting/);
  assert.deepEqual(locked.inventory,loan.inventory);
  maker.send({type:'teleport_to',point:[-262,-401]});
  await read(maker.socket,'snapshot',p=>p.players.some(a=>a.id===maker.id && a.position[0]===-262));
  assert.equal((await trade('buyer_silver','silver_wire',21,2)).inventory.silver_wire,2);
  maker.send({type:'teleport_to',point:[-276,-381.7]});
  await read(maker.socket,'snapshot',p=>p.players.some(a=>a.id===maker.id && a.position[0]===-276));
  maker.send({type:'interact',object_id:'grove_inlay',interaction_id:'make_silver_thread',repeat:true,rounds:2});
  await read(visitor.socket,'snapshot',p=>p.work.some(w=>w.owner===maker.id && w.interaction_id==='make_silver_thread'));
  const {state} = await read(maker.socket,'player_state',p=>p.state.inventory.silver_thread===2);
  assert.equal(state.skill_xp.crafting,loan.skill_xp.crafting+76);
  assert.equal(state.inventory.work_hammer,1);
  assert.equal(state.inventory.silver_wire,undefined);
  await maker.walk(-274,-383.4);
  const sold = await trade('grove_collector','silver_thread',19,2,false);
  assert.equal(sold.inventory.baht,loan.inventory.baht-4);
  assert.equal(sold.inventory.silver_thread,undefined);
  for (const [item,price] of [['padauk_chest',75],['spirit_mask',131]]) {
    await trade('grove_collector',item,price,1);
    const equipped = await apply({type:'set_worn',item_id:item,worn:true});
    assert.deepEqual(equipped.worn,[item]);
    await read(visitor.socket,'snapshot',p=>p.players.some(a=>a.id===maker.id && a.worn?.[0]===item));
  }
  const gone = once(maker.socket,'close');
  maker.socket.close();
  await gone;
  const back = await join(name,cookie,'carvers');
  assert.deepEqual(back.state.worn,['spirit_mask']);
  assert.equal(back.state.skill_xp.crafting,state.skill_xp.crafting);
  assert.equal(back.state.inventory.padauk_chest,1);
  console.log('Crafting gate, hammer, silver batch, collector, shared back pieces and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
