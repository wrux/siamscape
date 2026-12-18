// Run on an isolated preview with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Jade Pass timeout');},75000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const maker=await join(name,cookie,'jade_pass');
  const rival=await join('Jade'+Date.now(),undefined,'jade_pass');
  const before=maker.state;
  await maker.walk(5,-519);
  assert.match((await maker.act('jade_loom','weave_mantle')).journal.at(-1), /need Jade Scale/);
  await maker.walk(4.5,-524);
  const sale=read(maker.socket,'player_state');
  maker.send({type:'shop',object_id:'pass_silk',
    order:{buy:true,item:'river_silk',quantity:1,unit_price:9}});
  const bought=(await sale).state;
  assert.equal(bought.inventory.river_silk,1);
  assert.equal(bought.inventory.baht,before.inventory.baht-9);
  await Promise.all([maker,rival].map(async p=>{
    await p.walk(0,-536);
    await p.walk(0,-548);
    await p.walk(-2.3,-548);
  }));
  const object_id='jade_west', interaction_id='challenge_jade';
  const reward=read(maker.socket,'player_state',p=>p.state.inventory.jade_scale===1);
  const observed=read(rival.socket,'snapshot',p=>p.work.some(w=>
    w.object_id===object_id && w.owner===maker.id && w.bout));
  maker.send({type:'interact',object_id,interaction_id});
  await observed;
  assert.equal((await rival.act(object_id,interaction_id)).inventory.jade_scale,undefined);
  const won=(await reward).state;
  assert.equal(won.skill_xp.warden,(before.skill_xp.warden??0)+18);
  assert.equal(won.skill_xp.vitality,before.skill_xp.vitality+18);
  await read(rival.socket,'snapshot',p=>p.work.some(w=>w.object_id===object_id && w.owner===null));
  assert.match((await rival.act(object_id,interaction_id)).journal.at(-1), /Try again/);
  await maker.walk(0,-534);
  await maker.walk(5,-519);
  const woven=await maker.act('jade_loom','weave_mantle');
  assert.equal(woven.inventory.naga_mantle,1);
  assert.equal(woven.inventory.river_silk,undefined);
  assert.equal(woven.inventory.jade_scale,undefined);
  assert.equal(woven.skill_xp.crafting,before.skill_xp.crafting+38);
  maker.send({type:'set_worn',item_id:'naga_mantle',worn:true});
  const equipped=(await read(maker.socket,'player_state')).state;
  assert.ok(equipped.worn.includes('naga_mantle'));
  await read(rival.socket,'snapshot',p=>p.players.some(v=>
    v.id===maker.id && v.worn?.includes('naga_mantle')));
  const closed=once(maker.socket,'close');
  maker.socket.close();
  await closed;
  const saved=await join(name,cookie);
  assert.ok(saved.state.worn.includes('naga_mantle'));
  assert.equal(saved.state.skill_xp.warden,won.skill_xp.warden);
  console.log('Silk purchase, arch, exclusive encounter, shared recovery, weaving and saved mantle passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
