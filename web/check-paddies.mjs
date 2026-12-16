// Run against an isolated test database with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Paddy check timed out');},55000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const player=await join(name,cookie,'buffalo');
  const other=await join('Rice'+Date.now(),undefined,'buffalo');
  await Promise.all([player,other].map(p=>p.walk(-125.5,-322)));
  const refused=await other.act('buffalo_boon','feed_baht');
  assert.equal(refused.dialogue_steps,undefined);
  const start=player.state.dialogue_steps?.feed_baht??0;
  const lines=new Set();
  for(let i=1;i<=5;i++) {
    const result=await player.act('buffalo_boon','feed_baht');
    assert.equal(result.inventory.baht,player.state.inventory.baht-i);
    assert.equal(result.dialogue_steps.feed_baht,start+i);
    lines.add(result.journal.at(-1));
  }
  assert.equal(lines.size,4);
  const closed=once(player.socket,'close');
  player.socket.close();
  await closed;
  const again=await join(name,cookie,'buffalo');
  assert.equal(again.state.dialogue_steps.feed_baht,start+5);
  assert.equal(again.state.inventory.baht,player.state.inventory.baht-5);
  console.log('Boon declined an empty pack, cycled four lines and remembered five coins.');
  const plot='paddy_-231_-640_0';
  await Promise.all([again,other].map(p=>p.walk(-118.3,-322.34)));
  const job=p=>p.work.find(w=>w.object_id===plot);
  const picked=other.act(plot,'pick_rice');
  await read(again.socket,'snapshot',p=>job(p)?.owner===other.id);
  const before=again.state.inventory.sticky_rice??0;
  assert.equal((await again.act(plot,'pick_rice')).inventory.sticky_rice??0,before);
  assert.equal((await picked).inventory.sticky_rice,1);
  await read(again.socket,'snapshot',p=>job(p)?.owner===null);
  const regrown=read(again.socket,'snapshot',p=>!job(p));
  assert.equal((await again.act(plot,'pick_rice')).inventory.sticky_rice??0,before);
  await again.walk(-118.3,-317.66);
  assert.equal((await again.act('paddy_-231_-640_2','pick_rice')).inventory.sticky_rice,before+1);
  await other.walk(-130.5,-323);
  const fed=await other.act('buffalo_bend','feed_buffalo');
  assert.equal(fed.inventory.sticky_rice??0,0);
  await regrown;
  await other.walk(-118.3,-322.34);
  assert.equal((await other.act(plot,'pick_rice')).inventory.sticky_rice,1);
  console.log('Shared harvest, independent plots, feeding and regrowth passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
