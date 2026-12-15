import { ticketFor } from './test-login.mjs';
// Use the isolated preview as described in README.md.
import { WebSocket } from 'ws';
import assert from 'node:assert/strict';
import { once } from 'node:events';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin='http://'+host;
const moduleResponse = await fetch(origin + '/world-link.mjs');
assert.equal(moduleResponse.status, 200);
assert.match(moduleResponse.headers.get('content-type'), /javascript/);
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
  const ticket=await ticketFor(origin,name,cookie);
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  socket.send(JSON.stringify({type:'join',ticket:ticket.ticket,start}));
  const welcome=await read(socket,'welcome');
  const actor={socket,id:welcome.player_id,state:welcome.state,name,cookie:ticket.cookie};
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
async function visibility(viewer, other, expected) {
  const { players } = await read(viewer.socket,'snapshot');
  assert.ok(players.some(p=>p.id===viewer.id),'missing local player');
  assert.equal(players.some(p=>p.id===other.id),expected,
    viewer.name+' observing '+other.name);
}
function requestFollow(actor,player_id) {
  actor.socket.send(JSON.stringify({type:'follow',player_id}));
}
async function follow(actor,leader) {
  requestFollow(actor,leader?.id??null);
  const result=await read(actor.socket,'following');
  assert.equal(result.leader?.[0],leader?.id);
}
async function rejected(actor,leader) {
  let changed=false;
  const listen=msg=>{if(JSON.parse(msg).type==='following')changed=true;};
  actor.socket.on('message',listen);
  requestFollow(actor,leader.id);
  for(let i=0;i<7;i++)await position(actor);
  actor.socket.off('message',listen);
  assert.equal(changed,false);
}
async function traverse(actor, neighbour, follower) {
  await rejected(follower,actor);
  await teleport(follower,'chiang-mai');
  await rejected(follower,follower);
  await follow(follower,actor);
  await rejected(actor,follower);
  let throughGate=false, passedRoad=false;
  const trace=msg=>{
    const m=JSON.parse(msg);
    if(m.type!=='snapshot')return;
    const [x,,z]=m.players.find(p=>p.id===follower.id).position;
    if(z>=-479&&z<=-471)assert.ok(Math.abs(x+256)<2.51);
    if(z < -505)throughGate=true;
    if(z > -440)passedRoad=true;
  };
  follower.socket.on('message',trace);
  await visibility(neighbour,actor,true);
  let crossed=false;
  await walk(actor,-256,-511,([x,,z])=>{
    if(z>=-479&&z<=-471){crossed=true;assert.ok(Math.abs(x+256)<2.51);}
  });
  assert.ok(crossed);
  await visibility(neighbour,actor,false);
  await visibility(actor,neighbour,false);
  await walk(actor,-256,-405);
  await visibility(neighbour,actor,true);
  await visibility(actor,neighbour,true);
  follower.socket.off('message',trace);
  assert.ok(throughGate && passedRoad);
  const [fx,,fz]=await position(follower);
  assert.ok(Math.hypot(fx+256,fz+405)<2.1);
  const stopped=read(follower.socket,'following');
  actor.socket.close();
  await once(actor.socket,'close');
  assert.equal((await stopped).leader,null);
  const saved=await join(null,actor.cookie,actor.name);
  assert.deepEqual(await position(saved),[-256,0,-405]);
  await visibility(neighbour,actor,false);
  await visibility(neighbour,saved,true);
  await follow(follower,saved);
  const walking=read(follower.socket,'following');
  await walk(follower,-256,-410);
  assert.equal((await walking).leader,null);
  await follow(follower,saved);
  await follow(follower,null);
  for(let i=0;i<7;i++)await position(follower);
  await follow(follower,saved);
  const jumped=read(follower.socket,'following');
  await teleport(saved,'bagan');
  assert.equal((await jumped).leader,null);
  assert.ok((await position(follower))[2]>-411);
  console.log('Follow crossed the bridge and chunk seam, and stopped on logout, walk, cancel and teleport.');
  console.log('Arrival, departure and reconnect visibility passed.');
  console.log('Crossed Chiang Mai moat, passed the southern gate and resumed in Lamphun.');
}
async function teleport(actor,city) {
  const [x,z]=cities[city];
  actor.socket.send(JSON.stringify({type:'teleport',city}));
  for(let n=0;n<10;n++){
    const [px,y,pz]=await position(actor);
    if(px===x && pz===z){
      assert.equal(y,0);
      assert.deepEqual(await position(actor),[x,0,z],'movement continued after teleport');
      return;
    }
  }
  assert.fail('Teleport failed for '+city);
}
async function checkGestures() {
  const a=await join('chiang-mai'), b=await join('chiang-mai'), far=await join('hatyai');
  await walk(b,-256,-462);
  // A mark is a transient suggestion. It must never issue movement for a listener.
  const seen = [a,b,far].map(actor=>{
    const arrivals=[];
    actor.socket.on('message',bytes=>{
      const msg=JSON.parse(bytes);
      if(msg.type==='rally' && msg.player_id===a.id) arrivals.push(msg);
    });
    return arrivals;
  });
  const mark=point=>a.socket.send(JSON.stringify({type:'rally',point,player_name:'Impostor'}));
  mark(cities.hatyai);
  mark([-248,-475]); // moat, away from the bridge
  mark([-256,-470]);
  mark([-256,-471]); // cooldown
  for(let i=0;i<6;i++)await position(a);
  assert.equal(seen[0].length,1);
  assert.deepEqual(seen[0][0].point,[-256,-470]);
  assert.equal(seen[0][0].player_name,a.name);
  assert.deepEqual(seen[1],seen[0]);
  assert.deepEqual(seen[2],[]);
  assert.deepEqual(await position(b),[-256,0,-462]);
  console.log('Local meeting marker, blocked ground, cooldown, identity and opt-in travel passed.');
  const send=(kind,toward)=>a.socket.send(JSON.stringify({type:'emote',kind,toward,yaw:1.2}));
  const pose=async viewer=>(await read(viewer.socket,'snapshot')).players.find(p=>p.id===a.id)?.gesture;
  async function expectPose(kind) {
    for(let n=0;n<10;n++){
      const g=await pose(b);
      if(g?.kind===kind)return g;
    }
    assert.fail('Missing gesture '+kind);
  }
  send('wai',a.id);
  send('wai',far.id);
  for(let n=0;n<3;n++)assert.equal(await pose(a),undefined);
  send('wai',b.id);
  const first=await expectPose('wai');
  assert.equal(first.yaw,0);
  await visibility(far,a,false);
  send('wave');
  const later=await pose(b);
  assert.equal(later.kind,'wai');
  assert.ok(later.elapsed>first.elapsed);
  for(let n=0;n<65 && await pose(b);n++){}
  assert.equal(await pose(a),undefined);
  send('wave');
  assert.equal((await expectPose('wave')).yaw,1.2);
  const arriving=await join('chiang-mai');
  const observed=async ()=>(await read(arriving.socket,'snapshot')).players.find(p=>p.id===a.id);
  assert.equal((await observed()).facing,69);
  await walk(a,-256,-465);
  assert.equal((await observed()).facing,0);
  arriving.socket.close();
  assert.equal(await pose(b),undefined);
  send('cheer');
  await expectPose('cheer');
  await teleport(a,'hatyai');
  assert.equal(await pose(a),undefined);
  console.log('Nearby gestures, directed facing, expiry and movement cancellation passed.');
}
async function checkResidentTravel() {
  const actor=await join('hatyai');
  const observer=await join('bangkok');
  const visit=object_id=>actor.socket.send(JSON.stringify({type:'teleport_to_resident',object_id}));
  for(const id of ['unknown','weave_0']){
    visit(id);
    for(let i=0;i<3;i++)assert.deepEqual(await position(actor),[-128,0,522]);
  }
  // Wait until the porter has left the bridge entrance. His position is
  // deliberately absent from a viewer in the southern market.
  while((await read(observer.socket,'snapshot')).npcs.niran[0]<41){}
  assert.equal((await read(actor.socket,'snapshot')).npcs.niran,undefined);
  visit('niran');
  let frame;
  do {frame=await read(actor.socket,'snapshot');} while(!frame.npcs.niran);
  const [x,,z]=frame.players.find(p=>p.id===actor.id).position;
  const [nx,nz]=frame.npcs.niran;
  assert.ok(Math.hypot(x-nx,z-nz)<1.8 && x>38,'expected a landing next to the live porter');
  actor.socket.send(JSON.stringify({type:'interact',object_id:'niran',interaction_id:'talk_niran'}));
  assert.equal((await read(actor.socket,'player_state')).state.quests.petals,'started');
  await visibility(observer,actor,true);
  observer.socket.close();
  actor.socket.close();
  console.log('Distant resident pin reached the live patrol and allowed immediate quest interaction.');
}
async function checkTravel(actors) {
  const actor=actors.hatyai;
  actor.socket.send(JSON.stringify({type:'move_to',destination:[-128,0,500]}));
  for(let n=0;n<3;n++)await position(actor);
  assert.ok((await position(actor))[2]<522,'expected an active walk');
  actor.socket.send(JSON.stringify({type:'stop_walking'}));
  for(let n=0;n<3;n++)await position(actor);
  const stopped=await position(actor);
  assert.ok(stopped[2]>500,'stopped before reaching destination');
  for(let n=0;n<5;n++)assert.deepEqual(await position(actor),stopped);
  actor.socket.send(JSON.stringify({type:'move_to',destination:[-128,0,500]}));
  for(let n=0;n<4;n++)await position(actor);
  assert.ok((await position(actor))[2]<stopped[2],'can restart the same route');
  await teleport(actor,'bangkok');
  await visibility(actors.bangkok,actor,true);
  for(const city of ['canal','unknown']){
    actor.socket.send(JSON.stringify({type:'teleport',city}));
    for(let n=0;n<3;n++)assert.deepEqual(await position(actor),[0,0,12]);
  }
  for(const point of [[43,20],[321,0],[-577,-833]]){
    actor.socket.send(JSON.stringify({type:'teleport_to',point}));
    for(let n=0;n<3;n++)assert.deepEqual(await position(actor),[0,0,12]);
  }
  actor.socket.send(JSON.stringify({type:'teleport_to',point:[128,-518]}));
  for(let n=0;n<10;n++)if((await position(actor))[1]===10)break;
  assert.deepEqual(await position(actor),[128,10,-518]);
  for(const city of Object.keys(cities).slice(1))await teleport(actor,city);
  await visibility(actors.bangkok,actor,false);
  await teleport(actor,'bagan');
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.deepEqual(await position(saved),[-512,0,-628]);
  await visibility(actors.bagan,saved,true);
  console.log('All city teleports, walk cancellation, invalid destinations and saved arrivals passed.');
}
async function checkRiceRoad(actor,helper,distant) {
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    const packet=await read(who.socket,'player_state');
    assert.equal(packet.player_id,who.id);
    return packet.state;
  }
  await Promise.all([teleport(actor,'chiang-mai'),teleport(helper,'chiang-mai')]);
  await walk(actor,-258,-460);
  assert.equal((await act(actor,'nim','accept_load')).quest_steps.first_load,0);
  assert.match((await act(actor,'nim','deliver_load')).journal.at(-1),/Roast/);
  await Promise.all([walk(actor,-258.5,-456),walk(helper,-258.5,-456)]);
  await act(actor,'grain_0','take_rice');
  const nearby=await read(helper.socket,'snapshot');
  assert.ok(nearby.work.some(w=>w.object_id==='grain_0'&&w.owner===null));
  assert.ok(!(await read(distant.socket,'snapshot')).work.some(w=>w.object_id==='grain_0'));
  assert.match((await act(helper,'grain_0','take_rice')).journal.at(-1),/Try again/);
  await walk(actor,-258.25,-451);
  const missing=await act(actor,'hearth_0','roast_rice');
  assert.match(missing.journal.at(-1),/Bamboo Bundle/);
  assert.deepEqual(missing.inventory,{sticky_rice:1});
  await walk(actor,-253.5,-457);
  assert.equal((await act(actor,'culm_0','cut_bamboo')).skill_xp.woodcraft,20);
  async function moveStack(from,to,item_id,swap=null) {
    actor.socket.send(JSON.stringify({type:'move_item',from,to,item_id,swap}));
    return (await read(actor.socket,'player_state')).state;
  }
  const moved=await moveStack(0,27,'sticky_rice');
  assert.equal(moved.pack_slots[27],'sticky_rice');
  assert.equal(moved.pack_slots[1],'bamboo');
  const swapped=await moveStack(27,1,'sticky_rice','bamboo');
  assert.deepEqual(swapped.inventory,{sticky_rice:1,bamboo:1});
  assert.equal(swapped.pack_slots[27],'bamboo');
  actor.socket.send(JSON.stringify({type:'move_item',from:27,to:1,item_id:'bamboo',swap:null}));
  actor.socket.send(JSON.stringify({type:'move_item',from:27,to:28,item_id:'bamboo',swap:null}));
  await walk(actor,-258.25,-451);
  const meal=await act(actor,'hearth_0','roast_rice');
  assert.deepEqual(meal.inventory,{khao_lam:1});
  assert.deepEqual(meal.pack_slots,['khao_lam']);
  assert.equal(meal.quest_steps.first_load,1);
  await walk(actor,-258,-460);
  const reward=await act(actor,'nim','deliver_load');
  assert.equal(reward.quests.first_load,'completed');
  assert.deepEqual(reward.inventory,{baht:16});
  assert.equal(reward.skill_xp.street_wok,60);
  await moveStack(0,17,'baht');
  assert.equal((await act(helper,'grain_0','take_rice')).inventory.sticky_rice,1);
  actor.socket.close();
  await once(actor.socket,'close');
  const resumed=await join(null,actor.cookie,actor.name);
  assert.equal(resumed.state.quests.first_load,'completed');
  assert.deepEqual(resumed.state.inventory,{baht:16});
  assert.equal(resumed.state.pack_slots[17],'baht');
  assert.deepEqual(resumed.state.pack_slots.filter(Boolean),['baht']);
  assert.equal(resumed.state.skill_xp.street_wok,60);
  console.log('Rice Road shared harvest, recovery, recipe, quest and saved reward passed.');
}
async function checkRun(actor) {
  await teleport(actor,'chiang-mai');
  const viewer=await join('chiang-mai');
  async function self(){
    const {tick,players}=await read(actor.socket,'snapshot');
    return {tick,...players.find(p=>p.id===actor.id)};
  }
  actor.socket.send(JSON.stringify({type:'toggle_run'}));
  await position(actor);
  const ready=await self();
  assert.equal(ready.run.enabled,true);
  assert.equal(ready.run.energy,100);
  actor.socket.send(JSON.stringify({type:'move_to',destination:[-256,0,-371]}));
  let moving=await self();
  while(moving.position[2]===-466) moving=await self();
  const next=await self();
  const perTick=(next.position[2]-moving.position[2])/(next.tick-moving.tick);
  assert.ok(Math.abs(perTick-.42)<.001);
  assert.ok(next.run.energy<moving.run.energy);
  const seen=(await read(viewer.socket,'snapshot')).players.find(p=>p.id===actor.id);
  assert.equal(seen.run.enabled,true);
  viewer.socket.close();
  await walk(actor,-256,-371);
  assert.ok((await self()).run.enabled);
  await walk(actor,-256,-466);
  const tired=await self();
  assert.equal(tired.run.enabled,false);
  assert.ok(tired.run.energy<20);
  assert.ok((await self()).run.energy>tired.run.energy);
  console.log('Running speed, nearby visibility, exhaustion, continued walking and rest passed.');
  async function reconnect(){
    actor.socket.close();
    await once(actor.socket,'close');
    actor=await join(null,actor.cookie,actor.name);
    return (await self()).run;
  }
  const rested=await reconnect();
  assert.equal(rested.enabled,false);
  assert.equal(Math.abs(tired.facing),180);
  assert.equal(actor.state.facing,tired.facing);
  assert.equal((await self()).facing,tired.facing);
  assert.ok(rested.energy>tired.run.energy && rested.energy<30);
  await teleport(actor,'bangkok');
  assert.ok((await self()).run.energy<30);
  const act=async (object_id,interaction_id)=>{
    actor.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(actor.socket,'player_state')).state;
  };
  // Open ground between the Bangkok arrival and the basil stall.
  // Check each authoritative snapshot, not just the fractional endpoint.
  let between=false;
  await walk(actor,-3.65,10,([x,,z])=>{
    if(x < -0.1 && x > -3.55) between=true;
    assert.ok(Math.abs(2*x - 3.65*(z-12)) < 0.001, 'off-line market step '+[x,z]);
  });
  assert.ok(between, 'expected intermediate market steps');
  const lifted=await act('stall_07','lift_basil');
  assert.equal(lifted.inventory.holy_basil,1);
  assert.equal(lifted.facing,-90);
  assert.equal((await self()).facing,-90);
  console.log('Idle facing survived reconnect and turned toward the market stall.');
  await walk(actor,-18.2,-5);
  assert.equal((await act('medicine','brew')).inventory.balm,1);
  const before=(await self()).run.energy;
  actor.socket.send(JSON.stringify({type:'restore_energy',item_id:'balm'}));
  const used=(await read(actor.socket,'player_state')).state;
  assert.equal(used.inventory.balm,undefined);
  assert.match(used.journal.at(-1),/apply Basil Balm/);
  const after=(await self()).run.energy;
  assert.ok(after>=before+29.99 && after<before+32);
  assert.ok((await reconnect()).energy>=after);
  assert.equal(actor.state.inventory.balm,undefined);
  assert.equal(actor.state.skill_xp.herblore,28);
  console.log('Run energy survived reconnect and teleport. Crafted balm restored energy once and stayed consumed.');
}

async function checkGathering(actor) {
  await teleport(actor,'chiang-mai');
  await walk(actor,-253.5,-447);
  const start=object_id=>actor.socket.send(JSON.stringify({type:'interact',object_id,interaction_id:'cut_bamboo',repeat:true}));
  start('culm_2');
  for(let n=1;n<=3;n++){
    const {state}=await read(actor.socket,'player_state');
    assert.equal(state.inventory.bamboo,n);
    assert.equal(state.skill_xp.woodcraft,20*n);
    const job=(await read(actor.socket,'snapshot')).work.find(w=>w.object_id==='culm_2');
    assert.equal(job.owner,null);
    assert.equal(job.gathering?.completed,n===3?undefined:n);
    if(n===1){
      actor.socket.send(JSON.stringify({type:'emote',kind:'cheer'}));
      await position(actor);
      assert.equal((await read(actor.socket,'snapshot')).players.find(p=>p.id===actor.id).gesture,undefined);
    }
  }
  await walk(actor,-253.5,-437);
  start('culm_3');
  assert.equal((await read(actor.socket,'player_state')).state.inventory.bamboo,4);
  actor.socket.send(JSON.stringify({type:'stop_gathering'}));
  await position(actor);
  const job=(await read(actor.socket,'snapshot')).work.find(w=>w.object_id==='culm_3');
  assert.equal(job.owner,null);
  assert.equal(job.gathering,undefined);
  assert.ok(job.remaining>0);
  console.log('Three gathering rounds and cancellation during shared recovery passed.');
  actor.socket.send(JSON.stringify({type:'teleport_to',point:[31.25,-2.6]}));
  for(let n=0;n<10;n++)if((await position(actor))[0]===31.25)break;
  assert.equal((await position(actor))[0],31.25);
  const weave=()=>actor.socket.send(JSON.stringify({type:'interact',object_id:'weave_0',interaction_id:'weave_basket',repeat:true}));
  weave();
  const first=(await read(actor.socket,'player_state')).state;
  assert.deepEqual(first.inventory,{basket:1,bamboo:3});
  const series=(await read(actor.socket,'snapshot')).work.find(w=>w.owner===actor.id).gathering;
  assert.equal(series.completed,1);
  assert.equal(series.total,4);
  actor.socket.send(JSON.stringify({type:'stop_gathering'}));
  await position(actor);
  assert.ok(!(await read(actor.socket,'snapshot')).work.some(w=>w.owner===actor.id));
  weave();
  for(let n=2;n<=4;n++){
    const {state}=await read(actor.socket,'player_state');
    assert.equal(state.inventory.basket,n);
    assert.equal(state.inventory.bamboo??0,4-n);
    assert.equal(state.skill_xp.crafting,24*n);
  }
  assert.ok(!(await read(actor.socket,'snapshot')).work.some(w=>w.owner===actor.id));
  actor.socket.close();
  await once(actor.socket,'close');
  const resumed=await join(null,actor.cookie,actor.name);
  assert.deepEqual(resumed.state.inventory,{basket:4});
  assert.equal(resumed.state.skill_xp.crafting,96);
  console.log('Batch weaving, partial cancellation, ingredient limits and saved XP passed.');
}

async function checkMagpieRun(){
  const runner=await join('bangkok');
  await walk(runner,2.3,9.65);
  const act=async (object_id,interaction_id)=>{
    runner.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(runner.socket,'player_state')).state;
  };
  const start=()=>act('exchange_counter','magpie_start');
  assert.equal((await start()).trial.limit_ms,45000);
  assert.equal((await act('exchange_counter','magpie_finish')).quest_steps.magpie_run,0);
  runner.socket.send(JSON.stringify({type:'toggle_run'}));
  const route=[
    [-3.75,20,'stall_09','magpie_tail'],
    [3.75,0,'stall_06','magpie_wing'],
    [-3.75,-20,'stall_01','magpie_beak'],
    [2.3,9.65,'exchange_counter','magpie_finish']
  ];
  let best=Infinity;
  for(let lap=1;lap<=2;lap++){
    if(lap>1)await start();
    let result;
    for(const [i,[x,z,object,action]] of route.entries()){
      await walk(runner,x,z);
      if(lap===1 && i===0){
        const locked=await act(object,'lift_coconut_stall');
        assert.match(locked.journal.at(-1),/level 2 Thieving/);
        assert.equal(locked.inventory.coconut,undefined);
      }
      result=await act(object,action);
      assert.equal(result.quest_steps.magpie_run,i+1);
    }
    assert.equal(result.trial,undefined);
    assert.equal(result.skill_xp.streetwise,48*lap);
    assert.equal(result.inventory.baht,6*lap);
    assert.equal(result.completions.magpie_run,lap);
    assert.ok(result.best_ms.magpie_run>=3500 && result.best_ms.magpie_run<=best);
    best=result.best_ms.magpie_run;
  }
  await walk(runner,-3.75,20);
  const loot=await act('stall_09','lift_coconut_stall');
  assert.equal(loot.inventory.coconut,1);
  assert.equal(loot.skill_xp.streetwise,110);
  const busy=await act('stall_09','lift_coconut_stall');
  assert.match(busy.journal.at(-1),/Try again/);
  runner.socket.close();
  await once(runner.socket,'close');
  const saved=await join(null,runner.cookie,runner.name);
  assert.equal(saved.state.best_ms.magpie_run,best);
  assert.equal(saved.state.inventory.coconut,1);
  assert.equal(saved.state.skill_xp.streetwise,110);
  saved.socket.close();
  console.log('Magpie Run order, two laps, level unlock, stall stock and saved loot passed.',best);
}

async function checkLotusRings(){
  const actor=await join('lamphun'), viewer=await join('lamphun');
  const act=async (object_id,interaction_id)=>{
    actor.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(actor.socket,'player_state')).state;
  };
  const start=()=>act('ring_rack','start_rings');
  const toss=colour=>act('lotus_'+colour,'ring_'+colour);
  assert.equal((await start()).trial.limit_ms,45000);
  await walk(actor,-251,-377);
  const skip=await toss('jade');
  assert.equal(skip.quest_steps.lotus_rings,0);
  assert.deepEqual(skip.skill_xp,{});
  const cancelled=read(actor.socket,'player_state');
  await teleport(actor,'lamphun');
  assert.equal((await cancelled).state.trial,undefined);
  await start();
  await walk(actor,-259,-378);
  const rose=toss('rose');
  let visible=false;
  for(let n=0;n<10 && !visible;n++){
    const packet=await read(viewer.socket,'snapshot');
    visible=packet.work.some(w=>w.owner===actor.id && w.object_id==='lotus_rose'
      && w.interaction_id==='ring_rose' && w.remaining>0 && w.remaining<=2);
  }
  assert.ok(visible,'observer needs the live toss clock');
  assert.equal((await rose).quest_steps.lotus_rings,1);
  await walk(actor,-255,-383);
  const amber=await toss('amber');
  assert.equal(amber.quest_steps.lotus_rings,2);
  assert.deepEqual(amber.skill_xp,{});
  await walk(actor,-251,-381);
  const done=await toss('jade');
  assert.equal(done.skill_xp.archery,70);
  assert.equal(done.completions.lotus_rings,1);
  assert.deepEqual(done.diary_stamps,['ring_jade']);
  assert.equal(done.trial,undefined);
  const best=done.best_ms.lotus_rings;
  assert.ok(best>=6000 && best<45000 && best%50===0);
  await teleport(actor,'lamphun');
  assert.equal((await start()).quest_steps.lotus_rings,0);
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.equal(saved.state.trial,undefined);
  assert.equal(saved.state.best_ms.lotus_rings,best);
  assert.equal(saved.state.completions.lotus_rings,1);
  assert.equal(saved.state.skill_xp.archery,70);
  saved.socket.close();
  viewer.socket.close();
  console.log('Lotus Rings order, interruption, spectator clock, Ranged XP and saved best passed.',best);
}

async function checkDrumRun(){
  const runner=await join('chiang-rai');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  const start=who=>act(who,'run_drum','start_circuit');
  assert.equal((await start(runner)).trial.limit_ms,60000);
  await walk(runner,-127.6,-624);
  const skipped=await act(runner,'post_indigo','tag_indigo');
  assert.equal(skipped.quest_steps.drum_run,0);
  assert.deepEqual(skipped.diary_stamps,undefined);
  assert.deepEqual(skipped.skill_xp,{});
  const cancelled=read(runner.socket,'player_state');
  await teleport(runner,'chiang-rai');
  assert.equal((await cancelled).state.trial,undefined);
  await start(runner);
  runner.socket.send(JSON.stringify({type:'toggle_run'}));
  let state;
  for(const [key,x,z,step] of [
    ['ruby',-137.5,-635,1],['sun',-128,-641.5,2],['jade',-118.5,-635,3],['indigo',-127.6,-624,4]
  ]){
    await walk(runner,x,z);
    state=await act(runner,'post_'+key,'tag_'+key);
    assert.equal(state.quest_steps.drum_run,step);
    if(step<4)assert.ok(state.trial.elapsed_ms>=step*300);
  }
  assert.equal(state.trial,undefined);
  assert.equal(state.skill_xp.agility,72);
  assert.equal(state.inventory.baht,9);
  assert.equal(state.completions.drum_run,1);
  assert.deepEqual(state.diary_stamps,['tag_indigo']);
  const best=state.best_ms.drum_run;
  assert.ok(best>4000 && best<60000 && best%50===0);
  await teleport(runner,'chiang-rai');
  await start(runner);
  runner.socket.close();
  await once(runner.socket,'close');
  const saved=await join(null,runner.cookie,runner.name);
  assert.equal(saved.state.best_ms.drum_run,best);
  assert.equal(saved.state.quests.drum_run,'completed');
  assert.equal(saved.state.trial,undefined);
  assert.equal(saved.state.skill_xp.agility,72);
  saved.socket.close();
  console.log('Drum Run order, teleport cancellation, timed lap, reward and saved record passed.',best);
}

async function checkOwlWatch(){
  const actor=await join('sukhothai'),other=await join('sukhothai');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  for(const who of [actor,other]){
    const start=await act(who,'lin_warden','take_watch');
    assert.equal(start.quest_steps.pond_watch,0);
    assert.match((await act(who,'lin_warden','finish_watch')).journal.at(-1),/Wake both/);
  }
  await walk(actor,-124,-241);
  assert.match((await act(actor,'dawn_owl','wake_dawn')).journal.at(-1),/before Dawn/);
  assert.ok(!(await read(other.socket,'snapshot')).work.some(w=>w.object_id==='dawn_owl'));
  await Promise.all([actor,other].map(who=>walk(who,-132,-241)));
  assert.equal((await act(actor,'dusk_owl','wake_dusk')).quest_steps.pond_watch,1);
  const blocked=await act(other,'dusk_owl','wake_dusk');
  assert.equal(blocked.quest_steps.pond_watch,0);
  assert.match(blocked.journal.at(-1),/Try again/);
  actor.socket.close();
  await once(actor.socket,'close');
  const resumed=await join(null,actor.cookie,actor.name);
  assert.equal(resumed.state.quest_steps.pond_watch,1);
  await walk(resumed,-124,-241);
  const stamped=await act(resumed,'dawn_owl','wake_dawn');
  assert.deepEqual(stamped.diary_stamps,['wake_dawn']);
  assert.equal(stamped.quest_steps.pond_watch,2);
  await walk(resumed,-128,-245);
  const reward=await act(resumed,'lin_warden','finish_watch');
  assert.equal(reward.quests.pond_watch,'completed');
  assert.deepEqual(reward.skill_xp,{warden:48,prayer:22});
  assert.deepEqual(reward.inventory,{baht:12});
  resumed.socket.close();
  await once(resumed.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.equal(saved.state.completions.pond_watch,1);
  const restart=await act(saved,'lin_warden','take_watch');
  assert.equal(restart.quest_steps.pond_watch,0);
  assert.equal(restart.quests.pond_watch,'started');
  assert.deepEqual(restart.skill_xp,reward.skill_xp);
  saved.socket.close();
  other.socket.close();
  console.log('Owl patrol ordering, shared roost, mid-watch resume, saved count and replay passed.');
}

async function checkSunGate(){
  const actor=await join('bagan'),other=await join('bagan');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  const both=(x,z)=>Promise.all([actor,other].map(who=>walk(who,x,z)));
  assert.equal((await act(actor,'mya','accept_sun')).quests.sun_gate,'started');
  const early=await act(actor,'mya','report_sun');
  assert.match(early.journal.at(-1),/Sun Tile/);
  assert.deepEqual(early.inventory,{});
  await both(-517,-631);
  const stamped=await act(actor,'clay_south','dig_clay');
  assert.deepEqual(stamped.diary_stamps,['dig_clay']);
  assert.ok(stamped.journal.includes('Music unlocked - Clay and Ember'));
  assert.equal(stamped.inventory.red_clay,1);
  assert.match((await act(other,'clay_south','dig_clay')).journal.at(-1),/Try again/);
  await walk(other,-517,-636);
  assert.equal((await act(other,'clay_north','dig_clay')).inventory.red_clay,1);
  await walk(actor,-516.6,-641);
  assert.deepEqual((await act(actor,'tablet_kiln','fire_tablet')).inventory,{blank_tablet:1});
  await walk(actor,-507.4,-640);
  assert.deepEqual((await act(actor,'sun_desk','inscribe_sun')).inventory,{sun_tile:1});
  await both(-507.65,-633);
  const lit=await act(actor,'sun_gate','set_sun');
  assert.equal(lit.quest_steps.sun_gate,1);
  assert.deepEqual(lit.inventory,{});
  assert.deepEqual(lit.skill_xp,{mining:16,firemaking:18,runecraft:36});
  const effect=(await read(other.socket,'snapshot')).work.find(w=>w.object_id==='sun_gate');
  assert.equal(effect.owner,null);
  assert.ok(effect.remaining>17);
  assert.match((await act(other,'sun_gate','set_sun')).journal.at(-1),/Try again/);
  await walk(actor,-512,-630);
  const paid=await act(actor,'mya','report_sun');
  assert.equal(paid.completions.sun_gate,1);
  assert.deepEqual(paid.inventory,{baht:15});
  assert.equal(paid.skill_xp.runecraft,68);
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.equal(saved.state.completions.sun_gate,1);
  assert.deepEqual(saved.state.inventory,paid.inventory);
  const next=await act(saved,'mya','accept_sun');
  assert.equal(next.quest_steps.sun_gate,0);
  assert.equal(next.completions.sun_gate,1);
  console.log('Bagan clay beds, kiln, inscriptions, shared Sun Gate, saved rewards and repeat order passed.');
  await Promise.all([saved,other].map(async who=>{
    await walk(who,-474.75,-640);
    await walk(who,-470,-643.5);
  }));
  const observing=act(saved,'tamarind_herd','watch_herd');
  let seen;
  for(let i=0;i<25 && !seen;i++){
    seen=(await read(other.socket,'snapshot')).work.find(w=>w.object_id==='tamarind_herd');
  }
  assert.ok(seen,'No herd observation appeared in the nearby activity feed');
  assert.equal(seen.owner,saved.id);
  const result=await observing;
  assert.equal(result.skill_xp.hunter,18);
  const busy=await act(other,'tamarind_herd','watch_herd');
  assert.match(busy.journal.at(-1),/Try again/);
  assert.equal(busy.skill_xp.hunter,undefined);
  other.socket.close();
  saved.socket.close();
  await once(saved.socket,'close');
  const watcher=await join(null,saved.cookie,saved.name);
  assert.equal(watcher.state.skill_xp.hunter,18);
  assert.equal(watcher.state.completions.sun_gate,1);
  watcher.socket.close();
  console.log('Tamarind Walk, visible herd observation, shared recovery and saved Hunter XP passed.');
}

async function checkLotusLanding(){
  const actor=await join('sukhothai'), helper=await join('sukhothai');
  async function act(who,object_id,interaction_id) {
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  await Promise.all([actor,helper].map(who=>walk(who,-111,-247)));
  assert.equal((await act(actor,'nok_landing','accept_float')).quest_steps.candle_crossing,0);
  assert.match((await act(actor,'nok_landing','report_float')).journal.at(-1),/pier first/);
  await Promise.all([actor,helper].map(who=>walk(who,-114,-248.4)));
  const folded=await act(actor,'leaf_west','fold_float');
  assert.equal(folded.skill_xp.crafting,16);
  assert.equal(folded.inventory.krathong,1);
  assert.match((await act(helper,'leaf_west','fold_float')).journal.at(-1),/Try again/);
  await walk(helper,-106,-248.4);
  assert.equal((await act(helper,'leaf_east','fold_float')).inventory.krathong,1);
  await Promise.all([actor,helper].map(who=>walk(who,-111,-246.2)));
  const launch=await act(actor,'lotus_pier','launch_float');
  assert.equal(launch.inventory.krathong,undefined);
  assert.equal(launch.skill_xp.prayer,22);
  assert.equal(launch.quest_steps.candle_crossing,1);
  const timer=async who=>(await read(who.socket,'snapshot')).work.find(w=>w.object_id==='lotus_pier' && w.owner===null).remaining;
  const initial=await timer(helper);
  assert.ok(initial>20 && initial<=24);
  const blocked=await act(helper,'lotus_pier','launch_float');
  assert.equal(blocked.inventory.krathong,1);
  assert.match(blocked.journal.at(-1),/Try again/);
  const done=await act(actor,'nok_landing','report_float');
  assert.equal(done.completions.candle_crossing,1);
  assert.equal(done.inventory.baht,10);
  actor.socket.close();
  await once(actor.socket,'close');
  const back=await join(null,actor.cookie,actor.name);
  assert.equal(back.state.skill_xp.prayer,47);
  assert.equal(back.state.completions.candle_crossing,1);
  assert.ok(await timer(back)<initial);
  assert.equal((await act(back,'nok_landing','accept_float')).quest_steps.candle_crossing,0);
  back.socket.close();
  helper.socket.close();
  console.log('Lotus Landing shared benches, floating candle, late arrival and saved rewards passed.');
}

async function checkFerryTea(){
  const actor=await join('sipsongbana'),other=await join('sipsongbana');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  assert.equal((await act(actor,'paan','accept_tea')).quests.ferry_tea,'started');
  const empty=await act(actor,'paan','serve_tea');
  assert.equal(empty.quests.ferry_tea,'started');
  assert.deepEqual(empty.inventory,{});
  await Promise.all([actor,other].map(who=>walk(who,-123,-764)));
  assert.equal((await act(actor,'tea_south','pick_tea')).inventory.tea_tips,1);
  const blocked=await act(other,'tea_south','pick_tea');
  assert.deepEqual(blocked.diary_stamps,undefined);
  assert.match(blocked.journal.at(-1),/Try again/);
  assert.deepEqual(blocked.inventory,{});
  await walk(other,-123,-772);
  assert.equal((await act(other,'tea_north','pick_tea')).inventory.tea_tips,1);
  other.socket.close();
  await walk(actor,-131.8,-765);
  const brewed=await act(actor,'tea_kettle','brew_tea');
  assert.deepEqual(brewed.diary_stamps,['pick_tea']);
  assert.ok(brewed.journal.includes('Music unlocked - Tea Terrace'));
  assert.deepEqual(brewed.inventory,{river_tea:2});
  assert.deepEqual(brewed.skill_xp,{herblore:14,street_wok:18});
  await walk(actor,-128,-760);
  const paid=await act(actor,'paan','serve_tea');
  assert.equal(paid.completions.ferry_tea,1);
  assert.deepEqual(paid.inventory,{river_tea:1,baht:6});
  assert.equal(paid.skill_xp.herblore,38);
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.equal(saved.state.completions.ferry_tea,1);
  assert.deepEqual(saved.state.diary_stamps,['pick_tea']);
  assert.deepEqual(saved.state.inventory,paid.inventory);
  assert.equal((await act(saved,'paan','accept_tea')).quests.ferry_tea,'started');
  saved.socket.send(JSON.stringify({type:'toggle_run'}));
  await walk(saved,-128,-746);
  saved.socket.send(JSON.stringify({type:'restore_energy',item_id:'river_tea'}));
  const used=(await read(saved.socket,'player_state')).state;
  assert.deepEqual(used.inventory,{baht:6});
  assert.match(used.journal.at(-1),/drink River Tea/);
  saved.socket.close();
  console.log('Ferry tea, alternate harvest, shared cooldown, saved reward, repeat order and drinking passed.');
}

async function checkSilkLanding(){
  const actor=await join('ayutthaya'), observer=await join('ayutthaya');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  // An early request for the reward must not change the current outfit.
  actor.socket.send(JSON.stringify({type:'interact',object_id:'sai',interaction_id:'wear_river'}));
  const accepted=await act(actor,'sai','accept_weft');
  assert.equal(accepted.quests.river_weft,'started');
  assert.equal(accepted.outfit,undefined);
  const early=await act(actor,'sai','present_weft');
  assert.equal(early.quests.river_weft,'started');
  assert.match(early.journal.at(-1),/River Sash/);
  await Promise.all([actor,observer].map(who=>walk(who,2.65,-109)));
  const stamped=await act(actor,'silk_frame','take_silk');
  assert.deepEqual(stamped.diary_stamps,['take_silk']);
  assert.deepEqual(stamped.inventory,{raw_silk:2});
  const waiting=await act(observer,'silk_frame','take_silk');
  assert.deepEqual(waiting.inventory,{});
  assert.match(waiting.journal.at(-1),/Try again/);
  await walk(actor,2.4,-102.8);
  assert.deepEqual((await act(actor,'indigo_vats','dip_silk')).inventory,{raw_silk:1,river_silk:1});
  await walk(actor,-2.55,-105.8);
  assert.deepEqual((await act(actor,'river_loom','weave_river')).inventory,{river_sash:1});
  await walk(actor,0,-114);
  const reward=await act(actor,'sai','present_weft');
  assert.deepEqual(reward.inventory,{});
  assert.equal(reward.quests.river_weft,'completed');
  assert.equal(reward.outfit,'outfit-river');
  assert.deepEqual(reward.skill_xp,{crafting:83,herblore:21});
  for(let i=0;i<15;i++){
    const snap=await read(observer.socket,'snapshot');
    if(snap.players.find(p=>p.id===actor.id)?.outfit==='outfit-river')break;
    assert.ok(i<14,'observer did not see the reward');
  }
  assert.deepEqual((await act(observer,'silk_frame','take_silk')).inventory,{raw_silk:2});
  await teleport(actor,'bangkok');
  await walk(actor,3.65,10);
  assert.equal((await act(actor,'stall_08','wear_jade')).outfit,'outfit-jade');
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join('ayutthaya',actor.cookie,actor.name);
  assert.equal(saved.state.outfit,'outfit-jade');
  assert.equal(saved.state.quests.river_weft,'completed');
  const refit=await act(saved,'sai','wear_river');
  assert.equal(refit.outfit,'outfit-river');
  assert.deepEqual(refit.skill_xp,reward.skill_xp);
  console.log('Silk Landing resource recovery, weaving, visible outfit and saved refitting passed.');
}

async function checkParasolLane(){
  const actor=await join('chiang-mai'), other=await join('chiang-mai');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  async function paint(who){
    await walk(who,-253.4,-501);
    assert.deepEqual((await act(who,'paper_lane','lift_paper')).inventory,{saa_paper:1});
    await walk(who,-252.8,-504.2);
    await act(who,'lane_culms','cut_bamboo');
    await walk(who,-258.8,-503);
    const made=await act(who,'shade_bench','paint_parasol');
    assert.deepEqual(made.diary_stamps,['paint_parasol']);
    assert.deepEqual(made.inventory,{paper_parasol:1});
    assert.equal(made.skill_xp.crafting,42);
    await walk(who,-258.5,-515.5);
  }
  await Promise.all([actor,other].map(async who=>{
    await walk(who,-257,-500);
    const start=await act(who,'dara','accept_shade');
    assert.equal(start.quest_steps.patch_of_sky,0);
  }));
  assert.match((await act(actor,'dara','report_shade')).journal.at(-1),/either stand/);
  await paint(actor);
  const displayed=await act(actor,'west_post','open_parasol');
  assert.deepEqual(displayed.inventory,{});
  assert.equal(displayed.quest_steps.patch_of_sky,1);
  const visible=await read(other.socket,'snapshot');
  assert.ok(visible.work.some(w=>w.object_id==='west_post' && w.owner===null && w.remaining>0));
  while((await read(other.socket,'snapshot')).work.some(w=>w.object_id==='lane_culms')){}
  await paint(other);
  const busy=await act(other,'west_post','open_parasol');
  assert.match(busy.journal.at(-1),/Try again/);
  assert.deepEqual(busy.inventory,{paper_parasol:1});
  await walk(other,-253.6,-515.5);
  const second=await act(other,'east_post','open_parasol');
  assert.equal(second.quest_steps.patch_of_sky,1);
  const both=await read(actor.socket,'snapshot');
  assert.equal(both.work.filter(w=>['east_post','west_post'].includes(w.object_id)).length,2);
  for(const who of [actor,other]){
    await walk(who,-257,-500);
    const reward=await act(who,'dara','report_shade');
    assert.equal(reward.quests.patch_of_sky,'completed');
    assert.equal(reward.skill_xp.crafting,83);
    assert.deepEqual(reward.inventory,{baht:22});
    who.socket.close();
    await once(who.socket,'close');
    const resumed=await join(null,who.cookie,who.name);
    assert.equal(resumed.state.quests.patch_of_sky,'completed');
    assert.deepEqual(resumed.state.inventory,{baht:22});
    assert.equal(resumed.state.skill_xp.crafting,83);
  }
  console.log('Parasol Lane crafting, shared displays, occupied stand and independent saved rewards passed.');
}

async function checkHatyai(){
  const actor=await join('hatyai');
  const observer=await join('hatyai');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  await walk(actor,-126.5,523);
  assert.equal((await act(actor,'naree','accept_fan')).quest_steps.borrowed_colours,0);
  assert.match((await act(actor,'naree','give_fan')).journal.at(-1),/tracks/);
  await walk(actor,-125.85,522);
  assert.match((await act(actor,'fan_table','make_fan')).journal.at(-1),/Shed Plumes/);
  await walk(actor,-131,522);
  const tracks=await act(actor,'market_prints','read_prints');
  assert.equal(tracks.quest_steps.borrowed_colours,1);
  assert.equal(tracks.skill_xp.hunter,14);
  await Promise.all([actor,observer].map(who=>walk(who,-147.5,521)));
  const plumes=await act(actor,'canal_bird','find_plumes');
  assert.deepEqual(plumes.diary_stamps,['find_plumes']);
  assert.deepEqual(plumes.inventory,{shed_plumes:1});
  assert.equal(plumes.skill_xp.hunter,38);
  const snapshot=await read(observer.socket,'snapshot');
  assert.ok(snapshot.work.some(w=>w.object_id==='canal_bird' && w.owner===null && w.remaining>0));
  assert.match((await act(observer,'canal_bird','find_plumes')).journal.at(-1),/Try again/);
  await walk(actor,-125.85,522);
  const fan=await act(actor,'fan_table','make_fan');
  assert.deepEqual(fan.inventory,{dance_fan:1});
  assert.equal(fan.skill_xp.fletching,32);
  await walk(actor,-126.5,523);
  const reward=await act(actor,'naree','give_fan');
  assert.equal(reward.quests.borrowed_colours,'completed');
  assert.equal(reward.skill_xp.fletching,83);
  assert.deepEqual(reward.inventory,{baht:20});
  actor.socket.close();
  await once(actor.socket,'close');
  const saved=await join(null,actor.cookie,actor.name);
  assert.equal(saved.state.quests.borrowed_colours,'completed');
  assert.deepEqual(saved.state.inventory,{baht:20});
  while((await read(observer.socket,'snapshot')).work.some(w=>w.object_id==='canal_bird')){}
  assert.deepEqual((await act(observer,'canal_bird','find_plumes')).inventory,{shed_plumes:1});
  console.log('Hatyai tracks, shared plumes, recovery, fan recipe and saved reward passed.');
}

async function climb(actor) {
  const viewer=await join('luang-prabang');
  async function act(who,object_id,interaction_id){
    who.socket.send(JSON.stringify({type:'interact',object_id,interaction_id}));
    return (await read(who.socket,'player_state')).state;
  }
  assert.equal((await act(actor,'kham','accept_signal')).quest_steps.boat_light,0);
  assert.match((await act(actor,'kham','report_signal')).journal.at(-1),/empty stand/);
  await walk(actor,153.75,-497.35);
  assert.deepEqual((await act(actor,'saa_east','lift_paper')).inventory,{saa_paper:1});
  const rack=(await read(viewer.socket,'snapshot')).work.find(w=>w.object_id==='saa_east');
  assert.equal(rack.owner,null);
  await walk(actor,138,-496.25);
  const missing=await act(actor,'lantern_table','fold_lantern');
  assert.deepEqual(missing.diary_stamps,undefined);
  assert.match(missing.journal.at(-1),/Bamboo/);
  assert.deepEqual(missing.inventory,{saa_paper:1});
  await walk(actor,147,-497.9);
  await act(actor,'river_culms','cut_bamboo');
  await walk(actor,138,-496.25);
  const folded=await act(actor,'lantern_table','fold_lantern');
  assert.deepEqual(folded.diary_stamps,['fold_lantern']);
  assert.deepEqual(folded.inventory,{boat_lantern:1});
  assert.equal(folded.skill_xp.crafting,36);
  await walk(actor,128,-496);

  let climbing=false;
  const peak=await walk(actor,128,-518,([,height])=>{if(height>1&&height<9)climbing=true;});
  assert.ok(climbing);
  assert.equal(peak[1],10);
  await walk(actor,129,-518.65);
  const lit=await act(actor,'boat_light','light_beacon');
  assert.deepEqual(lit.inventory,{});
  assert.equal(lit.quest_steps.boat_light,1);
  assert.equal(lit.skill_xp.firemaking,28);
  assert.equal(lit.skill_xp.prayer,14);
  const initial=await read(viewer.socket,'snapshot');
  const beacon=initial.work.find(w=>w.object_id==='boat_light');
  assert.equal(beacon.owner,null);
  assert.ok(beacon.remaining>27);
  await walk(viewer,129,-518.65);
  assert.match((await act(viewer,'boat_light','light_beacon')).journal.at(-1),/Try again/);
  assert.equal((await walk(actor,128,-496))[1],0);
  const reward=await act(actor,'kham','report_signal');
  assert.equal(reward.quests.boat_light,'completed');
  assert.equal(reward.skill_xp.crafting,83);
  assert.deepEqual(reward.inventory,{baht:18});
  actor.socket.close();
  await once(actor.socket,'close');
  const resumed=await join(null,actor.cookie,actor.name);
  assert.equal(resumed.state.quests.boat_light,'completed');
  assert.deepEqual(resumed.state.inventory,{baht:18});
  resumed.socket.send(JSON.stringify({type:'interact',object_id:'kham',interaction_id:'report_signal'}));
  // An unrelated interaction gives an ordered state update after the rejected replay.
  await walk(resumed,138,-496.25);
  assert.deepEqual((await act(resumed,'lantern_table','fold_lantern')).inventory,{baht:18});
  let frame;
  do {
    frame=await read(viewer.socket,'snapshot');
  } while(frame.work.some(w=>w.object_id==='boat_light'));
  assert.ok(frame.tick-initial.tick>=595 && frame.tick-initial.tick<=605);
  const empty=await act(viewer,'boat_light','light_beacon');
  assert.match(empty.journal.at(-1),/need Boat Lantern/);
  assert.deepEqual(empty.skill_xp,{});
  assert.ok(!(await read(viewer.socket,'snapshot')).work.some(w=>w.object_id==='boat_light'));
  viewer.socket.close();
  console.log('Luang Prabang workshop, ascent, shared lamp, recovery and one-time saved quest reward passed.');
}
try {
  const actors={};
  for(const city of Object.keys(cities))actors[city]=await join(city);
  for(const [city,actor] of Object.entries(actors)){
    actor.socket.send(JSON.stringify({type:'storage',object_id:'chest_'+city,order:{kind:'browse'}}));
    const reply=await read(actor.socket,'storage');
    assert.equal(reply.notice,'',city+' chest unavailable');
  }
  console.log('Every city arrival is in reach of its Lotus Chest.');
  const starts=Object.keys(cities);
  const frames=await Promise.all(starts.map(city=>read(actors[city].socket,'snapshot')));
  let delivered=0;
  for(const [i,frame] of frames.entries()){
    const [x,z]=cities[starts[i]];
    const ids=new Set(frame.players.map(p=>p.id));
    assert.equal(ids.size,frame.players.length,'duplicate player');
    for(const city of starts){
      const [px,pz]=cities[city];
      const distance=Math.hypot(px-x,pz-z);
      if(distance<=96)assert.ok(ids.has(actors[city].id),city+' missing near '+starts[i]);
      if(distance>96+16*Math.SQRT2)assert.ok(!ids.has(actors[city].id),city+' too far from '+starts[i]);
      if(ids.has(actors[city].id))delivered++;
    }
  }
  console.log('Player records for ten city starts:',delivered,'of',starts.length**2,'global records.');
  const south=frames[starts.indexOf('hatyai')];
  assert.deepEqual(south.players.map(p=>p.id),[actors.hatyai.id]);
  assert.deepEqual(south.npcs,{});
  const capital=frames[starts.indexOf('bangkok')];
  assert.ok(capital.npcs.niran);
  assert.ok(!capital.players.some(p=>p.id===actors.hatyai.id));
  console.log('Ten simultaneous starts and distant city filtering passed.');
  await checkTravel(actors);
  await Promise.all([checkLotusLanding(),checkSunGate(),checkFerryTea(),checkMagpieRun(),checkDrumRun().then(checkLotusRings),checkOwlWatch(),checkSilkLanding(),checkParasolLane(),checkGestures(),checkResidentTravel(),checkHatyai(),checkRun(actors['chiang-rai']),checkGathering(actors.bagan),checkRiceRoad(actors.bangkok,actors.ayutthaya,actors.sukhothai),climb(actors['luang-prabang']),traverse(actors['chiang-mai'],actors.lamphun,actors.sipsongbana)]);
} finally {
  clearTimeout(timer);
  for(const socket of sockets)socket.close();
}
