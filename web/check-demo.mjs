import { api } from './test-login.mjs';
import { WebSocket } from 'ws';
import { once } from 'node:events';
import assert from 'node:assert/strict';

const host='127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin='http://'+host;
const sockets=[];
const timer=setTimeout(()=>{throw Error('Test character timeout');},35000);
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
  const quick=(item_id,enabled=true)=>({type:'set_quick_item',item_id,enabled});
  for(const id of ['river_sash','baht','bamboo','unknown']){
    first.socket.send(JSON.stringify(quick(id)));
  }
  const enabled=await first.request(quick('basket'),'player_state');
  assert.deepEqual(enabled.state.quick_items,['basket']);
  const both=await first.request(quick('balm'),'player_state');
  assert.deepEqual(both.state.quick_items,['balm','basket']);
  assert.deepEqual(both.state.inventory,first.state.inventory);
  assert.deepEqual(both.state.worn,['boxing_wraps','basket']);
  const slots=first.state.pack_slots;
  const settings={digits:[1,2,3,4,5,6,7],bottom:false,insert_stacks:true,labels:'expanded'};
  const prefs=await first.request({type:'set_tab_hud',settings},'player_state');
  assert.deepEqual(prefs.state.tab_hud,settings);
  const insert={type:'move_item',from:3,to:0,item_id:slots[3],swap:slots[0],insert:true};
  const reordered=(await first.request(insert,'player_state')).state;
  assert.deepEqual(reordered.pack_slots,[slots[3],...slots.slice(0,3),...slots.slice(4)]);
  assert.deepEqual(reordered.inventory,first.state.inventory);
  assert.deepEqual(reordered.worn,['boxing_wraps','basket']);
  first.socket.send(JSON.stringify(insert)); // A stale drag cannot reorder a second time.
  const {state}=await first.request({type:'interact',object_id:'exchange_counter',interaction_id:'sort_goods'},'player_state');
  assert.equal(first.state.diary_stamps,undefined);
  assert.deepEqual(state.diary_stamps,['sort_goods']);
  assert.ok(state.journal.some(line=>line.startsWith('City diary 1/')));
  assert.equal(state.inventory.holy_basil,31);
  assert.deepEqual(state.pack_slots,reordered.pack_slots);
  const closed=once(first.socket,'close');
  first.socket.close();
  await closed;
  await api(origin,'logout',{},first.cookie);
  assert.equal((await api(origin,'session',{},first.browser)).test_saved,true);
  assert.equal((await api(origin,'session')).test_saved,false);
  const second=await enter();
  assert.notEqual(first.id,second.id);
  assert.equal(second.state.inventory.holy_basil,30);
  assert.deepEqual(second.state.pack_slots,slots);
  assert.equal(second.state.tab_hud,undefined);
  assert.equal(second.state.quick_items,undefined);
  const resumed=await enter(first.browser);
  assert.equal(first.id,resumed.id);
  assert.deepEqual(resumed.state,state);
  assert.deepEqual(resumed.state.quick_items,['balm','basket']);
  const reset=await resumed.request(quick('basket',false),'player_state');
  assert.deepEqual(reset.state.quick_items,['balm']);
  assert.equal(resumed.state.tab_hud.labels,'expanded');
  assert.equal(second.state.diary_stamps,undefined);
  console.log('City diary stamp persisted privately across sign-in.');
  console.log('Inventory insertion, saved mode and independent layouts passed.');
  async function seeGear(expected){
    for(let i=0;i<15;i++){
      const [raw]=await once(second.socket,'message');
      const packet=JSON.parse(raw);
      const actor=packet.players?.find(p=>p.id===resumed.player_id);
      if(!actor || (actor.worn??[]).length!==expected.length)continue;
      assert.deepEqual(actor.worn??[],expected);
      assert.equal(actor.inventory,undefined);
      assert.equal(actor.quick_items,undefined);
      assert.equal(actor.can_trade ?? false,false);
      assert.equal(packet.players.find(p=>p.id===second.player_id).can_trade ?? false,false);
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
  const chest=(actor,city,order)=>actor.request({type:'storage',object_id:'chest_'+city,order},'storage');
  const deposit={kind:'deposit',item:'basket',quantity:2};
  assert.match((await chest(distant,'bangkok',deposit)).notice,/closer/);
  assert.match((await chest(distant,'hatyai',{...deposit,quantity:999})).notice,/Not enough/);
  const keep={kind:'keep_slots',enabled:true};
  assert.match((await chest(distant,'bangkok',keep)).notice,/closer/);
  assert.match((await chest(distant,'hatyai',keep)).notice,/keep their places/);
  const custom={kind:'deposit',item:'baht',quantity:17};
  assert.match((await chest(distant,'hatyai',custom)).notice,/Stored 17/);
  assert.match((await chest(distant,'hatyai',{...custom,kind:'withdraw'})).notice,/Withdrew 17/);
  assert.match((await chest(distant,'hatyai',deposit)).notice,/Stored 2/);
  const closeActor=async actor=>{
    const closed=once(actor.socket,'close');
    actor.socket.close();
    await closed;
    await api(origin,'logout',{},actor.cookie);
  };
  await closeActor(distant);
  const north=await enter(distant.browser,'chiang-rai');
  assert.deepEqual(north.state.storage,{basket:2});
  assert.equal(north.state.inventory.basket,3);
  assert.equal(north.state.keep_slots,true);
  assert.deepEqual(north.state.chest_slots,['baht','basket']);
  const atNorth=order=>chest(north,'chiang-rai',order).then(reply=>reply.notice);
  const release={kind:'release_slot',item:'basket'};
  const spare={kind:'withdraw_spare',item:'basket'};
  assert.match(await atNorth(release),/no longer empty/);
  assert.match(await atNorth(spare),/Withdrew 1/);
  assert.match(await atNorth(spare),/at least two/);
  assert.match(await atNorth({...deposit,quantity:1}),/Stored 1/);
  assert.match((await chest(second,'hatyai',{...deposit,kind:'withdraw'})).notice,/closer/);
  assert.match((await chest(north,'chiang-rai',{...deposit,kind:'withdraw'})).notice,/Withdrew 2/);
  assert.match(await atNorth(release),/Released/);
  assert.match(await atNorth(release),/no longer empty/);
  await wear(north,'basket');
  await wear(north,'boxing_wraps');
  assert.match((await chest(north,'chiang-rai',{kind:'store_spare'})).notice,/Worn gear/);
  await closeActor(north);
  const again=await enter(north.browser,'bangkok');
  assert.deepEqual(again.state.inventory,{boxing_wraps:1,basket:1});
  assert.deepEqual(again.state.worn,['basket','boxing_wraps']);
  assert.equal(again.state.storage.basket,4);
  assert.equal(again.state.storage.baht,2500);
  assert.equal(again.state.chest_slots[0],'baht');
  assert.deepEqual(new Set(again.state.chest_slots),new Set(Object.keys(again.state.storage)));
  assert.equal(again.state.chest_slots.length,Object.keys(again.state.storage).length);
  console.log('Saved chest placeholders, release, bulk refill and leave-one withdrawals passed.');
  for(const [id,n] of Object.entries(distant.state.inventory)){
    assert.equal((again.state.inventory[id]??0)+(again.state.storage[id]??0),n,id);
  }
  const other=await enter('','bangkok');
  assert.match((await chest(other,'bangkok',{...deposit,kind:'withdraw'})).notice,/Not enough/);
  assert.match((await chest(again,'bangkok',{...deposit,quantity:1})).notice,/Stored 1/);
  const finalState=await wear(again,'boxing_wraps',false);
  assert.equal(finalState.state.worn,undefined);
  assert.deepEqual(finalState.state.inventory,{boxing_wraps:1});
  assert.equal(finalState.state.storage.basket,5);
  const combat = async (actor,input) => (await actor.request({type:'combat',input},'player_state')).state;
  const choose = (actor,category,style)=>combat(actor,{kind:'style',category,style});
  again.socket.send(JSON.stringify({type:'combat',input:{kind:'style',category:'wraps',style:'hook'}}));
  assert.deepEqual((await choose(again,'unarmed','block')).combat_styles,{unarmed:'block'});
  await wear(again,'boxing_wraps');
  await choose(again,'wraps','hook');
  await combat(again,{kind:'auto',enabled:false});
  again.socket.send(JSON.stringify({type:'combat',input:{kind:'prayer',id:'dawn'}}));
  again.socket.send(JSON.stringify({type:'combat',input:{kind:'prayer',id:'missing'}}));
  assert.equal((await combat(again,{kind:'prayer',id:'tiger'})).quick_prayer,'tiger');
  await closeActor(again);
  const fighter=await enter(again.browser,'yard');
  assert.deepEqual(fighter.state.combat_styles,{unarmed:'block',wraps:'hook'});
  assert.equal(fighter.state.manual_combat,true);
  assert.equal(fighter.state.quick_prayer,'tiger');
  console.log('Locked and unknown prayers rejected, saved quick prayer restored.');
  assert.deepEqual(fighter.state.worn,['boxing_wraps']);
  const armOpener=enabled=>({kind:'opening_special',enabled});
  const freshFighter=await enter('','gym');
  freshFighter.socket.send(JSON.stringify({type:'combat',input:armOpener(true)}));
  assert.equal((await wear(freshFighter,'boxing_wraps')).state.opening_special,undefined);
  assert.equal((await combat(freshFighter,armOpener(true))).opening_special,true);
  assert.equal((await combat(freshFighter,armOpener(false))).opening_special,undefined);
  await combat(freshFighter,armOpener(true));
  await closeActor(freshFighter);
  const balanced=await enter(freshFighter.browser,'gym');
  assert.equal(balanced.state.opening_special,true);
  const chosen=await choose(balanced,'wraps','balanced');
  assert.equal(chosen.combat_styles.wraps,'balanced');
  const seenMotions=new Set();
  let sawOpener=false;
  function watchStyle(raw) {
    const packet=JSON.parse(raw);
    if(packet.type!=='snapshot')return;
    const job=packet.work.find(w=>w.owner===balanced.player_id);
    if(job?.bout){
      seenMotions.add(job.bout.motion);
      if(job.bout.charged && job.bout.special===4)sawOpener=true;
    }
  }
  fighter.socket.on('message',watchStyle);
  const consumed=await balanced.request({type:'interact',object_id:'somchai',interaction_id:'spar_green'},'player_state');
  assert.equal(consumed.state.opening_special,undefined);
  assert.deepEqual(consumed.state.skill_xp,balanced.state.skill_xp);
  const shared=await new Promise(resolve=>{
    function observe(raw) {
      const packet=JSON.parse(raw);
      if(packet.type!=='player_state')return;
      balanced.socket.off('message',observe);
      resolve(packet.state);
    }
    balanced.socket.on('message',observe);
  });
  assert.ok(sawOpener,'A second player should see the charged opener');
  fighter.socket.off('message',watchStyle);
  assert.deepEqual([...seenMotions],['mixed']);
  const expected={...balanced.state.skill_xp};
  for(const [id,xp] of Object.entries({muay_thai:12,strength:11,defence:11,vitality:12})){
    expected[id]+=xp;
  }
  assert.deepEqual(shared.skill_xp,expected);
  await closeActor(balanced);
  const restored=await enter(balanced.browser);
  assert.deepEqual(restored.state.skill_xp,expected);
  assert.equal(restored.state.combat_styles.wraps,'balanced');
  assert.equal(restored.state.opening_special,undefined);
  await closeActor(restored);
  console.log('Shared style, queued opener, exact XP allocation and restored combat selection passed.');
  const caster=await enter();
  const visibleCast=async active=>{
    for(let i=0;i<35;i++){
      const [raw]=await once(second.socket,'message');
      const packet=JSON.parse(raw);
      if(packet.type!=='snapshot')continue;
      const job=packet.work.find(w=>w.owner===caster.player_id);
      if(active && job){
        assert.equal(job.interaction_id,'spell_dew');
        assert.equal(job.object_id,'');
        return;
      }
      if(!active && !job)return;
    }
    assert.fail('Missing shared casting update');
  };
  for(const spell of ['sort_goods','spell_moon','spell_silk','spell_dew']){
    caster.socket.send(JSON.stringify({type:'cast',spell,repeat:true}));
  }
  await visibleCast(true);
  caster.socket.send(JSON.stringify({type:'stop_gathering'}));
  await visibleCast(false);
  const cast=(await caster.request({type:'cast',spell:'spell_dew'},'player_state')).state;
  assert.equal(cast.inventory.holy_basil,28);
  assert.equal(cast.inventory.balm,6);
  assert.equal(cast.skill_xp.sak_yant,9209);
  await closeActor(caster);
  const savedCast=await enter(caster.browser);
  assert.deepEqual(savedCast.state,cast);
  assert.equal(second.state.inventory.holy_basil,30);
  assert.deepEqual(second.state.pack_slots,slots);
  assert.equal(second.state.tab_hud,undefined);
  assert.equal(second.state.quick_items,undefined);
  const mage=await enter('','yard');
  const autocast=spell=>({kind:'autocast',spell});
  mage.socket.send(JSON.stringify({type:'combat',input:autocast('spell_dew')}));
  assert.equal((await combat(mage,autocast('flare'))).autocast,'flare');
  // Observe all three exchanges independently of the fighter's private rewards.
  const impacts=new Set();
  function watchHits(raw){
    const packet=JSON.parse(raw);
    if(packet.type!=='snapshot')return;
    for(const hit of packet.hits??[]){
      if(hit.target.trainer==='kru_dao')impacts.add('trainer '+hit.amount);
      if(hit.target.player===mage.player_id)impacts.add('player '+hit.amount);
    }
  }
  second.socket.on('message',watchHits);
  const payouts=[];
  function recordPayout(raw){
    const packet=JSON.parse(raw);
    if(packet.type==='player_state')payouts.push(packet.state);
  }
  mage.socket.on('message',recordPayout);
  const resultPromise=mage.request({type:'interact',object_id:'kru_dao',interaction_id:'spar_red'},'player_state');
  const nextBout=async()=>{
    for(let i=0;i<30;i++){
      const [raw]=await once(second.socket,'message');
      const packet=JSON.parse(raw);
      const bout=packet.work?.find(w=>w.owner===mage.player_id)?.bout;
      if(bout)return bout;
    }
    assert.fail('Nearby player did not see autocast');
  };
  const opening=await nextBout();
  assert.equal(opening.spell,'flare');
  assert.equal(opening.power,14);
  assert.equal(opening.special,0);
  mage.socket.send(JSON.stringify({type:'combat',input:autocast(null)}));
  const firstHit=(await resultPromise).state;
  assert.equal(firstHit.skill_xp.sak_yant,mage.state.skill_xp.sak_yant+52);
  assert.equal(firstHit.skill_xp.vitality,mage.state.skill_xp.vitality+17);
  assert.deepEqual(firstHit.inventory,mage.state.inventory);
  while(payouts.length<2) await once(mage.socket,'message');
  mage.socket.off('message',recordPayout);
  const victory=payouts[1];
  assert.equal(victory.inventory.boxing_wraps,mage.state.inventory.boxing_wraps+1);
  for(let i=0;i<12&&!impacts.has('trainer 2');i++)await once(second.socket,'message');
  second.socket.off('message',watchHits);
  assert.deepEqual(impacts,new Set(['trainer 14','player 1','trainer 2']));
  console.log('Nearby observer saw both damage directions and the final capped hit.');
  assert.equal(victory.skill_xp.sak_yant,mage.state.skill_xp.sak_yant+60);
  assert.equal(victory.skill_xp.vitality,mage.state.skill_xp.vitality+20);
  assert.equal(victory.skill_xp.muay_thai,mage.state.skill_xp.muay_thai);
  await closeActor(mage);
  const returned=await enter(mage.browser);
  assert.equal(returned.state.autocast,'flare');
  assert.equal((await combat(returned,autocast(null))).autocast,undefined);
  assert.deepEqual(returned.state.skill_xp,victory.skill_xp);
  console.log('Visible spell turns, per-hit Magic XP, saved autocast and return to melee passed.');
  const interrupted=await enter('','yard');
  await combat(interrupted,autocast('flare'));
  await combat(interrupted,{kind:'auto',enabled:false});
  for (;;) {
    const [raw]=await once(interrupted.socket,'message');
    const packet=JSON.parse(raw);
    if(packet.type==='snapshot' && !packet.work.some(w=>w.object_id==='kru_dao'))break;
  }
  const partial=(await interrupted.request({type:'interact',object_id:'kru_dao',interaction_id:'spar_red'},'player_state')).state;
  assert.deepEqual(partial.skill_xp,firstHit.skill_xp);
  await closeActor(interrupted);
  const resumedHit=await enter(interrupted.browser);
  assert.deepEqual(resumedHit.state.skill_xp,partial.skill_xp);
  assert.deepEqual(resumedHit.state.inventory,interrupted.state.inventory);
  console.log('Disconnect after one hit preserves earned XP without victory loot.');
  const festival=await enter('','gym');
  const purchase={type:'interact',object_id:'somchai',interaction_id:'buy_bands'};
  const bought=(await festival.request(purchase,'player_state')).state;
  assert.equal(bought.inventory.baht,festival.state.inventory.baht-8);
  assert.equal(bought.inventory.festival_bands,1);
  await wear(festival,'boxing_wraps');
  await combat(festival,armOpener(true));
  const dressed=(await wear(festival,'festival_bands')).state;
  assert.deepEqual(dressed.worn,['festival_bands']);
  assert.equal(dressed.opening_special,undefined);
  await choose(festival,'festival','shelter');
  let sawRing=false;
  function watchRing(raw){
    const packet=JSON.parse(raw);
    if(packet.type!=='snapshot')return;
    const actor=packet.players.find(p=>p.id===festival.player_id);
    const bout=packet.work.find(w=>w.owner===festival.player_id)?.bout;
    if(bout && actor?.worn?.includes('festival_bands')){
      assert.equal(bout.special,0);
      assert.equal(bout.motion,'ring');
      assert.equal(bout.power,10);
      sawRing=true;
    }
  }
  second.socket.on('message',watchRing);
  const startXp=festival.state.skill_xp;
  const openingRing=(await festival.request({...purchase,interaction_id:'spar_green'},'player_state')).state;
  assert.equal(openingRing.skill_xp.archery,startXp.archery+14);
  assert.equal(openingRing.skill_xp.defence,startXp.defence+14);
  const finishRing=await new Promise(resolve=>{
    function onUpdate(raw){
      const packet=JSON.parse(raw);
      if(packet.type!=='player_state')return;
      festival.socket.off('message',onUpdate);
      resolve(packet.state);
    }
    festival.socket.on('message',onUpdate);
  });
  second.socket.off('message',watchRing);
  assert.ok(sawRing);
  assert.deepEqual(finishRing.skill_xp,{...startXp,archery:startXp.archery+17,
    defence:startXp.defence+17,vitality:startXp.vitality+12});
  await closeActor(festival);
  const returning=await enter(festival.browser,'gym');
  assert.deepEqual(returning.state.skill_xp,finishRing.skill_xp);
  assert.equal(returning.state.combat_styles.festival,'shelter');
  assert.deepEqual(returning.state.worn,['festival_bands']);
  console.log('Festival purchase, visible ring turns, Ranged and Defence XP and saved gear passed.');
  console.log('Visible casts, cancellation, reagent costs, Magic XP and reconnect passed.');
  console.log('Equipment-specific style validation, saved choices and auto retaliate passed.');
  console.log('City storage, distance, private stacks, bulk deposit, equipment and saved totals passed.');
  console.log('Test login, inventory, XP, exchange isolation, independent players and saved progress passed.');
} finally {
  for (const socket of sockets) socket.close();
  clearTimeout(timer);
}
