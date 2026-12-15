// Visual fixture for hit testing overlapping nameplates on a disposable world.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';
import { WebSocket } from 'ws';
import { ticketFor } from './test-login.mjs';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const sockets=[];
const timeout=setTimeout(()=>{throw Error('Crowd preview timed out');},165000);

async function visitor(name) {
  const {ticket}=await ticketFor(origin,name);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const send=packet=>socket.send(JSON.stringify(packet));
  const ready=new Promise(resolve=>{
    let id;
    socket.on('message',bytes=>{
      const packet=JSON.parse(bytes);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type==='welcome'){
        id=packet.player_id;
        send({type:'move_to',destination:[-35,0,-1.9]});
      }
      if(packet.type==='snapshot' && packet.players.some(p=>p.id===id &&
        Math.hypot(p.position[0]+35,p.position[2]+1.9)<.08)) resolve();
    });
  });
  send({type:'join',ticket,start:'guardians'});
  await ready;
  return send;
}
try {
  const [first,second]=await Promise.all(['Ploy','Arun','Kanya','Chai'].map(visitor));
  console.log('Visitors on the lotus mosaic at '+origin+'/?start=guardians');
  for(let i=0;i<15;i++){
    first({type:'say',text:'Meet at the lotus?'});
    second({type:'say',text:'I can see both lamps.'});
    await delay(9000);
  }
} finally {
  clearTimeout(timeout);
  for(const socket of sockets) socket.close();
}
