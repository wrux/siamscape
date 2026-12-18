// Run on a disposable preview with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Hat Yai test timed out');},95000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const angler=await join(name,cookie,'jetty_anchovy');
  const witness=await join('Quay'+Date.now(),undefined,'fish_market');
  const clerk=await join('Rail'+Date.now(),undefined,'junction');
  async function browse(player,object_id) {
    const reply=read(player.socket,'shop');
    player.send({type:'shop',object_id});
    return (await reply).notice;
  }
  assert.match(await browse(angler,'inlet_cook'),/closer/);
  await clerk.walk(-132.8,499);
  assert.equal(await browse(clerk,'yard_clerk'),'');
  await clerk.walk(-140,507);
  await clerk.walk(-140,512);
  await clerk.walk(-163,512);
  console.log('Freight office, level crossing and canal bridge passed.');
  const before=angler.state;
  await angler.walk(-86.5,484);
  await angler.act('fish_anchovy_0','borrow_fine_net');
  const catchState=await angler.act('fish_anchovy_0','catch_anchovy');
  assert.equal(catchState.inventory.anchovy,1);
  await angler.walk(-88.4,482);
  const meal=await angler.act('grill_anchovy','cook_anchovy');
  assert.equal(meal.inventory.dish_anchovy,1);
  await angler.walk(-94,490);
  await angler.walk(-94,511);
  await angler.walk(-103,509.4);
  assert.equal(await browse(angler,'inlet_fishmonger'),'');
  await angler.walk(-103,514.5);
  const nearby=await read(witness.socket,'snapshot');
  assert.ok(nearby.players.some(p=>p.id===angler.id));
  const sale=read(angler.socket,'player_state');
  angler.send({type:'shop',object_id:'inlet_cook',
    order:{item:'dish_anchovy',quantity:1,buy:false,unit_price:9}});
  const paid=(await sale).state;
  assert.equal(paid.inventory.baht,before.inventory.baht+9);
  assert.equal(paid.inventory.dish_anchovy,undefined);
  const closed=once(angler.socket,'close');
  angler.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.equal(saved.state.inventory.baht,paid.inventory.baht);
  assert.equal(saved.state.skill_xp.fishing,before.skill_xp.fishing+40);
  assert.equal(saved.state.skill_xp.street_wok,before.skill_xp.street_wok+55);
  console.log('Anchovy jetty, cooking, fish market, proximity, shared street and saved sale passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
