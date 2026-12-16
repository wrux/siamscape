// Run against an isolated test database with demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Paddy check timed out');},85000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const player=await join(name,cookie,'buffalo');
  const fresh='Rice'+Date.now();
  const other=await join(fresh,undefined,'buffalo');
  await Promise.all([player,other].map(p=>p.walk(-125.5,-322)));
  const refused=await other.act('buffalo_boon','feed_baht');
  assert.equal(refused.dialogue_steps,undefined);
  const start=player.state.dialogue_steps?.feed_baht??0;
  const lines=new Set();
  for(let i=1;i<=5;i++) {
    const result=await player.act('buffalo_boon','feed_baht');
    assert.equal(result.inventory.baht,player.state.inventory.baht-i);
    assert.equal(result.dialogue_steps.feed_baht,start+i);
    lines.add(result.journal.at(-1));
  }
  assert.equal(lines.size,4);
  const closed=once(player.socket,'close');
  player.socket.close();
  await closed;
  const again=await join(name,cookie,'buffalo');
  assert.equal(again.state.dialogue_steps.feed_baht,start+5);
  assert.equal(again.state.inventory.baht,player.state.inventory.baht-5);
  console.log('Boon declined an empty pack, cycled four lines and remembered five coins.');
  const plot='paddy_-231_-640_0';
  await Promise.all([again,other].map(p=>p.walk(-118.3,-322.34)));
  const job=p=>p.work.find(w=>w.object_id===plot);
  const picked=other.act(plot,'pick_rice');
  await read(again.socket,'snapshot',p=>job(p)?.owner===other.id);
  const before=again.state.inventory.sticky_rice??0;
  assert.equal((await again.act(plot,'pick_rice')).inventory.sticky_rice??0,before);
  assert.equal((await picked).inventory.sticky_rice,1);
  await read(again.socket,'snapshot',p=>job(p)?.owner===null);
  const regrown=read(again.socket,'snapshot',p=>!job(p));
  assert.equal((await again.act(plot,'pick_rice')).inventory.sticky_rice??0,before);
  await again.walk(-118.3,-317.66);
  assert.equal((await again.act('paddy_-231_-640_2','pick_rice')).inventory.sticky_rice,before+1);
  await other.walk(-130.5,-323);
  const fed=await other.act('buffalo_bend','feed_buffalo');
  assert.equal(fed.inventory.sticky_rice??0,0);
  await regrown;
  await other.walk(-118.3,-322.34);
  assert.equal((await other.act(plot,'pick_rice')).inventory.sticky_rice,1);
  console.log('Shared harvest, independent plots, feeding and regrowth passed.');
  // Another player claims the east plot during the incoming walk. Replace
  // that destination with the free plot in the same field before requesting XP.
  const east='paddy_-231_-640_1';
  const south='paddy_-231_-640_3';
  await other.walk(-112.7,-322.34);
  again.send({type:'move_to',destination:[-112.7,0,-322.34]});
  await read(again.socket,'snapshot',p=>p.players.some(v=>v.id===again.id && v.position[0]>-118));
  const occupied=read(again.socket,'snapshot',p=>p.work.some(w=>w.object_id===east && w.owner===other.id));
  const eastPick=other.act(east,'pick_rice');
  await occupied;
  await again.walk(-112.7,-317.66);
  const southPick=again.act(south,'pick_rice');
  assert.equal((await eastPick).inventory.sticky_rice,2);
  assert.equal((await southPick).inventory.sticky_rice,before+2);
  console.log('Two players split the east plots after a mid-walk reservation.');
  // A new player can earn the first coin entirely within the district.
  await other.walk(-124.4,-306);
  const cut=await other.act('bend_bamboo','cut_bamboo');
  assert.equal(cut.inventory.bamboo,1);
  assert.equal(cut.skill_xp.woodcraft,20);
  await other.walk(-125.7,-315);
  const roast=other.act('bend_fire','roast_rice');
  await read(again.socket,'snapshot',p=>p.work.some(w=>w.object_id==='bend_fire' && w.owner===other.id));
  const cooked=await roast;
  assert.equal(cooked.inventory.khao_lam,1);
  assert.equal(cooked.skill_xp.street_wok,24);
  assert.equal(cooked.inventory.bamboo??0,0);
  assert.equal(cooked.inventory.sticky_rice,1);
  await other.walk(-130,-315);
  const receipt=read(other.socket,'shop');
  const updated=read(other.socket,'player_state');
  other.send({type:'shop',object_id:'bend_cart',order:{item:'khao_lam',quantity:1,buy:false,unit_price:4}});
  assert.match((await receipt).notice,/Sold 1/);
  assert.equal((await updated).state.inventory.baht,4);
  await other.walk(-125.5,-322);
  const paid=await other.act('buffalo_boon','feed_baht');
  assert.equal(paid.inventory.baht,3);
  const done=once(other.socket,'close');
  other.socket.close();
  await done;
  const saved=(await join(fresh,other.cookie,'buffalo')).state;
  assert.equal(saved.inventory.baht,3);
  assert.equal(saved.inventory.khao_lam??0,0);
  assert.equal(saved.dialogue_steps.feed_baht,1);
  assert.equal(saved.skill_xp.street_wok,24);
  console.log('Fresh character cooked, sold khao lam, paid Boon and rejoined with 3 baht.');

  await again.walk(-125.7,-315);
  const order = rounds => again.send({type:'interact',object_id:'bend_fire',
    interaction_id:'roast_rice',repeat:true,rounds});
  order(11);
  const initial=(await read(again.socket,'player_state',p=>
    p.state.journal.at(-1)?.includes('batch size'))).state;
  assert.ok(initial.inventory.sticky_rice>3 && initial.inventory.bamboo>3);
  const total = s => s.inventory.khao_lam??0;
  const target = total(initial)+3;
  const complete=read(again.socket,'player_state',p=>total(p.state)===target);
  order(3);
  await read(again.socket,'snapshot',p=>p.work.some(w=>
    w.object_id==='bend_fire' && w.owner===again.id && w.gathering?.total===3));
  const checkBatch = state => {
    assert.equal(total(state),target);
    assert.equal(state.inventory.sticky_rice,initial.inventory.sticky_rice-3);
    assert.equal(state.inventory.bamboo,initial.inventory.bamboo-3);
    assert.equal(state.skill_xp.street_wok,initial.skill_xp.street_wok+72);
  };
  checkBatch((await complete).state);
  await read(again.socket,'snapshot',p=>!p.work.some(w=>w.owner===again.id));
  const left=once(again.socket,'close');
  again.socket.close();
  await left;
  checkBatch((await join(name,cookie,'buffalo')).state);
  console.log('Rejected 11 rounds, cooked exactly three servings and saved the remaining ingredients.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
