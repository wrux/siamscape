// Run on the isolated test preview. Earn the level through real station work.
import { ticketFor } from './test-login.mjs';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { WebSocket } from 'ws';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const name='Lotus'+Date.now();
const timer=setTimeout(()=>{throw Error('Prayer training timed out');},65000);
let socket;
function send(message) {
  socket.send(JSON.stringify(message));
}
function read(type,match=()=>true) {
  return new Promise(resolve=>{
    function receive(bytes) {
      const packet=JSON.parse(bytes);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type===type && match(packet)){
        socket.off('message',receive);
        resolve(packet);
      }
    }
    socket.on('message',receive);
  });
}
async function join(cookie) {
  const ticket=await ticketFor(origin,name,cookie);
  socket=new WebSocket('ws://'+host+'/world',{origin});
  await once(socket,'open');
  const ready=read('welcome');
  send({type:'join',ticket:ticket.ticket});
  return {...await ready,cookie:ticket.cookie};
}
async function apply(message){
  const changed=read('player_state');
  send(message);
  return (await changed).state;
}
try {
  const actor=await join();
  const arrived=read('snapshot',packet=>packet.players.some(p=>p.id===actor.player_id && p.position[0]===-30));
  send({type:'teleport_to',point:[-30,-0.2]});
  await arrived;
  const goal=await apply({type:'set_goal',skill:'prayer',level:4});
  assert.deepEqual(goal.training_goal,['prayer',4,0]);
  for(let i=1;i<=17;i++){
    const state=await apply({type:'interact',object_id:'lotus-altar',interaction_id:'pray'});
    assert.equal(state.skill_xp.prayer,i*18);
    const notices=state.journal.filter(line=>line==='Unlocked Tiger Spirit');
    assert.equal(notices.length,i<16?0:1);
  }
  const selected=await apply({type:'combat',input:{kind:'prayer',id:'tiger'}});
  assert.equal(selected.quick_prayer,'tiger');
  const closed=once(socket,'close');
  socket.close();
  await closed;
  const saved=await join(actor.cookie);
  assert.equal(saved.state.quick_prayer,'tiger');
  assert.deepEqual(saved.state.unread_unlocks,['prayer:tiger']);
  const reviewed=await apply({type:'read_unlocks',keys:['prayer:tiger']});
  assert.equal(reviewed.unread_unlocks,undefined);
  assert.deepEqual(reviewed.skill_xp,saved.state.skill_xp);
  assert.deepEqual(reviewed.journal,saved.state.journal);
  const reviewedClose=once(socket,'close');
  socket.close();
  await reviewedClose;
  const restored=await join(actor.cookie);
  assert.equal(restored.state.unread_unlocks,undefined);
  assert.equal(restored.state.quick_prayer,'tiger');
  assert.equal(saved.state.skill_xp.prayer,306);
  assert.equal(saved.state.journal.filter(line=>line==='Unlocked Tiger Spirit').length,1);
  const next=await apply({type:'set_goal',skill:'prayer',level:5});
  assert.deepEqual(next.training_goal,['prayer',5,306]);
  const settings={visible:true,source:{skill:'prayer'},position:'left',size:'compact',mute_drops:true};
  const counter=await apply({type:'set_xp_hud',settings});
  assert.deepEqual(counter.xp_hud,settings);
  assert.deepEqual(counter.training_goal,next.training_goal);
  const cleared=await apply({type:'set_goal',skill:null,level:0});
  assert.equal(cleared.training_goal,undefined);
  assert.deepEqual(cleared.xp_hud,settings);
  console.log('Prayer unlock, unread and reviewed reconnects, saved selection, next level goal and independent XP counter passed.');
} finally {
  clearTimeout(timer);
  socket?.close();
}
