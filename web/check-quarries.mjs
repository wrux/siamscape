// Run with the isolated test database and demo login enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Quarry check timed out');},85000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const start='works_iron_sand';
  const smith=await join(name,cookie,start);
  const apprentice=await join('Quarry'+Date.now(),undefined,start);
  const seam='seam_iron_sand_0';
  const kiln='forge_iron_sand';
  const before=smith.state;
  await Promise.all([smith,apprentice].map(player=>player.walk(-119.75,-215)));
  const novice=await apprentice.act(seam,'borrow_pickaxe');
  assert.equal(novice.inventory.pickaxe,1);
  const denied=await apprentice.act(seam,'mine_iron_sand');
  assert.match(denied.journal.at(-1),/level 15 Mining/);
  assert.equal(denied.inventory.iron_sand,undefined);
  const loan=await smith.act(seam,'borrow_pickaxe');
  assert.equal(loan.inventory.pickaxe,1);
  const job=p=>p.work.find(w=>w.object_id===seam);
  const reward=smith.act(seam,'mine_iron_sand');
  await read(apprentice.socket,'snapshot',p=>job(p)?.owner===smith.id);
  const mined=await reward;
  assert.equal(mined.skill_xp.mining,before.skill_xp.mining+35);
  assert.equal(mined.inventory.iron_sand,1);
  await read(apprentice.socket,'snapshot',p=>job(p)?.owner===null);
  const blocked=await smith.act(seam,'mine_iron_sand');
  assert.equal(blocked.inventory.iron_sand,1);
  await smith.walk(-120.25,-217);
  if(!before.inventory.work_hammer) {
    const noHammer=await smith.act(kiln,'make_iron_fitting');
    assert.match(noHammer.journal.at(-1),/Workshop Hammer/);
    assert.equal(noHammer.inventory.iron_sand,1);
    await smith.act(kiln,'borrow_work_hammer');
  }
  const made=await smith.act(kiln,'make_iron_fitting');
  assert.equal(made.inventory.work_hammer,1);
  assert.equal(made.inventory.iron_fitting,1);
  assert.equal(made.inventory.iron_sand,undefined);
  assert.equal(made.skill_xp.smithing,before.skill_xp.smithing+32);
  await smith.walk(-120.5,-220.5);
  const receipt=read(smith.socket,'shop');
  const updated=read(smith.socket,'player_state');
  smith.send({type:'shop',object_id:'buyer_iron_sand',order:{item:'iron_fitting',quantity:1,buy:false,unit_price:10}});
  assert.match((await receipt).notice,/Sold 1/);
  const sold=(await updated).state;
  assert.equal(sold.inventory.baht,before.inventory.baht+10);
  assert.equal(sold.inventory.iron_fitting,undefined);
  const closed=once(smith.socket,'close');
  smith.socket.close();
  await closed;
  const again=await join(name,cookie,start);
  assert.equal(again.state.inventory.baht,sold.inventory.baht);
  assert.equal(again.state.inventory.work_hammer,1);
  assert.equal(again.state.skill_xp.smithing,made.skill_xp.smithing);
  console.log('Iron sand gate, loans, shared deposit, forging, merchant sale and reconnect passed.');

  await Promise.all([again,apprentice].map(async player=>{
    player.send({type:'teleport_to',point:[104,-512]});
    await read(player.socket,'snapshot',p=>p.players.some(v=>v.id===player.id && Math.abs(v.position[0]-104)<1));
    await player.walk(91,-512);
    await player.walk(78,-512);
    await player.walk(78,-521);
  }));
  await apprentice.walk(80,-525.2);
  const gate=await apprentice.act('seam_temple_crystal_0','mine_temple_crystal');
  assert.match(gate.journal.at(-1),/level 85 Mining/);
  await again.walk(76.2,-523);
  const purchase=read(again.socket,'shop');
  const paid=read(again.socket,'player_state');
  again.send({type:'shop',object_id:'buyer_temple_crystal',order:{item:'shrine_chime',quantity:1,buy:true,unit_price:63}});
  assert.match((await purchase).notice,/Bought 1/);
  const bought=(await paid).state;
  assert.equal(bought.inventory.baht,sold.inventory.baht-63);
  assert.equal(bought.inventory.shrine_chime,1);
  await Promise.all([again,apprentice].map(player=>player.walk(80.2,-522)));
  const empty=await apprentice.act('river_chimes','offer_chime');
  assert.match(empty.journal.at(-1),/Shrine Chime/);
  const lit=read(apprentice.socket,'snapshot',p=>p.work.some(w=>w.object_id==='river_chimes' && w.owner===null));
  const offered=await again.act('river_chimes','offer_chime');
  assert.equal(offered.inventory.shrine_chime,undefined);
  assert.equal(offered.skill_xp.prayer,(bought.skill_xp.prayer??0)+64);
  await lit;
  console.log('West bridge, crystal deposit gate, chime purchase, Prayer reward and shared shrine passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
