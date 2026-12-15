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
const timeout=setTimeout(()=>{throw Error('Session test timed out');},30000);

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
async function join(ticket, start = "temple") {
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  socket.send(JSON.stringify({type:'join',ticket,name:'Ignored',account_id:'Ignored',start}));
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
async function position(socket, id) {
  const frame = await read(socket,'snapshot');
  return frame.players.find(p => p.id === id).position;
}
async function walk(socket,id,destination) {
  socket.send(JSON.stringify({type:'move_to',destination}));
  for (let i=0;i<100;i++) {
    const p = await position(socket,id);
    if (Math.hypot(p[0]-destination[0],p[2]-destination[2])<0.05) return p;
  }
  assert.fail('Did not arrive at the test destination');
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
  const walked = await walk(socket,packet.player_id,[-26,0,0]);
  if (process.env.SIAMSCAPE_ACCOUNTS_DB) {
    // Wait through a checkpoint while the session is still open.
    const until = Date.now()+2400;
    while (Date.now()<until) await read(socket,'snapshot');
    const query = `$db=new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB'));
      $row=$db->prepare('SELECT last_x,last_z FROM characters WHERE id=?');
      $row->execute([$argv[1]]); echo json_encode($row->fetch(PDO::FETCH_NUM));`;
    const saved=JSON.parse(execFileSync('php',['-r',query,String(first.character_id)],{encoding:'utf8'}));
    assert.ok(Math.hypot(saved[0]-walked[0],saved[1]-walked[2])<0.001);
  }
  // Disconnect well before the next periodic save.
  const finalPosition = await walk(socket,packet.player_id,[-27,0,0]);
  socket.close();
  await once(socket,'close');
  assert.equal((await join(first.ticket)).packet.type,'join_rejected');
  const second=await issue();
  assert.notEqual(second.character_id,first.character_id);
  const stranger=await join(second.ticket,null);
  assert.deepEqual(await position(stranger.socket,stranger.packet.player_id),[0,0,12]);
  assert.deepEqual(stranger.packet.state.flags,{});
  // Only a nearby tailor can change the server-owned outfit. A valid
  // conversation gives us an ordered response after the rejected request.
  const fit = (socket, interaction_id, object_id='stall_08') =>
    socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
  fit(stranger.socket,'wear_jade');
  await walk(stranger.socket,stranger.packet.player_id,[3.65,0,10]);
  fit(stranger.socket,'talk_08');
  assert.equal((await read(stranger.socket,'player_state')).state.outfit,undefined);
  const restored=await issue(first.cookie);
  assert.equal(restored.character_id,first.character_id);
  const resumed=await join(restored.ticket,null);
  assert.deepEqual(resumed.packet.state,state);
  assert.deepEqual(await position(resumed.socket,resumed.packet.player_id),finalPosition);
  for (const [choice,expected] of [
    ['jade','outfit-jade'],['marigold','outfit-marigold'],
    ['wayfarer',undefined],['lotus','outfit-lotus']
  ]) {
    fit(stranger.socket,'wear_'+choice);
    const changed=await read(stranger.socket,'player_state');
    assert.equal(changed.state.outfit,expected);
    let seen=false;
    for(let i=0;i<10;i++){
      const frame=await read(resumed.socket,'snapshot');
      const other=frame.players.find(p=>p.id===stranger.packet.player_id);
      if(other && other.outfit===expected){seen=true;break;}
    }
    assert.ok(seen,'Observer missed outfit '+choice);
  }
  stranger.socket.close();
  await once(stranger.socket,'close');
  const dressed=await join((await issue(second.cookie)).ticket,null);
  assert.equal(dressed.packet.state.outfit,'outfit-lotus');
  console.log('Outfit distance, changes, observer snapshots, reset and persistence passed.');
  resumed.socket.close();
  await once(resumed.socket,'close');
  const override=await join((await issue(first.cookie)).ticket,'canal');
  assert.deepEqual(await position(override.socket,override.packet.player_id),[43,0,0]);
  assert.deepEqual(override.packet.state,state);
  console.log('Saved position, district override and separate profile spawns passed.');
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
