// Run on a disposable preview. Only the new visitor receives the test XP.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';
import { withDb } from './test-db.mjs';

const timer=setTimeout(()=>{ throw Error('Suthep grove test timed out'); },60000);
const name='Pine'+Date.now();
async function reconnect(player,train=false) {
  const closed=once(player.socket,'close');
  player.socket.close();
  await closed;
  if (train) {
    const {changes}=withDb(db=>db.prepare("UPDATE characters SET progress=json_set(progress,'$.skill_xp.woodcraft',61512) WHERE name=?").run(name));
    if (changes!==1) throw Error('Expected one character named '+name);
  }
  return join(name,player.cookie,'suthep');
}
try {
  const novice=await join(name,undefined,'suthep');
  const watcher=await join('Ridge'+Date.now(),undefined,'suthep');
  const tree='suthep_pine_0';
  await novice.walk(-330,-509.6);
  assert.equal((await novice.act(tree,'borrow_hatchet')).inventory.hatchet,1);
  assert.match((await novice.act(tree,'cut_pine')).journal.at(-1),/level 45 Woodcutting/);
  const cutter=await reconnect(novice,true);
  await cutter.walk(-330,-509.6);
  const visible=read(watcher.socket,'snapshot',p=>p.work.some(w=>w.object_id===tree && w.owner===cutter.id));
  const reward=await cutter.act(tree,'cut_pine');
  await visible;
  assert.equal(reward.skill_xp.woodcraft,61612);
  assert.equal(reward.inventory.pine_log,1);
  const stump=await read(watcher.socket,'snapshot',p=>p.work.some(w=>w.object_id===tree && w.owner===null));
  assert.ok(!stump.work.some(w=>w.object_id==='suthep_pine_1'));
  const restored=await reconnect(cutter);
  assert.equal(restored.state.inventory.pine_log,1);
  assert.equal(restored.state.skill_xp.woodcraft,61612);
  for (const [i,x,z] of [[1,-326,-508.3],[2,-322,-509.1]]) {
    await watcher.walk(x,z);
    assert.match((await watcher.act('suthep_pine_'+i,'cut_pine')).journal.at(-1),/level 45 Woodcutting/);
  }
  console.log('Suthep pine access, level gate, shared harvest, independent stump and saved rewards passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
