// Run with the demo account enabled on an isolated preview.
import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';
import { api } from './test-login.mjs';

const timer=setTimeout(()=>{throw Error('Tamarind Walk timeout');},55000);
try {
  const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
  const {name,cookie}=await api(origin,'demo',{});
  const cutter=await join(name,cookie,'tamarind');
  const witness=await join('Canopy'+Date.now(),undefined,'tamarind');
  const tree='bagan_tamarind_47900_647';
  await Promise.all([cutter,witness].map(p=>p.walk(-479,-645.5)));
  for (const p of [cutter,witness]) await p.act(tree,'borrow_hatchet');
  const refused=await witness.act(tree,'cut_tamarind');
  assert.match(refused.journal.at(-1),/level 15 Woodcutting/);
  const job=p=>p.work.find(w=>w.object_id===tree);
  const watching=read(witness.socket,'snapshot',p=>job(p)?.owner===cutter.id);
  const harvest=cutter.act(tree,'cut_tamarind');
  await watching;
  const state=await harvest;
  assert.equal(state.skill_xp.woodcraft,cutter.state.skill_xp.woodcraft+38);
  assert.equal(state.inventory.tamarind_log,(cutter.state.inventory.tamarind_log??0)+1);
  await read(witness.socket,'snapshot',p=>job(p)?.owner===null);
  const regrown=read(witness.socket,'snapshot',p=>!job(p));
  const blocked=await cutter.act(tree,'cut_tamarind');
  assert.equal(blocked.inventory.tamarind_log,state.inventory.tamarind_log);
  await regrown;
  const next=await cutter.act(tree,'cut_tamarind');
  assert.equal(next.inventory.tamarind_log,state.inventory.tamarind_log+1);
  // The original scenery tree sat inside the tower on the north plain.
  await cutter.walk(-486,-667.5);
  const northern=await cutter.act('bagan_tamarind_48600_669','cut_tamarind');
  assert.equal(northern.inventory.tamarind_log,next.inventory.tamarind_log+1);
  console.log('Tamarind Walk level gate, shared harvest, regrowth and north plain approach passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
