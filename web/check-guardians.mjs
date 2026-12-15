import { ticketFor } from './test-login.mjs';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { WebSocket } from 'ws';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const sockets=[];
const timer=setTimeout(()=>{throw Error('Guardian Court timeout');},65000);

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
async function join(name,cookie) {
  const ticket=await ticketFor(origin,name,cookie);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const send=message=>socket.send(JSON.stringify(message));
  send({type:'join',start:'guardians',ticket:ticket.ticket});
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
  return {socket,state,walk,act,cookie:ticket.cookie};
}
const name='Jade'+Date.now();
try {
  const a=await join(name);
  const b=await join('Indigo'+Date.now());
  // An immediate rerun may inherit the previous pair of lit lamps.
  await read(a.socket,'snapshot',p=>!p.work.some(w=>w.interaction_id==='light_guardian'));
  await Promise.all([a.walk(-37.35,-1.78),b.walk(-32.65,-1.78)]);
  assert.equal((await a.act('jade_yak','light_guardian')).skill_xp.firemaking,14);
  const lit=w=>w.interaction_id==='light_guardian' && w.owner===null && w.remaining>0;
  await read(b.socket,'snapshot',p=>p.work.some(w=>lit(w)&&w.object_id==='jade_yak'));
  await a.walk(-30,-.2);
  const bless=()=>a.act('lotus-altar','twin_blessing');
  const early=await bless();
  assert.match(early.journal.at(-1),/both guardian lamps/);
  assert.equal(early.skill_xp.prayer||0,0);
  assert.equal((await b.act('indigo_yak','light_guardian')).skill_xp.firemaking,14);
  await read(a.socket,'snapshot',p=>p.work.filter(lit).length===2);
  b.socket.close();
  assert.equal((await bless()).skill_xp.prayer,46);
  assert.equal((await a.act('lotus-altar','pray')).skill_xp.prayer,64);
  a.socket.close();
  await once(a.socket,'close');
  const saved=(await join(name,a.cookie)).state.skill_xp;
  assert.equal(saved.prayer,64);
  assert.equal(saved.firemaking,14);
  console.log('Shared lamps, shrine requirements, normal prayer and saved XP passed.');
} finally {
  clearTimeout(timer);
  for(const socket of sockets) socket.close();
}
