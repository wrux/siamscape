// Use only a disposable local preview. Messages stay between synthetic clients.
import { ticketFor } from './test-login.mjs';
import { WebSocket } from 'ws';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';

const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
assert.ok(process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const timeout=setTimeout(()=>{throw Error('Chat test timed out');},75000);
const sockets=[];
async function join(prefix,start='bangkok',previous,displayName){
  const name=displayName??previous?.name??prefix+Date.now().toString().slice(-8);
  const ticket=await ticketFor(origin,name,previous?.cookie);
  const socket=new WebSocket(origin.replace('http:','ws:')+'/world',{origin});
  sockets.push(socket);
  const events=[];
  const send=packet=>socket.send(JSON.stringify(packet));
  const wait=type=>new Promise(resolve=>{
    function receive(raw){
      const packet=JSON.parse(raw);
      assert.notEqual(packet.type,'join_rejected');
      if(packet.type===type){socket.off('message',receive);resolve(packet);}
    }
    socket.on('message',receive);
  });
  socket.on('message',raw=>{
    const packet=JSON.parse(raw);
    if(['friend_presence','group_state','group_chat','group_place','group_live','group_spot','whisper','whisper_unavailable','speech','rally','following','ignore_notice'].includes(packet.type))events.push(packet);
    else assert.ok(!raw.toString().includes('ChatTestSecret'));
  });
  await once(socket,'open');
  const welcome=wait('welcome');
  send({type:'join',ticket:ticket.ticket,start});
  const {player_id:id,state}=await welcome;
  return {name,socket,send,wait,events,id,state,cookie:ticket.cookie};
}
try{
  const a=await join('Kwan'), b=await join('Chai'), witness=await join('Anan'), far=await join('Dao','hatyai');
  const msg={type:'whisper',player_id:b.id,text:' ChatTestSecret\n one ',peer_name:'fake',outgoing:false};
  const first=Promise.all([a.wait('whisper'),b.wait('whisper'),far.wait('whisper_unavailable')]);
  far.send(msg);
  a.send(msg);
  a.send({type:'say',text:'too soon'});
  a.send(msg);
  const [sent,received]=await first;
  assert.deepEqual(sent,{type:'whisper',peer_id:b.id,peer_name:b.name,text:'ChatTestSecret one',outgoing:true});
  assert.deepEqual(received,{...sent,peer_id:a.id,peer_name:a.name,outgoing:false});
  b.send({type:'teleport',city:'hatyai'});
  let snapshot;
  do {snapshot=await b.wait('snapshot');}while(!snapshot.players.some(p=>p.id===far.id));
  const reply=a.wait('whisper');
  b.send({...msg,player_id:a.id,text:'ChatTestSecret two'});
  assert.equal((await reply).text,'ChatTestSecret two');
  const changed=b.wait('player_state');
  b.send({type:'set_private_chat',enabled:false});
  assert.equal((await changed).state.private_chat_off,true);
  await delay(980);
  const rejected=a.wait('whisper_unavailable');
  a.send(msg);
  await rejected;
  assert.deepEqual(a.events.map(m=>m.type),['whisper','whisper','whisper_unavailable']);
  assert.equal(b.events.length,2);
  assert.deepEqual(witness.events,[]);
  assert.deepEqual(far.events.map(m=>m.type),['whisper_unavailable']);
  const closed=once(b.socket,'close');
  b.socket.close();
  await closed;
  const next=await join('Chai','bangkok',b);
  assert.equal(next.state.private_chat_off,true);
  assert.notEqual(next.id,b.id);
  const enabled=next.wait('player_state');
  next.send({type:'set_private_chat',enabled:true});
  await enabled;
  await delay(980);
  const stale=a.wait('whisper_unavailable');
  a.send(msg);
  await stale;
  assert.deepEqual(next.events,[]);
  console.log('Whispers passed sender identity, bystander isolation, range, travel, shared cooldown, privacy, saves and stale recipient checks.');

  const request=(actor,packet,type)=>{
    const pending=actor.wait(type);
    actor.send(packet);
    return pending;
  };
  async function leave(actor) {
    const closed=once(actor.socket,'close');
    actor.socket.close();
    await closed;
  }
  const twin=await join('','bangkok',undefined,next.name);
  assert.equal(twin.name,next.name);
  const following=await request(next,{type:'follow',player_id:a.id},'following');
  assert.deepEqual(following.leader,[a.id,a.name]);
  const stopped=next.wait('following');
  const changedList=a.wait('player_state');
  const notice=await request(a,{type:'ignore',player_id:next.id},'ignore_notice');
  assert.equal(notice.ignored,next.id);
  assert.equal((await stopped).leader,null);
  const expected=[{name:next.name,slot:1}];
  assert.deepEqual((await changedList).state.ignored,expected);
  assert.ok(!witness.events.some(p=>p.type==='ignore_notice'));
  await leave(next);
  await leave(a);
  const owner=await join('','bangkok',a), blocked=await join('','bangkok',next);
  assert.deepEqual(owner.state.ignored,expected);
  assert.equal(blocked.state.ignored,undefined);
  assert.notEqual(blocked.id,next.id);
  const proof=witness.wait('speech');
  blocked.send({type:'say',text:'hidden'});
  assert.equal((await proof).player_id,blocked.id);
  const mark=witness.wait('rally');
  blocked.send({type:'rally',point:[0,12]});
  assert.equal((await mark).player_id,blocked.id);
  const publicReply=owner.wait('speech');
  twin.send({type:'say',text:'visible'});
  const visible=await publicReply;
  assert.deepEqual(visible,{type:'speech',player_id:twin.id,player_name:twin.name,text:'visible'});
  blocked.send({type:'follow',player_id:owner.id});
  await delay(980);
  await request(blocked,{type:'whisper',player_id:owner.id,text:'hidden'},'whisper_unavailable');
  await request(owner,{type:'whisper',player_id:blocked.id,text:'hidden'},'whisper_unavailable');
  assert.deepEqual(owner.events.map(p=>p.type),['speech','whisper_unavailable']);
  assert.ok(!blocked.events.some(p=>p.type==='following'));
  const duplicate=await request(owner,{type:'ignore',player_id:blocked.id},'ignore_notice');
  assert.match(duplicate.text,/already ignored/);
  await leave(blocked);
  await delay(250);
  const cleared=await request(owner,{type:'unignore',slot:1},'player_state');
  assert.equal(cleared.state.ignored,undefined);
  const returned=await join('','bangkok',next);
  const heard=owner.wait('speech');
  returned.send({type:'say',text:'back'});
  assert.equal((await heard).player_id,returned.id);
  await leave(twin);
  await delay(250);
  const offline=await request(owner,{type:'ignore',player_id:twin.id},'player_state');
  assert.deepEqual(offline.state.ignored,expected);
  const twinBack=await join('','bangkok',twin);
  const seen=witness.wait('speech');
  twinBack.send({type:'say',text:'still hidden'});
  assert.equal((await seen).player_id,twinBack.id);
  await delay(150);
  assert.ok(!owner.events.some(e=>e.text==='still hidden'));
  console.log('Saved ignores passed matching names, chat, rally, follow cancellation, private replies, redaction, reconnects and offline removal.');

  const host=await join('Nok'), guest=await join('Bee'), third=await join('Lek');
  const group=action=>({type:'group',action});
  const invite=target=>group({kind:'invite',player_id:target.id});
  const respond=(token,accept=true)=>group({kind:'respond',token,accept});
  const send=(revision,text)=>group({kind:'send',revision,text,player_name:'Fake'});
  const state=p=>p.wait('group_state');
  const unavailable=await request(far,invite(host),'group_state');
  assert.match(unavailable.text,/unavailable/);
  const offer=async target=>{
    const pending=state(target);
    const notice=await request(host,invite(target),'group_state');
    assert.match(notice.text,/Invited/);
    const {invitation:[token,leader]}=await pending;
    assert.equal(leader,host.name);
    return token;
  };
  const token=await offer(guest);
  await delay(2080);
  assert.match((await request(host,invite(third),'group_state')).text,/pending/);
  witness.send(respond(token));
  guest.send(respond(token+1));
  const pair=Promise.all([state(host),state(guest)]);
  guest.send(respond(token));
  const [one,two]=await pair;
  assert.deepEqual(one,two);
  assert.deepEqual(one.members,[[host.id,host.name],[guest.id,guest.name]]);
  const outsiders=await request(witness,send(one.revision,'intrusion'),'group_state');
  assert.deepEqual(outsiders.members,[]);
  const pairSpeech=Promise.all([host.wait('group_chat'),guest.wait('group_chat')]);
  host.send(send(one.revision,' ChatTestSecret\n group '));
  host.send({type:'say',text:'leaked'});
  for(const line of await pairSpeech){
    assert.deepEqual(line,{type:'group_chat',player_id:host.id,player_name:host.name,text:'ChatTestSecret group'});
  }
  await delay(2100);
  const another=await offer(third);
  const trio=Promise.all([state(host),state(guest),state(third)]);
  third.send(respond(another));
  const [three]=await trio;
  assert.equal(three.members.length,3);
  assert.notEqual(one.revision,three.revision);
  const rejectedDraft=await request(host,send(one.revision,'stale'),'group_state');
  assert.match(rejectedDraft.text,/not sent/);
  const share=(revision,object_id)=>group({kind:'share_place',revision,object_id,player_id:witness.id});
  const stalePlace=await request(host,share(one.revision,'trap_1'),'group_state');
  assert.match(stalePlace.text,/Group changed/);
  const invalid=await request(third,share(three.revision,'missing_place'),'group_state');
  assert.match(invalid.text,/Unknown place/);
  const outsidePlace=await request(witness,share(three.revision,'trap_1'),'group_state');
  assert.deepEqual(outsidePlace.members,[]);
  guest.send({type:'teleport',city:'hatyai'});
  while(!(await guest.wait('snapshot')).players.some(p=>p.id===far.id)){}
  const shared=Promise.all([host,guest,third].map(p=>p.wait('group_place')));
  guest.send(share(three.revision,'south_trap'));
  const spot=revision=>group({kind:'share_spot',revision,position:[17,29],player_id:witness.id});
  guest.send(spot(three.revision));
  guest.send(share(three.revision,'trap_1'));
  for(const packet of await shared){
    assert.deepEqual(packet,{type:'group_place',revision:three.revision,player_id:guest.id,object_id:'south_trap'});
  }
  await delay(3100);
  assert.match((await request(host,spot(one.revision),'group_state')).text,/Group changed/);
  assert.deepEqual((await request(witness,spot(three.revision),'group_state')).members,[]);
  const [x,,z]=(await guest.wait('snapshot')).players.find(p=>p.id===guest.id).position;
  const meeting=Promise.all([host,guest,third].map(p=>p.wait('group_spot')));
  guest.send(spot(three.revision));
  guest.send(share(three.revision,'trap_1'));
  for(const packet of await meeting){
    assert.deepEqual(packet,{type:'group_spot',revision:three.revision,player_id:guest.id,position:[x,z]});
  }
  const live=(revision,enabled)=>group({kind:'live_map',revision,enabled,position:[17,29],player_id:witness.id});
  const updates=()=>Promise.all([host,guest,third].map(p=>p.wait('group_live')));
  const liveEvents=p=>p.events.filter(e=>e.type==='group_live');
  guest.send(live(one.revision,true));
  witness.send(live(three.revision,true));
  const startLive=updates();
  guest.send(live(three.revision,true));
  for(const packet of await startLive){
    assert.deepEqual(packet,{type:'group_live',revision:three.revision,player_id:guest.id,position:[x,z]});
  }
  const moved=updates();
  guest.send({type:'teleport',city:'bangkok'});
  const movedPackets=await moved;
  const [mx,,mz]=(await guest.wait('snapshot')).players.find(p=>p.id===guest.id).position;
  assert.notDeepEqual([mx,mz],[x,z]);
  for(const packet of movedPackets)assert.deepEqual(packet.position,[mx,mz]);
  const liveStopped=updates();
  guest.send(live(three.revision,false));
  for(const packet of await liveStopped)assert.equal(packet.position,null);
  guest.send({type:'teleport',city:'hatyai'});
  const thirdLive=updates();
  third.send(live(three.revision,true));
  for(const packet of await thirdLive)assert.equal(packet.player_id,third.id);
  const afterTravel=Promise.all([host,guest,third].map(p=>p.wait('group_chat')));
  guest.send(send(three.revision,'across cities'));
  for(const line of await afterTravel)assert.equal(line.text,'across cities');
  const direct=guest.wait('whisper');
  third.send({type:'whisper',player_id:guest.id,text:'across the roster'});
  assert.equal((await direct).peer_id,third.id);
  const reduced=Promise.all([state(guest),state(third)]);
  await leave(host);
  const [remaining]=await reduced;
  assert.deepEqual(remaining.members,[[guest.id,guest.name],[third.id,third.name]]);
  third.send({type:'teleport',city:'hatyai'});
  await delay(900);
  for(const p of [host,guest,third])assert.equal(liveEvents(p).length,4);
  for(const p of [witness,far])assert.equal(liveEvents(p).length,0);
  console.log('Live map authority, privacy, travel, stop and roster reset passed.');
  const split=Promise.all([state(guest),state(third)]);
  third.send({type:'ignore',player_id:guest.id});
  for(const packet of await split)assert.deepEqual(packet.members,[]);
  await delay(150);
  for(const p of [far,witness,host,guest,third]){
    const spots=p.events.filter(e=>e.type==='group_spot');
    assert.equal(spots.length,[far,witness].includes(p)?0:1);
    const destinations=p.events.filter(e=>e.type==='group_place').map(e=>e.object_id);
    assert.deepEqual(destinations,[far,witness].includes(p)?[]:['south_trap']);
  }
  for(const p of [far,witness,guest,third]){
    const lines=p.events.filter(e=>e.type==='group_chat').map(e=>e.text);
    assert.deepEqual(lines,p===guest?['ChatTestSecret group','across cities']:p===third?['across cities']:[]);
    assert.ok(!p.events.some(e=>e.text==='leaked'));
  }
  console.log('Group invitations, identity, channel isolation, stale drafts, travel, leadership and ignore checks passed.');

  third.send({type:"teleport",city:"bangkok"});
  while(!(await third.wait("snapshot")).players.some(p=>p.id===witness.id)){}
  const lead=await join('Wan'), visitor=await join('Kit');
  const ask=async who=>{
    const pending=state(who);
    const notice=await request(lead,invite(who),'group_state');
    assert.match(notice.text,/Invited/);
    return (await pending).invitation[0];
  };
  const declined=await request(visitor,respond(await ask(visitor),false),'group_state');
  assert.equal(declined.invitation,null);
  assert.deepEqual(declined.members,[]);
  const party=[lead];
  let full;
  for(const member of [visitor,third,witness,owner]){
    await delay(2080);
    const token=await ask(member);
    party.push(member);
    const ready=Promise.all(party.map(state));
    member.send(respond(token));
    [full]=await ready;
    assert.deepEqual(full.members.map(([id])=>id),party.map(p=>p.id));
  }
  await delay(2080);
  const outside=await join('Sun');
  assert.match((await request(lead,invite(outside),'group_state')).text,/unavailable/);
  const left=Promise.all(party.map(state));
  visitor.send(group({kind:'leave',revision:full.revision}));
  const afterLeave=await left;
  assert.deepEqual(afterLeave[1].members,[]);
  assert.equal(afterLeave[0].members.length,4);
  const disabled=Promise.all([state(lead),state(witness)]);
  witness.send({type:'set_private_chat',enabled:false});
  const [remainingGroup,former]=await disabled;
  assert.equal(remainingGroup.members.length,3);
  assert.deepEqual(former.members,[]);
  await delay(2080);
  assert.match((await request(lead,invite(witness),'group_state')).text,/unavailable/);
  console.log('Group decline, five-member capacity, explicit leave and privacy checks passed.');

  // Only the current leader can manage another member in the displayed roster.
  const manage=(kind,roster,target)=>group({kind,revision:roster.revision,player_id:target.id});
  const reject=async (actor,kind,roster,target)=>{
    const notice=await request(actor,manage(kind,roster,target),'group_state');
    assert.match(notice.text,/unchanged/);
    return notice;
  };
  const peers=[lead,third,owner];
  for(const kind of ['transfer','remove']){
    await reject(third,kind,remainingGroup,owner);
    await reject(lead,kind,remainingGroup,lead);
    await reject(lead,kind,remainingGroup,outside);
    await reject(lead,kind,full,third);
  }
  const handoff=async (from,to,current,order)=>{
    const notices=Promise.all(peers.map(state));
    from.send(manage('transfer',current,to));
    const updates=await notices;
    for(const packet of updates){
      assert.deepEqual(packet,updates[0]);
      assert.notEqual(packet.revision,current.revision);
      assert.deepEqual(packet.members.map(([id])=>id),order.map(p=>p.id));
    }
    return updates[0];
  };
  const transferred=await handoff(lead,third,remainingGroup,[third,lead,owner]);
  await reject(lead,'remove',transferred,owner);
  const last=await handoff(third,owner,transferred,[owner,lead,third]);
  const removal=Promise.all(peers.map(state));
  owner.send(manage('remove',last,third));
  const [survivors,removedMember,leader]=await removal;
  assert.deepEqual(survivors,leader);
  assert.deepEqual(leader.members.map(([id])=>id),[owner.id,lead.id]);
  assert.deepEqual(removedMember.members,[]);
  assert.match(removedMember.text,/removed/);
  assert.match((await request(third,send(last.revision,'past member'),'group_state')).text,/not sent/);
  const privateLine=Promise.all([lead,owner].map(p=>p.wait('group_chat')));
  owner.send(send(leader.revision,'two remaining'));
  await privateLine;
  const closing=Promise.all([state(lead),state(owner)]);
  owner.send(manage('remove',leader,lead));
  for(const packet of await closing)assert.deepEqual(packet.members,[]);
  assert.ok(!third.events.some(e=>e.text==='two remaining'));
  console.log('Leader handoffs, stale controls, removal, audience isolation and group closure passed.');

  const mai=await join('Mai'), lek=await join('Lek'), namesake=await join('', 'bangkok',undefined,lek.name);
  const add=peer=>({type:'add_friend',player_id:peer.id});
  const presence=p=>p.wait('friend_presence').then(packet=>packet.online);
  const listed=await request(mai,add(lek),'player_state');
  assert.deepEqual(listed.state.friends,[{slot:1,name:lek.name}]);
  await delay(250);
  assert.ok(!mai.events.some(e=>e.type==='friend_presence'));
  assert.match((await request(mai,add(lek),'ignore_notice')).text,/already/);
  const mutual=Promise.all([presence(mai),presence(lek)]);
  lek.send(add(mai));
  assert.deepEqual(await mutual,[[[1,lek.id]],[[1,mai.id]]]);
  assert.deepEqual(namesake.events,[]);
  const hidden=Promise.all([presence(mai),presence(lek)]);
  lek.send({type:'set_private_chat',enabled:false});
  assert.deepEqual(await hidden,[[],[]]);
  const shown=Promise.all([presence(mai),presence(lek)]);
  lek.send({type:'set_private_chat',enabled:true});
  await shown;
  const friendOffline=presence(mai);
  await leave(lek);
  assert.deepEqual(await friendOffline,[]);
  const friendReturned=presence(mai);
  const back=await join('', 'hatyai',lek);
  assert.notEqual(back.id,lek.id);
  assert.deepEqual(back.state.friends,[{slot:1,name:mai.name}]);
  assert.deepEqual(await friendReturned,[[1,back.id]]);
  // Online friendship must not extend either player's world visibility.
  for (const [viewer,distant] of [[mai,back],[back,mai]]) {
    const snapshot=await viewer.wait('snapshot');
    assert.ok(snapshot.players.some(p=>p.id===viewer.id));
    assert.ok(!snapshot.players.some(p=>p.id===distant.id));
  }
  const remote=back.wait('whisper');
  mai.send({...msg,player_id:back.id});
  assert.equal((await remote).peer_id,mai.id);
  assert.deepEqual(namesake.events,[]);
  const removed=Promise.all([presence(mai),presence(back)]);
  assert.equal((await request(mai,{type:'remove_friend',slot:1},'player_state')).state.friends,undefined);
  assert.deepEqual(await removed,[[],[]]);
  await delay(250);
  const restored=presence(mai);
  mai.send(add(back));
  await restored;
  await delay(250);
  const blockedPresence=presence(back);
  const afterBlock=await request(mai,{type:'ignore',player_id:back.id},'player_state');
  assert.equal(afterBlock.state.friends,undefined);
  assert.deepEqual(await blockedPresence,[]);
  assert.ok(!namesake.events.some(e=>e.type==='friend_presence'));
  console.log('Mutual friends passed saved identities, same-name isolation, privacy, reconnect, remote whisper, removal and ignore checks.');

  // Friends-only checks the recipient's identity list on every delivery.
  const inbox=await join('Noi'), allowed=await join('Fon');
  const stranger=await join('', 'bangkok',undefined,allowed.name);
  const audience=(actor,mode)=>request(actor,{type:'set_private_audience',mode},'player_state');
  const tell=target=>({...msg,player_id:target.id});
  const oldContact=inbox.wait('whisper');
  stranger.send(tell(inbox));
  await oldContact;
  const pendingInvite=state(inbox);
  const firstInviteAt=Date.now();
  stranger.send(invite(inbox));
  const oldToken=(await pendingInvite).invitation[0];
  await request(inbox,add(allowed),'player_state');
  const expired=state(inbox);
  const restricted=await audience(inbox,'friends');
  assert.equal(restricted.state.private_friends_only,true);
  assert.equal(restricted.state.private_chat_off,undefined);
  assert.equal((await expired).invitation,null);
  inbox.send(respond(oldToken));
  const accepted=inbox.wait('whisper');
  allowed.send(tell(inbox));
  assert.equal((await accepted).peer_id,allowed.id);
  await delay(1050);
  assert.equal((await request(stranger,tell(inbox),'whisper_unavailable')).peer_id,inbox.id);
  assert.equal(inbox.events.filter(e=>e.type==='whisper').length,2);
  assert.ok(!inbox.events.some(e=>e.type==='friend_presence'||e.members?.length));
  const newInvite=state(inbox);
  allowed.send(invite(inbox));
  const newToken=(await newInvite).invitation[0];
  const joined=Promise.all([state(inbox),state(allowed)]);
  inbox.send(respond(newToken));
  const [roster]=await joined;
  assert.equal(roster.members.length,2);
  await request(inbox,{type:'remove_friend',slot:1},'player_state');
  assert.equal((await request(allowed,tell(inbox),'whisper_unavailable')).peer_id,inbox.id);
  const groupLine=inbox.wait('group_chat');
  inbox.send(send(roster.revision,'still grouped'));
  await groupLine;
  await leave(inbox);
  const reopened=await join('','bangkok',inbox);
  assert.equal(reopened.state.private_friends_only,true);
  // The same inviter must wait two seconds between requests.
  await delay(Math.max(0,firstInviteAt+2200-Date.now()));
  assert.match((await request(stranger,invite(reopened),'group_state')).text,/unavailable/);
  const offMode=await audience(reopened,'off');
  assert.equal(offMode.state.private_chat_off,true);
  assert.equal(offMode.state.private_friends_only,undefined);
  const onMode=await audience(reopened,'on');
  assert.equal(onMode.state.private_chat_off,undefined);
  assert.equal(onMode.state.private_friends_only,undefined);
  await delay(1050);
  const openAgain=reopened.wait('whisper');
  stranger.send(tell(reopened));
  assert.equal((await openAgain).peer_id,stranger.id);
  console.log('Friends-only passed namesakes, pending invitations, past contacts, teammates, removal and reconnect.');
} finally {
  for(const socket of sockets) socket.close();
  clearTimeout(timeout);
}
