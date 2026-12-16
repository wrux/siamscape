import { ticketFor } from './test-login.mjs';
// Run against a preview served by serve.mjs. Uses a fresh save key per run.
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { once } from 'node:events';
const host = '127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4173);
const timeout = setTimeout(() => { throw Error('Timed out waiting for world update'); }, 115000);
const clients = [];
const send = (client, msg) => client.send(JSON.stringify(msg));
async function join(name,start) {
  const {ticket}=await ticketFor('http://'+host,name);
  const socket = new WebSocket('ws://' + host + '/world', {origin:'http://' + host});
  clients.push(socket);
  const greeted = wait(socket, msg => msg.type === 'welcome');
  await once(socket,'open');
  send(socket, {type:'join',name,account_id:name,start,ticket});
  const welcome = await greeted;
  socket.player = welcome.player_id;
  let previousTick;
  socket.on('message', data => {
    const packet = JSON.parse(data);
    if (packet.type === 'player_state') {
      assert.equal(packet.player_id,socket.player,'Another character received a private update');
    }
    if (packet.type === 'snapshot') {
      if (previousTick !== undefined) assert.equal(packet.tick,previousTick+1,'Snapshot out of order');
      previousTick = packet.tick;
    }
  });
  return socket;
}
function wait(socket, predicate) {
  return new Promise(resolve => {
    function receive(data) {
      const packet = JSON.parse(data);
      if (predicate(packet)) {
        socket.off('message', receive);
        resolve(packet);
      }
    }
    socket.on('message', receive);
  });
}
async function interact(socket, object_id, interaction_id) {
  send(socket,{type:'interact',object_id,interaction_id});
  const packet = await wait(socket, p => p.type === 'player_state' && p.player_id === socket.player);
  return packet.state;
}
async function walk(client, observer, destination, range=4.45) {
  send(client,{type:'move_to',destination});
  await wait(observer, msg => msg.type === 'snapshot' && msg.players.some(({id,position:p}) =>
    id === client.player && Math.hypot(p[0]-destination[0],p[2]-destination[2]) < range));
}
async function checkOrchard(observer,name) {
  const cook=await join('Cook'+name,'orchard');
  const picker=await join('Picker'+name,'orchard');
  const act=(object,action)=>interact(cook,object,action);
  const approach=(x,z,r)=>walk(cook,observer,[x,0,z],r);
  assert.equal((await act('ploy','accept_supper')).quest_steps.orchard_supper,0);
  const early=await act('ploy','serve_supper');
  assert.match(early.journal.at(-1),/press first/);
  await Promise.all([approach(-8,43,1.7),walk(picker,observer,[-8,0,43],1.7)]);
  const fruit=await act('harvest_0','gather_coconut');
  assert.deepEqual(fruit.inventory,{coconut:1});
  const empty=await interact(picker,'harvest_0','gather_coconut');
  assert.deepEqual(empty.inventory,{});
  assert.match(empty.journal.at(-1),/Try again/);
  await approach(2,42,1.94);
  const milk=await act('press','press_milk');
  assert.deepEqual(milk.inventory,{coconut_milk:1});
  assert.equal(milk.skill_xp.crafting,16);
  assert.equal(milk.quest_steps.orchard_supper,1);
  await approach(-2,40.5,2.58);
  const missing=await act('curry_pot','simmer_curry');
  assert.match(missing.journal.at(-1),/River Prawn/);
  assert.deepEqual(missing.inventory,milk.inventory);
  assert.equal(missing.quest_steps.orchard_supper,1);
  await approach(34.4,38,1.7);
  const catchResult=await act('south_trap','fish_prawns');
  assert.equal(catchResult.inventory.river_prawn,1);
  const refill=await interact(picker,'harvest_0','gather_coconut');
  assert.deepEqual(refill.inventory,{coconut:1});
  await approach(-2,40.5,2.58);
  const cooked=await act('curry_pot','simmer_curry');
  assert.deepEqual(cooked.inventory,{prawn_curry:1});
  assert.equal(cooked.quest_steps.orchard_supper,2);
  await approach(-4.8,42.2,2.2);
  const served=await act('ploy','serve_supper');
  assert.deepEqual(served.inventory,{baht:24});
  assert.equal(served.skill_xp.street_wok,91);
  assert.equal(served.quests.orchard_supper,'completed');
  send(cook,{type:'interact',object_id:'ploy',interaction_id:'serve_supper'});
  const repeat=await act('ploy','talk_ploy');
  assert.deepEqual(repeat.inventory,served.inventory);
  assert.deepEqual(repeat.skill_xp,served.skill_xp);
  console.log('Coconut Court harvest, recovery, press, missing ingredients, canal route and one-time supper reward passed.');
}

async function checkTraining(observer,name) {
  const student=await join('Temple'+name,'temple');
  await walk(student,observer,[-25,0,-12],1.85);
  const refused=await interact(student,'river-spirit','pacify');
  assert.deepEqual(refused.skill_xp,{});
  assert.match(refused.journal.at(-1),/assignment/);
  await walk(student,observer,[-25,0,-2]);
  await interact(student,'notice_board','contract');
  const assigned=await interact(student,'notice_board','contract');
  assert.equal(assigned.flags.spirit_task,true);
  await walk(student,observer,[-25,0,-12],1.85);
  const completed=await interact(student,'river-spirit','pacify');
  assert.equal(completed.flags.spirit_task,false);
  assert.equal(completed.skill_xp.warden,35);
  assert.equal(completed.inventory.baht,8);
  await walk(student,observer,[-30,0,-2],1.85);
  await interact(student,'lotus-altar','pray');
  await walk(student,observer,[-30,0,2],1.85);
  for (const id of ['magic','inscribe','quill']) await interact(student,'scriptorium',id);
  await walk(student,observer,[-21,0,10],1.85);
  const unprepared=await interact(student,'ore-rock','mine');
  assert.match(unprepared.journal.at(-1),/Pickaxe/);
  assert.ok(!unprepared.inventory.copper);
  const equipped=await interact(student,'ore-rock','borrow_pickaxe');
  assert.equal(equipped.inventory.pickaxe,1);
  await interact(student,'ore-rock','mine');
  await walk(student,observer,[-21,0,5],1.85);
  await interact(student,'kiln','tend');
  await interact(student,'kiln','smelt');
  await walk(student,observer,[-8,0,10]);
  await interact(student,'stall_07','lift_basil');
  await walk(student,observer,[-20,0,-5],1.85);
  const trained=await interact(student,'medicine','brew');
  assert.deepEqual(trained.inventory,{pickaxe:1,baht:8,ingot:1,balm:1});
  await walk(student,observer,[-8,0,10]);
  const purchase=await interact(student,'stall_07','buy_basil');
  assert.deepEqual(purchase.inventory,{pickaxe:1,baht:6,ingot:1,balm:1,holy_basil:1});
  await walk(student,observer,[8,0,10]);
  // A following valid conversation acts as a barrier for rejected packets.
  send(student,{type:'interact',object_id:'stall_08',interaction_id:'bring_balm'});
  send(student,{type:'interact',object_id:'stall_07',interaction_id:'buy_basil'});
  send(student,{type:'interact',object_id:'stall_08',interaction_id:'buy_basil'});
  const intro=await interact(student,'stall_08','talk_08');
  assert.deepEqual(intro.inventory,purchase.inventory);
  assert.equal(intro.quests.silk_balm,undefined);
  const accepted=await interact(student,'stall_08','take_order');
  assert.equal(accepted.quests.silk_balm,'started');
  const done=await interact(student,'stall_08','bring_balm');
  assert.equal(done.quests.silk_balm,'completed');
  assert.deepEqual(done.inventory,{pickaxe:1,baht:24,ingot:1,holy_basil:1});
  assert.equal(done.skill_xp.herblore,83);
  send(student,{type:'interact',object_id:'stall_08',interaction_id:'bring_balm'});
  send(student,{type:'interact',object_id:'stall_08',interaction_id:'take_order'});
  const after=await interact(student,'stall_08','talk_08');
  assert.deepEqual(after.inventory,done.inventory);
  assert.equal(after.quests.silk_balm,'completed');
  assert.equal(after.skill_xp.herblore,83);
  console.log('Conversation checks passed for distance, shop, quest state and one-time rewards.');
  return checkBell(student,observer);
}

async function checkBell(student,observer) {
  const pavilion=[-22,0,-8];
  await walk(student,observer,pavilion,2.3);
  const started=await interact(student,'bell_pavilion','bell_plaque');
  assert.equal(started.quest_steps.evening_bell,0);
  const empty=await interact(student,'bell_pavilion','hang_bell');
  assert.match(empty.journal.at(-1),/need Lotus Bell/);
  assert.deepEqual(empty.inventory,started.inventory);
  await walk(student,observer,[-21,0,5],1.85);
  const locked=await interact(student,'kiln','smelt_pair');
  assert.match(locked.journal.at(-1),/level 2 Smithing/);
  const cast=await interact(student,'kiln','cast_bell');
  assert.equal(cast.quest_steps.evening_bell,1);
  assert.equal(cast.inventory.ingot,undefined);
  assert.equal(cast.inventory.bell,1);
  await walk(student,observer,[-30,0,2],1.85);
  const engraved=await interact(student,'scriptorium','engrave_bell');
  assert.equal(engraved.quest_steps.evening_bell,2);
  assert.equal(engraved.inventory.bell,undefined);
  assert.equal(engraved.inventory.lotus_bell,1);
  await walk(student,observer,pavilion,2.3);
  const hung=await interact(student,'bell_pavilion','hang_bell');
  assert.equal(hung.quests.evening_bell,'completed');
  assert.deepEqual(hung.inventory,{pickaxe:1,baht:36,holy_basil:1});
  assert.equal(hung.skill_xp.smithing,83);
  assert.equal(hung.skill_xp.runecraft,99);
  assert.equal(hung.skill_xp.prayer,101);
  const reread=await interact(student,'bell_pavilion','bell_plaque');
  assert.equal(reread.quests.evening_bell,'completed');
  await walk(student,observer,[-21,0,10],1.85);
  const mined=await interact(student,'ore-rock','mine');
  assert.equal(mined.inventory.copper,1);
  await walk(student,observer,[-21,0,5],1.85);
  const short=await interact(student,'kiln','smelt_pair');
  assert.match(short.journal.at(-1),/need Copper Ore x2/);
  assert.deepEqual(short.inventory,mined.inventory);
  await interact(student,'kiln','smelt');
  await interact(student,'kiln','cast_bell');
  await walk(student,observer,[-30,0,2],1.85);
  const missing=await interact(student,'scriptorium','engrave_pair');
  assert.match(missing.journal.at(-1),/need Copper Bell x2/);
  assert.equal(missing.inventory.bell,1);
  await interact(student,'scriptorium','engrave_bell');
  await walk(student,observer,pavilion,2.3);
  const repeat=await interact(student,'bell_pavilion','hang_bell');
  assert.equal(repeat.inventory.baht,48);
  assert.equal(repeat.skill_xp.smithing,136);
  assert.equal(repeat.skill_xp.runecraft,127);
  assert.equal(repeat.skill_xp.prayer,127);
  console.log('Bell quest, skill unlocks, ingredient checks and repeat offerings passed.');
  return repeat.skill_xp;
}

async function checkSpeech(speaker, name, witness, distant) {
  const players = [speaker, witness, distant];
  const ready = await wait(distant, p => p.type === 'snapshot' &&
    p.players.some(other => other.id === distant.player && other.position[0] === 43));
  const received = players.map(() => []);
  const listeners = players.map((socket, i) => {
    const collect = data => {
      const packet = JSON.parse(data);
      if (packet.type === 'speech' && packet.player_id === speaker.player) received[i].push(packet);
    };
    socket.on('message', collect);
    return collect;
  });
  send(speaker, {type:'say',text:'   '});
  send(speaker, {type:'say',text:'  Market\n  check  ',player_name:'Fake'});
  send(speaker, {type:'say',text:'too soon'});
  await Promise.all(players.map(socket => wait(socket,p => p.type === 'snapshot' && p.tick > ready.tick + 6)));
  players.forEach((socket,i) => socket.off('message', listeners[i]));
  const expected = [{type:'speech',player_id:speaker.player,player_name:name,text:'Market check'}];
  assert.deepEqual(received,[expected,expected,[]]);
  console.log('Nearby speech, sender identity, rate limiting and distance filtering passed.');
}

async function checkMeals(player,observer) {
  await walk(player,observer,[-8,0,-10]);
  await interact(player,'stall_03','lift_basil');
  await walk(player,observer,[-3.8,0,-3.8],1.7);
  const meal = await interact(player,'wok_station','cook_wok');
  assert.equal(meal.inventory.pad_kra_pao,1);
  const eat = {type:'eat',item_id:'pad_kra_pao'};
  send(player,eat);
  send(player,{type:'move_to',destination:[-23.45,0,6]});
  await wait(observer,p=>p.type==='snapshot' && p.players.some(a=>a.id===player.player &&
    Math.hypot(a.position[0]+25,a.position[2]-6)<1.85));
  const locked=await interact(player,'kru_dao','spar_master');
  assert.match(locked.journal.at(-1),/level 2 Attack/);
  assert.equal(locked.inventory.pad_kra_pao,1);
  const bout = test => wait(observer,p=>p.type==='snapshot' &&
    p.work.some(w=>w.owner===player.player && w.bout && test(w.bout)));
  send(player,{type:'interact',object_id:'kru_dao',interaction_id:'spar_red'});
  await bout(b=>b.turn===0);
  send(player,eat); // Full health. Preserve the meal.
  await bout(b=>b.health===6);
  send(player,{type:'eat',item_id:'baht'});
  send(player,eat);
  send(player,eat);
  const healed = await wait(player,p=>p.type==='player_state' && p.player_id===player.player);
  assert.deepEqual(healed.state.inventory,{baht:15});
  assert.match(healed.state.journal.at(-1),/recover 6 HP/);
  await bout(b=>b.health===12 && b.food_wait>0);
  send(player,{type:'toggle_prayer'});
  await bout(b=>b.protected && b.prayer_id==='lotus');
  await bout(b=>b.prayer===1 && b.last_hit===0);
  await bout(b=>b.prayer===0 && !b.protected);
  console.log('Nearby observer saw Lotus Ward activate, block a hit and run out.');
  const win = await wait(player,p=>p.type==='player_state' && p.player_id===player.player && p.state.inventory.boxing_wraps===1);
  assert.equal(win.state.skill_xp.muay_thai,60);
  assert.deepEqual(win.state.inventory,{baht:15,boxing_wraps:1});
  console.log('Cooking, eating during a bout, shared health and victory rewards passed.');
}

async function checkPatrol(observer,visitor){
  const positions=new Map();
  function collect(data){
    const msg=JSON.parse(data);
    if(msg.type==='snapshot') positions.set(msg.tick,msg.npcs.niran);
  }
  visitor.on('message',collect);
  const first=await wait(observer,p=>p.type==='snapshot');
  const near=await wait(observer,p=>p.type==='snapshot' &&
    Math.abs(p.npcs.niran[0]-43)<2 && Math.abs(p.npcs.niran[0]-first.npcs.niran[0])>0.3);
  const conversation=await interact(visitor,'niran','talk_niran');
  assert.equal(conversation.quests.petals,'started');
  const paused=await wait(observer,p=>p.type==='snapshot' && p.tick>near.tick+10);
  assert.deepEqual(positions.get(near.tick),near.npcs.niran);
  assert.ok(Math.abs(paused.npcs.niran[0]-near.npcs.niran[0])<0.5);
  visitor.off('message',collect);
  console.log('Both clients saw Niran at the same position and the live interaction passed.');
}

try {
  const name = 'QA' + Date.now();
  const player = await join(name);
  const observer = await join('Witness');
  const visitor=await join('Bridge'+name,'canal');
  await checkSpeech(player,name,observer,visitor);
  const orchard=checkOrchard(observer,name);
  const temple=checkTraining(observer,name);
  const bridge=checkPatrol(observer,visitor);
  await interact(player,'mae_som','greet_mae');
  const repeat = await interact(player,'mae_som','greet_mae');
  assert.equal(repeat.quest_steps.basil_for_mae,1);
  assert.ok(!repeat.journal.some(line=>line.includes("Market check")));
  await walk(player,observer,[-3.8,0,-3.8],1.7);
  const locked = await interact(player,'wok_station','prawn_wok');
  assert.match(locked.journal.at(-1),/level 2 Cooking/);
  assert.deepEqual(locked.skill_xp,{});
  const empty = await interact(player,'wok_station','cook_wok');
  assert.deepEqual(empty.inventory,{});
  assert.deepEqual(empty.skill_xp,{});
  await walk(player,observer,[-8,0,-10]);
  await interact(player,'stall_03','lift_basil');
  await walk(player,observer,[-3.8,0,-3.8],1.7);
  const cooked = await interact(player,'wok_station','cook_wok');
  assert.deepEqual(cooked.inventory,{pad_kra_pao:1});
  await walk(player,observer,[-3.5,0,10]);
  await interact(player,'mae_som','greet_mae');
  const finished = await interact(player,'mae_som','greet_mae');
  assert.equal(finished.quests.basil_for_mae,'completed');
  assert.deepEqual(finished.inventory,{baht:15});
  assert.equal(finished.skill_xp.street_wok,100);
  assert.ok(finished.journal.includes('Unlocked Fry basil prawns'));
  await walk(player,observer,[-3.8,0,-3.8],1.7);
  const unlocked = await interact(player,'wok_station','prawn_wok');
  assert.match(unlocked.journal.at(-1),/Holy Basil/);
  assert.equal(unlocked.skill_xp.street_wok,100);
  const meals = checkMeals(player,observer);
  const angler = await join('Fish' + name,'canal');
  await wait(observer, msg => msg.type === 'snapshot' && msg.players.some(p => p.id===angler.player && p.position[0]===43));
  await walk(angler, observer, [34.4,0,-8],1.7);
  const rival = await join('Rival'+name,'canal');
  await walk(rival,observer,[34.4,0,-8],1.7);
  const trap = {type:'interact',object_id:'trap_0',interaction_id:'fish_prawns'};
  const reserved = id => wait(observer,p=>p.type==='snapshot' && p.work.some(w=>w.object_id==='trap_0' && w.owner===id));
  send(rival,trap);
  await reserved(rival.player);
  const busy = await interact(angler,'trap_0','fish_prawns');
  assert.match(busy.journal.at(-1),/already working/);
  send(rival,{type:'move_to',destination:[33,0,-8]});
  await wait(observer,p=>p.type==='snapshot' && !p.work.some(w=>w.object_id==='trap_0'));
  const start = performance.now();
  const result = interact(angler,'trap_0','fish_prawns');
  await reserved(angler.player);
  send(angler,trap);
  const caught = await result;
  const elapsed = performance.now()-start;
  assert.ok(elapsed>=2150, `Trap response after ${Math.round(elapsed)} ms: ${caught.journal.at(-1)}`);
  await reserved(null);
  const retry = await interact(rival,'trap_0','fish_prawns');
  assert.match(retry.journal.at(-1),/Try again/);
  assert.deepEqual(retry.inventory,{});
  assert.deepEqual(retry.skill_xp,{});
  assert.equal(caught.skill_xp.fishing,15);
  assert.deepEqual(caught.inventory,{river_prawn:1});
  await walk(angler, observer, [32.65,0,-16]);
  await interact(angler,'quay_npc_1','sell_prawn');
  const traded = await interact(angler,'quay_npc_1','sell_prawn');
  assert.deepEqual(traded.inventory,{baht:3});
  await walk(angler,observer,[29,0,-7],1.7);
  const harvested = await interact(angler,'bamboo_0','cut_bamboo');
  assert.equal(harvested.skill_xp.woodcraft,20);
  assert.equal(harvested.inventory.bamboo,1);
  await walk(angler,observer,[29.55,0,-2.6],1.8);
  const woven = await interact(angler,'weave_0','weave_basket');
  assert.equal(woven.skill_xp.crafting,24);
  assert.deepEqual(woven.inventory,{baht:3,basket:1});
  await walk(angler,observer,[32,0,-4]);
  const sale = await interact(angler,'quay_npc_0','sell_basket');
  assert.deepEqual(sale.inventory,{baht:9});
  await wait(observer,p=>p.type==='snapshot' && !p.work.some(w=>w.object_id==='trap_0'));
  const refilled = await interact(rival,'trap_0','fish_prawns');
  assert.equal(refilled.inventory.river_prawn,1);
  console.log('Shared reservations, movement cancellation, depletion, recovery, crafting and trade passed.');
  await meals;
  await walk(player,observer,[5.5,0,17],1.7);
  for (const id of ['practice_bag','guard','power','step']) await interact(player,'training_bag',id);
  await walk(player,observer,[-3,0,17],1.85);
  const practice=await interact(player,'range-target','target');
  const tracked=await interact(rival,'trap_0','track');
  await Promise.all([bridge,orchard]);
  const xp={...await temple,...practice.skill_xp,...sale.skill_xp,...tracked.skill_xp};
  assert.equal(Object.keys(xp).length,21,JSON.stringify(xp));
  assert.ok(Object.values(xp).every(value=>value>0));
  console.log('Gameplay awarded XP for all 21 skills:',Object.keys(xp).join(', '));
} finally {
  clearTimeout(timeout);
  for (const socket of clients) socket.close();
}
