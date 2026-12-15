// Use only a disposable local preview. Messages stay between synthetic clients.
import { ticketFor } from './test-login.mjs';
import { WebSocket } from 'ws';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';

const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const timeout=setTimeout(()=>{throw Error('Chat test timed out');},35000);
const sockets=[];
async function join(prefix,start='bangkok',previous){
  const name=previous?.name??prefix+Date.now().toString().slice(-8);
  const ticket=await ticketFor(origin,name,previous?.cookie);
  const socket=new WebSocket(origin.replace('http:','ws:')+'/world',{origin});
  sockets.push(socket);
  const events=[];
  const send=packet=>socket.send(JSON.stringify(packet));
  const wait=type=>new Promise(resolve=>{
    function receive(raw){
      const packet=JSON.parse(raw);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type===type){socket.off('message',receive);resolve(packet);}
    }
    socket.on('message',receive);
  });
  socket.on('message',raw=>{
    const packet=JSON.parse(raw);
    if(['whisper','whisper_unavailable','speech'].includes(packet.type))events.push(packet);
    else assert.ok(!raw.toString().includes('ChatTestSecret'));
  });
  await once(socket,'open');
  const welcome=wait('welcome');
  send({type:'join',ticket:ticket.ticket,start});
  const {player_id:id,state}=await welcome;
  return {name,socket,send,wait,events,id,state,cookie:ticket.cookie};
}
try{
  const a=await join('Kwan'), b=await join('Chai'), witness=await join('Anan'), far=await join('Dao','hatyai');
  const msg={type:'whisper',player_id:b.id,text:' ChatTestSecret\n one ',peer_name:'fake',outgoing:false};
  const first=Promise.all([a.wait('whisper'),b.wait('whisper'),far.wait('whisper_unavailable')]);
  far.send(msg);
  a.send(msg);
  a.send({type:'say',text:'too soon'});
  a.send(msg);
  const [sent,received]=await first;
  assert.deepEqual(sent,{type:'whisper',peer_id:b.id,peer_name:b.name,text:'ChatTestSecret one',outgoing:true});
  assert.deepEqual(received,{...sent,peer_id:a.id,peer_name:a.name,outgoing:false});
  b.send({type:'teleport',city:'hatyai'});
  let snapshot;
  do {snapshot=await b.wait('snapshot');}while(!snapshot.players.some(p=>p.id===far.id));
  const reply=a.wait('whisper');
  b.send({...msg,player_id:a.id,text:'ChatTestSecret two'});
  assert.equal((await reply).text,'ChatTestSecret two');
  const changed=b.wait('player_state');
  b.send({type:'set_private_chat',enabled:false});
  assert.equal((await changed).state.private_chat_off,true);
  await delay(980);
  const rejected=a.wait('whisper_unavailable');
  a.send(msg);
  await rejected;
  assert.deepEqual(a.events.map(m=>m.type),['whisper','whisper','whisper_unavailable']);
  assert.equal(b.events.length,2);
  assert.deepEqual(witness.events,[]);
  assert.deepEqual(far.events.map(m=>m.type),['whisper_unavailable']);
  const closed=once(b.socket,'close');
  b.socket.close();
  await closed;
  const next=await join('Chai','bangkok',b);
  assert.equal(next.state.private_chat_off,true);
  assert.notEqual(next.id,b.id);
  const enabled=next.wait('player_state');
  next.send({type:'set_private_chat',enabled:true});
  await enabled;
  await delay(980);
  const stale=a.wait('whisper_unavailable');
  a.send(msg);
  await stale;
  assert.deepEqual(next.events,[]);
  console.log('Whispers passed sender identity, bystander isolation, range, travel, shared cooldown, privacy, saves and stale recipient checks.');
} finally {
  for(const socket of sockets) socket.close();
  clearTimeout(timeout);
}
