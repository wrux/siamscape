// Use the isolated preview as described in README.md.
import { WebSocket } from 'ws';
import assert from 'node:assert/strict';
import { once } from 'node:events';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin='http://'+host;
const cities={
  bangkok:[0,12], ayutthaya:[0,-114], sukhothai:[-128,-245], lamphun:[-256,-371],
  'chiang-mai':[-256,-466], 'chiang-rai':[-128,-627], bagan:[-512,-628],
  'luang-prabang':[128,-496], sipsongbana:[-128,-758], hatyai:[-128,522]
};
const sockets=[];
const timer=setTimeout(()=>{throw Error('Regional route timeout');},85000);
function read(socket,kind) {
  return new Promise(resolve=>{
    function receive(message) {
      const data=JSON.parse(message);
      assert.notEqual(data.type,'join_rejected');
      if(data.type===kind) {
        socket.off('message',receive);
        resolve(data);
      }
    }
    socket.on('message',receive);
  });
}
async function join(start,cookie='',name='Walk'+Date.now()) {
  const ticket=await fetch(origin+'/api/ticket',{method:'POST',headers:{origin,cookie,'content-type':'application/json'},body:JSON.stringify({name})});
  assert.equal(ticket.status,200);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  socket.send(JSON.stringify({type:'join',ticket:(await ticket.json()).ticket,start}));
  const welcome=await read(socket,'welcome');
  const actor={socket,id:welcome.player_id,name,cookie:ticket.headers.get('set-cookie').split(';')[0]};
  const [x,,z]=await position(actor);
  if(start) assert.deepEqual([x,z],cities[start],start);
  return actor;
}
async function position({socket,id}) {
  const packet=await read(socket,'snapshot');
  return packet.players.find(p=>p.id===id).position;
}
async function walk(actor,x,z,check=()=>{}) {
  actor.socket.send(JSON.stringify({type:'move_to',destination:[x,0,z]}));
  for(let i=0;i<650;i++){
    const point=await position(actor);
    check(point);
    if(Math.hypot(point[0]-x,point[2]-z)<.01)return point;
  }
  assert.fail('Route stopped short of '+[x,z]);
}
async function traverse(actor) {
  let crossed=false;
  await walk(actor,-256,-511,([x,,z])=>{
    if(z>=-479&&z<=-471){crossed=true;assert.ok(Math.abs(x+256)<2.51);}
  });
  assert.ok(crossed);
  await walk(actor,-256,-405);
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.deepEqual(await position(saved),[-256,0,-405]);
  console.log('Crossed Chiang Mai moat, passed the southern gate and resumed in Lamphun.');
}
async function climb(actor) {
  let climbing=false;
  const peak=await walk(actor,128,-518,([,height])=>{if(height>1&&height<9)climbing=true;});
  assert.ok(climbing);
  assert.equal(peak[1],10);
  assert.equal((await walk(actor,128,-496))[1],0);
  console.log('Luang Prabang hill ascent and descent passed.');
}
try {
  const actors={};
  for(const city of Object.keys(cities))actors[city]=await join(city);
  console.log('Ten simultaneous city starts passed.');
  await Promise.all([climb(actors['luang-prabang']),traverse(actors['chiang-mai'])]);
} finally {
  clearTimeout(timer);
  for(const socket of sockets)socket.close();
}
