// Requires an isolated world and SIAMSCAPE_ACCOUNTS_DB containing "test".
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timeout=setTimeout(()=>{throw Error('Saved places check timed out')},40000);
const name='Map'+Date.now();
const send=(p,edit)=>p.send({type:'bookmark',edit});
async function update(p,edit){
  const response=read(p.socket,'player_state');
  send(p,edit);
  return (await response).state.bookmarks??[];
}
async function rejoin(p){
  const closed=once(p.socket,'close');
  p.socket.close();
  await closed;
  return join(name,p.cookie);
}

try {
  const owner=await join(name,undefined,'buffalo');
  const viewer=await join('View'+Date.now(),undefined,'buffalo');
  const label='Secret harvest';
  let snapshots=0;
  viewer.socket.on('message',bytes=>{
    const msg=JSON.parse(bytes);
    if(msg.type==='snapshot') snapshots++;
    assert.ok(!bytes.toString().includes(label));
  });
  const [first]=await update(owner,{kind:'save',slot:0,name:label,point:[0,12]});
  assert.deepEqual(first,{name:label,slot:0,point:[-128,-320]});
  await owner.walk(-128,-318);
  send(owner,{kind:'save',slot:0,name:'Replace'});
  send(owner,{kind:'remove',expected:{...first,name:'Stale'}});
  send(owner,{kind:'save',slot:6,name:'Outside'});
  const both=await update(owner,{kind:'save',slot:5,name:' Kitchen '});
  assert.deepEqual(both,[first,{slot:5,name:'Kitchen',point:[-128,-318]}]);
  assert.ok(snapshots>0);
  const theirs=await update(viewer,{kind:'save',slot:0,name:'Meadow'});
  assert.deepEqual(theirs.map(b=>b.name),['Meadow']);
  const back=await rejoin(owner);
  assert.deepEqual(back.state.bookmarks,both);
  back.send({type:'teleport',city:'bagan'});
  await read(back.socket,'snapshot',m=>m.players.some(p=>p.id===back.id && p.position[0]<-500));
  back.send({type:'teleport_to',point:first.point});
  await read(back.socket,'snapshot',m=>m.players.some(p=>p.id===back.id && p.position[0]===-128 && p.position[2]===-320));
  assert.deepEqual(await update(back,{kind:'remove',expected:first}),[both[1]]);
  assert.deepEqual((await rejoin(back)).state.bookmarks,[both[1]]);
  console.log('Private slots, server positions, stale edits, reconnects and return from Bagan passed.');
} finally {
  clearTimeout(timeout);
  closePlayers();
}
