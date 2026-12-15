import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

assert.ok(process.env.SIAMSCAPE_WEB_PORT);
const timer = setTimeout(() => { throw Error('Route test timed out'); }, 60000);
const move = (player,x,z) => player.send({type:'move_to',destination:[x,0,z]});
const at = (packet,player) => packet.players.find(p=>p.id===player.id)?.position;
try {
  const [walker,stop,redirect,warp,...travellers] = await Promise.all(
    Array.from({length:16},(_,i)=>join('Route '+i,undefined,'hatyai')));
  let last, tick;
  const intervals = [];
  walker.socket.on('message', bytes=>{
    const packet=JSON.parse(bytes);
    if(packet.type!=='snapshot') return;
    const now=performance.now();
    if(last!==undefined) {
      assert.equal(packet.tick,tick+1);
      intervals.push(now-last);
    }
    last=now;
    tick=packet.tick;
  });
  await read(walker.socket,'snapshot');
  [stop,redirect,warp,...travellers].forEach((player,i)=>move(player,-512+i,-628));
  const local=walker.walk(-128,517);
  await read(walker.socket,'snapshot');
  stop.send({type:'stop_walking'});
  warp.send({type:'teleport',city:'bagan'});
  const redirected=redirect.walk(-128,520);
  const stopped=at(await read(stop.socket,'snapshot'),stop);
  await Promise.all([local,redirected,...travellers.map(player=>
    read(player.socket,'snapshot',packet=>at(packet,player)[2]<521))]);
  for(let i=0;i<5;i++) {
    const packet=await read(walker.socket,'snapshot');
    assert.deepEqual(at(packet,stop),stopped);
    assert.deepEqual(at(packet,redirect),[-128,0,520]);
    assert.deepEqual(at(packet,walker),[-128,0,517]);
    assert.deepEqual(at(await read(warp.socket,'snapshot'),warp),[-512,0,-628]);
  }
  console.log('16 walkers, stop, redirect and teleport passed. Snapshot gaps (ms)',
    {samples:intervals.length,max:Math.round(Math.max(...intervals))});
} finally {
  clearTimeout(timer);
  closePlayers();
}
