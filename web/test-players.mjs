import { ticketFor } from './test-login.mjs';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { WebSocket } from 'ws';

assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const sockets=[];
export function closePlayers(){ for(const socket of sockets) socket.close(); }


export function read(socket,type,accept=()=>true) {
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
export async function join(name,cookie,start) {
  const ticket=await ticketFor(origin,name,cookie);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const send=message=>socket.send(JSON.stringify(message));
  send({type:'join',start,ticket:ticket.ticket});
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
  return {socket,state,walk,act,send,id:player_id,cookie:ticket.cookie};
}
