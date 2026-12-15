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
async function join(prefix,start='bangkok',previous,displayName){
  const name=displayName??previous?.name??prefix+Date.now().toString().slice(-8);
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
    if(['whisper','whisper_unavailable','speech','rally','following','ignore_notice'].includes(packet.type))events.push(packet);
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

  const request=(actor,packet,type)=>{
    const pending=actor.wait(type);
    actor.send(packet);
    return pending;
  };
  async function leave(actor) {
    const closed=once(actor.socket,'close');
    actor.socket.close();
    await closed;
  }
  const twin=await join('','bangkok',undefined,next.name);
  assert.equal(twin.name,next.name);
  const following=await request(next,{type:'follow',player_id:a.id},'following');
  assert.deepEqual(following.leader,[a.id,a.name]);
  const stopped=next.wait('following');
  const changedList=a.wait('player_state');
  const notice=await request(a,{type:'ignore',player_id:next.id},'ignore_notice');
  assert.equal(notice.ignored,next.id);
  assert.equal((await stopped).leader,null);
  const expected=[{name:next.name,slot:1}];
  assert.deepEqual((await changedList).state.ignored,expected);
  assert.ok(!witness.events.some(p=>p.type==='ignore_notice'));
  await leave(next);
  await leave(a);
  const owner=await join('','bangkok',a), blocked=await join('','bangkok',next);
  assert.deepEqual(owner.state.ignored,expected);
  assert.equal(blocked.state.ignored,undefined);
  assert.notEqual(blocked.id,next.id);
  const proof=witness.wait('speech');
  blocked.send({type:'say',text:'hidden'});
  assert.equal((await proof).player_id,blocked.id);
  const mark=witness.wait('rally');
  blocked.send({type:'rally',point:[0,12]});
  assert.equal((await mark).player_id,blocked.id);
  const publicReply=owner.wait('speech');
  twin.send({type:'say',text:'visible'});
  const visible=await publicReply;
  assert.deepEqual(visible,{type:'speech',player_id:twin.id,player_name:twin.name,text:'visible'});
  blocked.send({type:'follow',player_id:owner.id});
  await delay(980);
  await request(blocked,{type:'whisper',player_id:owner.id,text:'hidden'},'whisper_unavailable');
  await request(owner,{type:'whisper',player_id:blocked.id,text:'hidden'},'whisper_unavailable');
  assert.deepEqual(owner.events.map(p=>p.type),['speech','whisper_unavailable']);
  assert.ok(!blocked.events.some(p=>p.type==='following'));
  const duplicate=await request(owner,{type:'ignore',player_id:blocked.id},'ignore_notice');
  assert.match(duplicate.text,/already ignored/);
  await leave(blocked);
  await delay(250);
  const cleared=await request(owner,{type:'unignore',slot:1},'player_state');
  assert.equal(cleared.state.ignored,undefined);
  const returned=await join('','bangkok',next);
  const heard=owner.wait('speech');
  returned.send({type:'say',text:'back'});
  assert.equal((await heard).player_id,returned.id);
  await leave(twin);
  await delay(250);
  const offline=await request(owner,{type:'ignore',player_id:twin.id},'player_state');
  assert.deepEqual(offline.state.ignored,expected);
  const twinBack=await join('','bangkok',twin);
  const seen=witness.wait('speech');
  twinBack.send({type:'say',text:'still hidden'});
  assert.equal((await seen).player_id,twinBack.id);
  await delay(150);
  assert.ok(!owner.events.some(e=>e.text==='still hidden'));
  console.log('Saved ignores passed matching names, chat, rally, follow cancellation, private replies, redaction, reconnects and offline removal.');
} finally {
  for(const socket of sockets) socket.close();
  clearTimeout(timeout);
}
