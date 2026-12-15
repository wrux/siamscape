// Run against an isolated Laravel-backed preview. Requires Node 22 or later.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { WebSocket } from 'ws';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT || 4173);
const origin='http://'+host;
const name=process.env.SIAMSCAPE_TEST_NAME || 'Session'+Date.now();
const sockets=[];
const timeout=setTimeout(()=>{throw Error('Session test timed out');},18000);

async function issue(cookie='',character=name) {
  const response=await fetch(origin+'/api/ticket',{method:'POST',headers:{
    'content-type':'application/json',origin,cookie},body:JSON.stringify({name:character})});
  assert.equal(response.status,200);
  const credentials=await response.json();
  const header=response.headers.get('set-cookie');
  assert.match(header,/HttpOnly/i);
  assert.match(header,/SameSite=Strict/i);
  return {...credentials,cookie:header.split(';')[0]};
}
async function join(ticket) {
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  socket.send(JSON.stringify({type:'join',ticket,name:'Ignored',account_id:'Ignored',start:'temple'}));
  const [raw]=await once(socket,'message');
  return {socket,packet:JSON.parse(raw)};
}
function read(socket,type){
  return new Promise(resolve=>{
    function receive(raw){
      const packet=JSON.parse(raw);
      if(packet.type===type){
        socket.off('message',receive);
        resolve(packet);
      }
    }
    socket.on('message',receive);
  });
}
try {
  assert.equal((await join()).packet.type,'join_rejected');
  const first=await issue();
  const {socket,packet}=await join(first.ticket);
  assert.equal(packet.type,'welcome');
  const snapshot=await read(socket,'snapshot');
  assert.equal(snapshot.players.find(p=>p.id===packet.player_id).name,name);
  const duplicate=await issue(first.cookie,name.toLowerCase());
  assert.equal(duplicate.character_id,first.character_id);
  assert.match((await join(duplicate.ticket)).packet.reason,/already online/);
  socket.send(JSON.stringify({type:'interact',object_id:'notice_board',interaction_id:'contract'}));
  const {state}=await read(socket,'player_state');
  assert.equal(state.flags.spirit_task,true);
  socket.close();
  await once(socket,'close');
  assert.equal((await join(first.ticket)).packet.type,'join_rejected');
  const second=await issue();
  assert.notEqual(second.character_id,first.character_id);
  const stranger=await join(second.ticket);
  assert.deepEqual(stranger.packet.state.flags,{});
  const restored=await issue(first.cookie);
  assert.equal(restored.character_id,first.character_id);
  assert.deepEqual((await join(restored.ticket)).packet.state,state);
  const alt=await issue(first.cookie,'Alt'+Date.now());
  assert.notEqual(alt.character_id,first.character_id);
  if (process.env.SIAMSCAPE_ACCOUNTS_DB) {
    const artisan=fileURLToPath(new URL('../accounts/artisan',import.meta.url));
    const token=execFileSync('php',[artisan,'game:ticket','--',name],{encoding:'utf8'}).trim();
    const native=await join(token);
    assert.equal(native.packet.type,'welcome');
    assert.notEqual(native.packet.player_id,packet.player_id);
    console.log('Native Artisan ticket accepted alongside browser sessions.');
  }
  console.log('Passed ticket validation, duplicate login, replay, name isolation, progress restoration and alternate characters.');
} finally {
  clearTimeout(timeout);
  for (const socket of sockets) socket.close();
}
