import { api } from './test-login.mjs';
import { WebSocket } from 'ws';
import { once } from 'node:events';
import assert from 'node:assert/strict';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin='http://'+host;
const sockets=[];
const timer=setTimeout(()=>{throw Error('Test character timeout');},20000);
async function enter(device='',start='exchange') {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{
    origin,cookie:device,'content-type':'application/json'
  },body:'{}'});
  assert.equal(response.status,200);
  const cookies=response.headers.getSetCookie().map(c=>c.split(';')[0]);
  const cookie=cookies.find(c=>c.startsWith('siam_session_'));
  const browser=cookies.find(c=>c.startsWith('siam_demo_'));
  assert.ok(cookie && browser);
  const account=await response.json();
  const ticket=await api(origin,'ticket',account,cookie);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const request=(message,kind)=>new Promise(resolve=>{
    function receive(raw){
      const packet=JSON.parse(raw);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type===kind){socket.off('message',receive);resolve(packet);}
    }
    socket.on('message',receive);
    socket.send(JSON.stringify(message));
  });
  const {state,player_id}=await request({type:'join',ticket:ticket.ticket,start},'welcome');
  return {state,player_id,id:ticket.character_id,cookie,browser,account,socket,request};
}

try {
  assert.equal((await api(origin,'session')).test_saved,false);
  const first=await enter();
  assert.equal(first.state.inventory.baht,2500);
  assert.equal(Object.keys(first.state.inventory).length,16);
  assert.equal(Object.keys(first.state.skill_xp).length,21);
  assert.ok(Object.values(first.state.skill_xp).every(xp=>xp>83));
  assert.deepEqual(new Set(first.state.pack_slots),new Set(Object.keys(first.state.inventory)));
  await api(origin,'ticket',{...first.account,name:'Someone Else'},first.cookie,403);
  await api(origin,'demo',{},first.cookie,409);
  const trade=await first.request({type:'market',object_id:'exchange_counter',
    order:{kind:'list',item:'holy_basil',quantity:1,price:2}},'market');
  assert.match(trade.notice,/cannot trade/);
  const wear=(who,item_id,worn=true)=>who.request({type:'set_worn',item_id,worn},'player_state');
  for(const item_id of ['river_sash','baht']){
    first.socket.send(JSON.stringify({type:'set_worn',item_id,worn:true}));
  }
  assert.deepEqual((await wear(first,'boxing_wraps')).state.worn,['boxing_wraps']);
  assert.deepEqual((await wear(first,'basket')).state.worn,['boxing_wraps','basket']);
  const {state}=await first.request({type:'interact',object_id:'exchange_counter',interaction_id:'sort_goods'},'player_state');
  assert.equal(state.inventory.holy_basil,31);
  const closed=once(first.socket,'close');
  first.socket.close();
  await closed;
  await api(origin,'logout',{},first.cookie);
  assert.equal((await api(origin,'session',{},first.browser)).test_saved,true);
  assert.equal((await api(origin,'session')).test_saved,false);
  const second=await enter();
  assert.notEqual(first.id,second.id);
  assert.equal(second.state.inventory.holy_basil,30);
  const resumed=await enter(first.browser);
  assert.equal(first.id,resumed.id);
  assert.deepEqual(resumed.state,state);
  async function seeGear(expected){
    for(let i=0;i<15;i++){
      const [raw]=await once(second.socket,'message');
      const packet=JSON.parse(raw);
      const actor=packet.players?.find(p=>p.id===resumed.player_id);
      if(!actor || (actor.worn??[]).length!==expected.length)continue;
      assert.deepEqual(actor.worn??[],expected);
      assert.equal(actor.inventory,undefined);
      return;
    }
    assert.fail('Nearby player did not see equipment change');
  }
  await seeGear(['boxing_wraps','basket']);
  await wear(resumed,'basket',false);
  await seeGear(['boxing_wraps']);
  const removed=(await wear(resumed,'boxing_wraps',false)).state;
  await seeGear([]);
  assert.deepEqual(removed.inventory,state.inventory);
  assert.deepEqual(removed.pack_slots,state.pack_slots);
  console.log('Owned equipment, saved gear, nearby changes and removal passed.');
  const distant=await enter('','hatyai');
  const replies=[];
  for(const actor of [second,resumed,distant]){
    actor.socket.on('message',raw=>{
      if(JSON.parse(raw).type==='comparison') replies.push(actor.player_id);
    });
  }
  const compare={type:'compare',player_id:second.player_id};
  distant.socket.send(JSON.stringify(compare));
  second.socket.send(JSON.stringify(compare));
  const result=await resumed.request(compare,'comparison');
  assert.deepEqual(Object.keys(result).sort(),['levels','name','player_id','type']);
  assert.equal(result.player_id,second.player_id);
  assert.equal(result.name,'Mali Test');
  assert.deepEqual(Object.keys(result.levels).sort(),Object.keys(second.state.skill_xp).sort());
  assert.equal(Object.values(result.levels).reduce((sum,n)=>sum+n,0),601);
  for(let i=0;i<6;i++) await once(distant.socket,'message');
  assert.deepEqual(replies,[resumed.player_id]);
  console.log('Nearby comparison, private replies and range checks passed.');
  console.log('Test login, inventory, XP, exchange isolation, independent players and saved progress passed.');
} finally {
  for (const socket of sockets) socket.close();
  clearTimeout(timer);
}
