import { ticketFor } from './test-login.mjs';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { WebSocket } from 'ws';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const sockets=[];
const timer=setTimeout(()=>{throw Error('Southern road timeout');},150000);

function read(socket,type,accept=()=>true) {
  return new Promise(resolve=>{
    function receive(bytes) {
      const packet=JSON.parse(bytes);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type===type && accept(packet)) {
        socket.off('message',receive);
        resolve(packet);
      }
    }
    socket.on('message',receive);
  });
}
async function join(name,cookie,start='mill_bend') {
  const ticket=await ticketFor(origin,name,cookie);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const send=message=>socket.send(JSON.stringify(message));
  send({type:'join',start,ticket:ticket.ticket});
  const {player_id,state}=await read(socket,'welcome');
  async function walk(x,z) {
    send({type:'move_to',destination:[x,0,z]});
    let last;
    for(let i=0;i<150;i++){
      const packet=await read(socket,'snapshot');
      last=packet.players.find(p=>p.id===player_id).position;
      if(Math.hypot(last[0]-x,last[2]-z)<.05) return;
    }
    assert.fail('Could not reach '+[x,z]+' from '+last);
  }
  async function act(object_id,interaction_id) {
    send({type:'interact',object_id,interaction_id});
    return (await read(socket,'player_state')).state;
  }
  return {socket,state,walk,act,send,id:player_id,cookie:ticket.cookie};
}
const name='Wheel'+Date.now();
try {
  const kiteName='Star'+Date.now();
  const west=await join(kiteName,undefined,'kite_meadow');
  const east=await join('Ribbon'+Date.now(),undefined,'kite_meadow');
  assert.equal((await west.act('fon','accept_kite')).quest_steps.kite_fair,0);
  assert.match((await west.act('fon','finish_kite')).journal.at(-1),/Launch a star/);
  for(const actor of [west,east]){
    await actor.walk(5,128);
    await read(actor.socket,'snapshot',p=>!p.work.some(w=>w.object_id==='kite_paper'));
    assert.equal((await actor.act('kite_paper','lift_paper')).inventory.saa_paper,1);
    await actor.walk(-4.8,128.5);
    await read(actor.socket,'snapshot',p=>!p.work.some(w=>w.object_id==='kite_bamboo'));
    assert.equal((await actor.act('kite_bamboo','cut_bamboo')).inventory.bamboo,1);
    await actor.walk(2.7,126);
    const bound=await actor.act('kite_table','bind_kite');
    assert.deepEqual(bound.inventory,{paper_kite:1});
    assert.equal(bound.skill_xp.fletching,24);
    await actor.walk(-2.4,124);
  }
  const flight=await west.act('kite_west','fly_kite');
  assert.equal(flight.quest_steps.kite_fair,1);
  assert.equal(flight.skill_xp.agility,18);
  assert.ok(!flight.inventory.paper_kite);
  const shared=await read(east.socket,'snapshot');
  assert.ok(shared.work.some(w=>w.object_id==='kite_west' && w.owner===null && w.remaining>15));
  const blocked=await east.act('kite_west','fly_kite');
  assert.match(blocked.journal.at(-1),/Try again/);
  assert.equal(blocked.inventory.paper_kite,1);
  await east.walk(2.4,123);
  assert.equal((await east.act('kite_east','fly_kite')).skill_xp.agility,18);
  const reward=await west.act('fon','finish_kite');
  assert.equal(reward.completions.kite_fair,1);
  assert.equal(reward.inventory.baht,14);
  assert.equal(reward.skill_xp.fletching,60);
  const gone=once(west.socket,'close');
  west.socket.close();
  await gone;
  const returned=await join(kiteName,west.cookie,'kite_meadow');
  assert.equal(returned.state.completions.kite_fair,1);
  assert.equal(returned.state.skill_xp.fletching,60);
  assert.equal((await returned.act('fon','accept_kite')).quest_steps.kite_fair,0);
  // Compare both clients at one server tick after rejoining in mid-flight.
  const syncTick=(await read(returned.socket,'snapshot')).tick+5;
  const [late,watcher]=await Promise.all([returned,east].map(actor=>
    read(actor.socket,'snapshot',p=>p.tick>=syncTick)));
  assert.equal(late.tick,watcher.tick);
  const reel=(snapshot,id)=>snapshot.work.find(w=>w.object_id===id);
  for(const id of ['kite_west','kite_east']){
    assert.ok(reel(late,id)?.remaining>0);
    assert.equal(reel(late,id).remaining,reel(watcher,id).remaining);
  }
  assert.ok(reel(late,'kite_west').remaining<reel(late,'kite_east').remaining);
  const landed=await read(returned.socket,'snapshot',p=>!reel(p,'kite_west'));
  assert.ok(reel(landed,'kite_east')?.remaining>0);
  console.log('Rejoining mid-flight restored both reel timers with independent landings.');
  console.log('Kite Meadow workshop, shared flight, occupied reel, saved quest and replay passed.');

  const a=await join(name), b=await join('Net'+Date.now());
  async function checkCatchGesture(actor, unlocked) {
    actor.send({type:'emote',kind:'reel',yaw:0.5});
    let observed=false;
    for(let n=0;n<6;n++){
      const snapshot=await read(b.socket,'snapshot');
      const player=snapshot.players.find(p=>p.id===actor.id);
      if(!player)continue;
      observed=true;
      if(!unlocked)assert.equal(player.gesture,undefined);
      if(unlocked && player.gesture?.kind==='reel')return;
    }
    assert.ok(observed && !unlocked,'Unexpected gesture visibility for Big catch');
  }
  await checkCatchGesture(a,false);
  const keeper=(who,action)=>who.act('lek_mill',action);
  const raise=(who,bank)=>who.act('mill_'+bank,'raise_net');
  await read(a.socket,'snapshot',p=>!p.work.some(w=>w.interaction_id==='raise_net'));
  await Promise.all([a.walk(2,254), b.walk(4,252)]);
  assert.equal((await keeper(a,'accept_catch')).quest_steps.mill_catch,0);
  assert.match((await keeper(a,'deliver_catch')).journal.at(-1),/Raise a net/);
  await a.walk(4,252);
  const catchOne=await raise(a,'north');
  assert.equal(catchOne.inventory.river_prawn,1);
  assert.equal(catchOne.quest_steps.mill_catch,1);
  assert.equal(catchOne.skill_xp.fishing,18);
  const snapshot=await read(b.socket,'snapshot');
  assert.ok(snapshot.work.some(w=>w.object_id==='mill_north' && w.owner===null));
  const busy=await raise(b,'north');
  assert.match(busy.journal.at(-1),/Try again/);
  assert.ok(!busy.inventory.river_prawn);
  await b.walk(4,258);
  assert.equal((await raise(b,'south')).skill_xp.fishing,18);
  await a.walk(2,254);
  const paid=await keeper(a,'deliver_catch');
  assert.equal(paid.completions.mill_catch,1);
  assert.ok(paid.journal.includes('Unlocked gesture: Big catch'));
  await checkCatchGesture(a,true);
  assert.equal(paid.inventory.baht,7);
  assert.ok(!paid.inventory.river_prawn);
  assert.equal(paid.skill_xp.fishing,44);
  // A completed dialogue no longer offers delivery. The server ignores a replay.
  a.socket.send(JSON.stringify({type:'interact',object_id:'lek_mill',interaction_id:'deliver_catch'}));
  await read(a.socket,'snapshot');
  a.socket.close();
  await once(a.socket,'close');
  const back=await join(name,a.cookie);
  assert.equal(back.state.completions.mill_catch,1);
  assert.equal(back.state.skill_xp.fishing,44);
  assert.equal(back.state.inventory.baht,7);
  await back.walk(2,254);
  assert.equal((await keeper(back,'accept_catch')).quest_steps.mill_catch,0);
  await checkCatchGesture(back,true);
  console.log('Quest gesture lock, nearby playback and saved unlock during replay passed.');
  await back.walk(4,252);
  await read(back.socket,'snapshot',p=>!p.work.some(w=>w.object_id==='mill_north'));
  assert.equal((await raise(back,'north')).quest_steps.mill_catch,1);
  await back.walk(2,254);
  const repeat=await keeper(back,'deliver_catch');
  assert.equal(repeat.completions.mill_catch,2);
  assert.equal(repeat.journal.filter(line=>line==='Unlocked gesture: Big catch').length,1);
  assert.equal(repeat.skill_xp.fishing,88);
  assert.equal(repeat.inventory.baht,14);
  await back.walk(-2,253);
  const order={item:'river_tea',quantity:2,buy:true,unit_price:6};
  const receipt=read(back.socket,'shop');
  back.socket.send(JSON.stringify({type:'shop',object_id:'mill_cart',order}));
  const supplies=(await read(back.socket,'player_state')).state;
  assert.match((await receipt).notice,/Bought 2/);
  assert.equal(supplies.inventory.baht,2);
  assert.equal(supplies.inventory.river_tea,2);
  console.log('Mill Bend shared recovery, independent nets, repeat rewards and reconnect passed.');

  const saltName='Salt'+Date.now();
  const cook=await join(saltName,undefined,'salt_gardens');
  const visitor=await join('Dike'+Date.now(),undefined,'salt_gardens');
  await Promise.all([cook.walk(-132,384),visitor.walk(-139,382.5)]);
  assert.equal((await cook.act('mook','accept_salt')).quest_steps.salt_order,0);
  assert.match((await cook.act('mook','deliver_cracker')).journal.at(-1),/Gather the salt/);
  await cook.walk(-139,382.5);
  const crystals=await cook.act('salt_east','collect_salt');
  assert.equal(crystals.inventory.sea_salt,1);
  assert.equal(crystals.skill_xp.mining,14);
  assert.equal(crystals.quest_steps.salt_order,1);
  const empty=await visitor.act('salt_east','collect_salt');
  assert.match(empty.journal.at(-1),/Try again/);
  assert.ok(!empty.inventory.sea_salt);
  await Promise.all([visitor.walk(-148,385.5),cook.walk(-138,385.5)]);
  const [otherBasket,rice]=await Promise.all([
    visitor.act('salt_west','collect_salt'),cook.act('salt_rice','scoop_rice')
  ]);
  assert.equal(otherBasket.inventory.sea_salt,1);
  assert.equal(rice.inventory.sticky_rice,1);
  await cook.walk(-134,383);
  const toasted=await cook.act('salt_stove','toast_cracker');
  assert.deepEqual(toasted.inventory,{rice_cracker:1});
  assert.equal(toasted.skill_xp.street_wok,24);
  assert.equal(toasted.quest_steps.salt_order,2);
  const closed=once(cook.socket,'close');
  cook.socket.close();
  await closed;
  const resumed=await join(saltName,cook.cookie,'salt_gardens');
  assert.equal(resumed.state.quest_steps.salt_order,2);
  assert.deepEqual(resumed.state.inventory,{rice_cracker:1});
  await resumed.walk(-132,384);
  const supplied=await resumed.act('mook','deliver_cracker');
  assert.equal(supplied.completions.salt_order,1);
  assert.deepEqual(supplied.inventory,{baht:12});
  assert.equal(supplied.skill_xp.street_wok,56);
  assert.equal((await resumed.act('mook','accept_salt')).quest_steps.salt_order,0);
  console.log('Salt Gardens shared harvest, cooking, saved order, delivery and restart passed.');
} finally {
  clearTimeout(timer);
  for(const socket of sockets) socket.close();
}
