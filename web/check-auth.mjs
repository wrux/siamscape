// Use a disposable SQLite database on an isolated test preview.
import { api,credentials } from './test-login.mjs';
import assert from 'node:assert/strict';
import { randomBytes,createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { WebSocket } from 'ws';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
const origin='http://'+host;
const db=process.env.SIAMSCAPE_ACCOUNTS_DB;
assert.ok(db && db.includes('test'), 'Use a separate test database');
const call=(...args)=>api(origin,...args);
const user=credentials(), name='Kanya', username=user.username;
const guest=randomBytes(32).toString('hex');
const hash=v=>createHash('sha256').update(v).digest('hex');
const cookie='siam_guest_'+hash(db).slice(0,12)+'='+guest;
const saved={inventory:{baht:110},pack_slots:[null,'baht'],skill_xp:{fishing:60},flags:{spirit_task:true},
  quests:{patch_of_sky:'active'},quest_steps:{patch_of_sky:1},journal:['A saved entry'],outfit:'outfit-jade'};
const seed=`$db=new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB'));
  $q=$db->prepare("INSERT INTO characters(owner_hash,name,name_key,progress,last_x,last_z,run_energy,energy_saved_ms,created_at,updated_at)
    VALUES(?,?,lower(?),?,43,0,54,unixepoch()*1000,CURRENT_TIMESTAMP,CURRENT_TIMESTAMP)");
  $q->execute([$argv[1],$argv[2],$argv[2],$argv[3]]);echo $db->lastInsertId();`;
const id=Number(execFileSync('php',['-r',seed,hash(guest),name,JSON.stringify(saved)]));
const sockets=[];
const timeout=setTimeout(()=>{throw Error('Account flow timed out');},35000);
function read(socket,type){
  return new Promise(resolve=>{
    function receive(data) {
      const msg=JSON.parse(data);
      if(msg.type===type){socket.off('message',receive);resolve(msg);}
    }
    socket.on('message',receive);
  });
}
async function join(ticket,expected='welcome'){
  const socket=new WebSocket('ws://'+host+'/world',{origin});
  sockets.push(socket);
  await once(socket,'open');
  const result=read(socket,expected);
  socket.send(JSON.stringify({type:'join',ticket}));
  return {socket,...await result};
}
try {
  await call('ticket',{name,username},cookie,401);
  assert.equal((await call('session',{},cookie)).characters[0].name,name);
  await call('register',{username,password:'short'},cookie,422);
  const first=await call('register',{...user,import:true},cookie);
  assert.equal(first.recovery.length,40);
  assert.equal((await call('session',{},cookie)).characters.length,0);
  await call('register',{...user,username:username.toUpperCase()},'',409);
  await call('login',{username,password:credentials().password},'',401);
  await call('ticket',{username:'other',name},first.cookie,401);
  const ticket=await call('ticket',{username,name},first.cookie);
  assert.equal(ticket.character_id,id);
  const initial=await join(ticket.ticket);
  for(const [k,v] of Object.entries(saved)) {
    if(k==='pack_slots') assert.equal(initial.state.pack_slots[1],'baht');
    else assert.deepEqual(initial.state[k],v,k);
  }
  const pos=await read(initial.socket,'snapshot');
  const player=pos.players.find(p=>p.id===initial.player_id);
  assert.equal(player.position[0],43);
  assert.ok(player.run.energy>=54 && player.run.energy<100);
  assert.equal(initial.state.left_clicks,undefined);
  const prefer=(client,object,choice)=>client.socket.send(JSON.stringify({type:'set_left_click',object,choice}));
  const batch={action:'fish_prawns',repeat:true};
  prefer(initial,'trap_1',batch);
  assert.deepEqual((await read(initial.socket,'player_state')).state.left_clicks,{trap_1:batch});
  prefer(initial,'weave_1',batch);
  prefer(initial,'trap_1',{action:'track',repeat:true});
  prefer(initial,'unknown',batch);
  assert.equal(initial.state.tab_hud,undefined);
  const tab_hud={digits:[2,1,3,4,5,6,0],bottom:true,spells:'utility',ready_only:true};
  const setTabs=settings=>initial.socket.send(JSON.stringify({type:'set_tab_hud',settings}));
  setTabs(tab_hud);
  assert.deepEqual((await read(initial.socket,'player_state')).state.tab_hud,tab_hud);
  setTabs({digits:[1,1,3,4,5,6,7]});
  setTabs({digits:[10,2,3,4,5,6,7]});
  assert.equal(initial.state.compact_game,undefined);
  initial.socket.send(JSON.stringify({type:'set_compact_game',enabled:true}));
  const brief=(await read(initial.socket,'player_state')).state;
  assert.equal(brief.compact_game,true);
  assert.deepEqual(brief.journal,initial.state.journal);
  assert.equal(initial.state.xp_hud,undefined);
  const legacyHud={visible:true,source:{skill:'fishing'},mute_drops:true};
  initial.socket.send(JSON.stringify({type:'set_xp_hud',settings:legacyHud}));
  assert.deepEqual((await read(initial.socket,'player_state')).state.xp_hud,
    {...legacyHud,position:'right',size:'normal'});
  const xp_hud={...legacyHud,position:'center',size:'large',detailed_drops:true};
  initial.socket.send(JSON.stringify({type:'set_xp_hud',settings:xp_hud}));
  assert.deepEqual((await read(initial.socket,'player_state')).state.xp_hud,xp_hud);
  initial.socket.send(JSON.stringify({type:'set_xp_hud',settings:{source:{skill:'unknown'}}}));
  initial.socket.send(JSON.stringify({type:'set_goal',skill:'fishing',level:2}));
  await read(initial.socket,'player_state');
  const map_pin={quest:'patch_of_sky'};
  initial.socket.send(JSON.stringify({type:'set_pin',pin:map_pin}));
  const progress=(await read(initial.socket,'player_state')).state;
  assert.deepEqual(progress.map_pin,map_pin);
  assert.deepEqual(progress.xp_hud,xp_hud);
  assert.deepEqual(progress.tab_hud,tab_hud);
  assert.deepEqual(progress.left_clicks,{trap_1:batch});
  assert.deepEqual(progress.skill_xp,saved.skill_xp);
  assert.deepEqual(progress.training_goal,['fishing',2,60]);
  initial.socket.send(JSON.stringify({type:'toggle_run'}));
  const unused=await call('ticket',{username,name},first.cookie);
  const closed=once(initial.socket,'close');
  await call('logout',{},first.cookie);
  await call('ticket',{username,name},first.cookie,401);
  await join(unused.ticket,'join_rejected');
  await closed;
  console.log('Legacy save transfer, session enforcement, logout and outstanding ticket revocation passed.');
  const second=await call('login',user);
  assert.notEqual(first.cookie,second.cookie);
  const fresh=await call('ticket',{name,username},second.cookie);
  assert.equal(fresh.character_id,id);
  const resumed=await join(fresh.ticket);
  assert.deepEqual(resumed.state,{...progress,run_enabled:true});
  assert.equal((await read(resumed.socket,'snapshot')).players.find(p=>p.id===resumed.player_id).run.enabled,true);
  resumed.socket.send(JSON.stringify({type:'set_tab_hud',settings:{}}));
  const resetTabs=(await read(resumed.socket,'player_state')).state;
  assert.equal(resetTabs.tab_hud,undefined);
  assert.deepEqual(resetTabs.xp_hud,xp_hud);
  assert.deepEqual(resetTabs.left_clicks,{trap_1:batch});
  assert.equal(resetTabs.compact_game,true);
  resumed.socket.send(JSON.stringify({type:'set_compact_game',enabled:false}));
  const full=(await read(resumed.socket,'player_state')).state;
  assert.equal(full.compact_game,undefined);
  assert.deepEqual(full.journal,initial.state.journal);
  console.log('Saved work summaries, reconnect and full journal restoration passed.');
  prefer(resumed,'trap_1',null);
  assert.equal((await read(resumed.socket,'player_state')).state.left_clicks,undefined);
  console.log('Station defaults, invalid actions, reconnect and reset passed.');
  console.log('Tab layout, remapping, invalid bindings, reconnect and independent reset passed.');
  const replacement=credentials().password;
  const closedAgain=once(resumed.socket,'close');
  const changed=await call('password',{current_password:user.password,password:replacement},second.cookie);
  await closedAgain;
  await call('login',user,'',401);
  await call('recover',{username,password:user.password,recovery:first.recovery},'',401);
  const reset=await call('recover',{username,password:user.password,recovery:changed.recovery});
  await call('recover',{username,password:replacement,recovery:changed.recovery},'',401);
  await call('ticket',{username,name},changed.cookie,401);
  assert.equal((await call('ticket',{username,name},reset.cookie)).character_id,id);
  const renewed=await join((await call('ticket',{username,name},reset.cookie)).ticket);
  assert.deepEqual(renewed.state.map_pin,map_pin);
  const training={training:{object:'notice_board',action:'read_notice'}};
  const recipe={training:{object:'shade_bench',action:'paint_parasol',supplies:true}};
  for(const invalid of [{...training.training,supplies:true},{object:'wok_station',action:'prawn_wok',supplies:true}]){
    renewed.socket.send(JSON.stringify({type:'set_pin',pin:{training:invalid}}));
  }
  renewed.socket.send(JSON.stringify({type:'set_pin',pin:training}));
  assert.deepEqual((await read(renewed.socket,'player_state')).state.map_pin,training);
  renewed.socket.send(JSON.stringify({type:'set_pin',pin:null}));
  assert.equal((await read(renewed.socket,'player_state')).state.map_pin,undefined);
  // Simulate a write failure scoped to this test character, including its final save.
  const runSql=sql=>execFileSync('php',['-r',`$db=new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB'));
    $db->exec($argv[1]);`,sql]);
  const trigger='simulate_full_disk_'+id;
  runSql(`CREATE TRIGGER ${trigger} BEFORE UPDATE OF progress ON characters WHEN OLD.id=${id}
    BEGIN SELECT RAISE(ABORT,'simulated write failure'); END`);
  try {
    renewed.socket.send(JSON.stringify({type:'set_pin',pin:recipe}));
    await read(renewed.socket,'player_state');
    const done=once(renewed.socket,'close');
    renewed.socket.close();
    await done;
    const retry=await call('ticket',{username,name},reset.cookie);
    assert.match((await join(retry.ticket,'join_rejected')).reason,/pending/);
  } finally { runSql('DROP TRIGGER '+trigger); }
  await new Promise(resolve=>setTimeout(resolve,2400));
  const restored=await join((await call('ticket',{username,name},reset.cookie)).ticket);
  assert.deepEqual(restored.state.map_pin,recipe);
  console.log('Failed saves block stale joins and retry successfully after storage recovers.');
  await call('logout',{},reset.cookie);
  console.log('Fresh session, complete player state, password change, recovery rotation and session invalidation passed.');
} finally {
  clearTimeout(timeout);
  for(const socket of sockets) socket.close();
}
