import { ticketFor } from './test-login.mjs';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { WebSocket } from 'ws';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const sockets=[];
const timer=setTimeout(()=>{throw Error('Southern road timeout');},95000);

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
