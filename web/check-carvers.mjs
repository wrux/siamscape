import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Grove timeout');},120000);
const name='Leaf'+Date.now();
try {
  const player=await join(name,undefined,'carvers');
  const watcher=await join('Bark'+Date.now(),undefined,'carvers');
  async function active(id) {
    const snapshot=await read(watcher.socket,'snapshot');
    assert.ok(snapshot.work.some(w=>w.object_id===id && w.owner===null && w.remaining>0),id);
  }
  const teak=()=>player.act('teak_0','gather_teak');
  await player.walk(-277,-390.5);
  assert.match((await teak()).journal.at(-1),/level 5 Woodcutting/);
  const trees=[[-281,-386],[-285,-388],[-286,-380],[-281,-378]];
  await watcher.walk(...trees[0]);
  assert.match((await watcher.act('mulberry_0','cut_mulberry')).journal.at(-1), /Hatchet/);
  for (const p of [watcher, player]) {
    if (p === player) await p.walk(...trees[0]);
    assert.equal((await p.act('mulberry_0','borrow_hatchet')).inventory.hatchet,1);
    assert.match((await p.act('mulberry_0','borrow_hatchet')).journal.at(-1), /already carry/);
  }
  // Level 5 requires 388 XP. Fourteen harvests must leave teak locked.
  for(let i=0;i<15;i++){
    const id='mulberry_'+i%4;
    await player.walk(...trees[i%4]);
    const result=await player.act(id,'cut_mulberry');
    assert.equal(result.skill_xp.woodcraft,(i+1)*26);
    await active(id);
    if(i===0){
      const blocked=await watcher.act(id,'cut_mulberry');
      assert.equal(blocked.journal.at(-1), 'Try again later.');
      assert.ok(!blocked.inventory.mulberry_wood);
      console.log('Two players see the same stump and recovery.');
    }
    if(i===13){
      await player.walk(-277,-390.5);
      assert.match((await teak()).journal.at(-1),/level 5 Woodcutting/);
    }
  }
  console.log('Reached Woodcutting 5 from a fresh character.');
  await player.walk(-281.5,-380);
  assert.equal((await player.act('grove_fire','light_mulberry')).skill_xp.firemaking,42);
  await active('grove_fire');
  await player.walk(-279,-386.4);
  const paper=await player.act('grove_vat','pulp_mulberry');
  assert.equal(paper.inventory.saa_paper,2);
  assert.equal(paper.inventory.mulberry_wood,13);
  await player.walk(-277,-390.5);
  assert.equal((await teak()).inventory.teak_log,1);
  await active('teak_0');
  await player.walk(-274,-388.75);
  const carved=await player.act('grove_table','carve_elephant');
  assert.equal(carved.inventory.teak_elephant,1);
  assert.ok(!carved.inventory.teak_log);
  await player.walk(-270.9,-383);
  const prayer=await player.act('grove_altar','offer_elephant');
  assert.equal(prayer.skill_xp.prayer,58);
  assert.ok(!prayer.inventory.teak_elephant);
  await active('grove_altar');
  const gone=once(player.socket,'close');
  player.socket.close();
  await gone;
  const back=await join(name,player.cookie,'carvers');
  assert.equal(back.state.skill_xp.woodcraft,427);
  assert.equal(back.state.skill_xp.crafting,85);
  assert.equal(back.state.skill_xp.prayer,58);
  assert.deepEqual(back.state.inventory,prayer.inventory);
  console.log('Paper, shared fire, teak, carving, shrine and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
