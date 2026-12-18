// Two visitors approach from opposite sides of the hall.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timeout=setTimeout(()=>{throw Error('Lotus Court timeout');},65000);
try {
  const name='Lily'+Date.now();
  const a=await join(name,undefined,'khan_point');
  const b=await join('Lotus'+Date.now(),undefined,'lotus_court');
  const active=(p,key)=>p.work.some(w=>w.object_id==='lotus_court_'+key);
  await read(a.socket,'snapshot',p=>!p.work.some(w=>w.object_id.startsWith('lotus_court_')));
  await Promise.all([a.walk(129.25,-555),b.walk(129.25,-550)]);
  const picked=await Promise.all([a.act('lotus_court_north','string_garland'),
                                  b.act('lotus_court_south','string_garland')]);
  for (const state of picked) {
    assert.equal(state.inventory.garland,1);
    assert.equal(state.skill_xp.crafting,20);
  }
  await a.walk(129.25,-546);
  await Promise.all([a.walk(134.72,-546.8),b.walk(139.28,-546.8)]);
  const lit=await Promise.all([a.act('lotus_court_west','lay_garland'),
                               b.act('lotus_court_east','lay_garland')]);
  for (const state of lit) {
    assert.equal(state.skill_xp.prayer,36);
    assert.equal(state.inventory.garland,undefined);
  }
  await read(a.socket,'snapshot',p=>active(p,'west')&&active(p,'east'));
  await a.walk(128,-546);
  await a.walk(128,-528);
  const summit=await read(b.socket,'snapshot',p=>p.players.some(v=>v.id===a.id));
  assert.equal(summit.players.find(v=>v.id===a.id).position[1],10);
  const closed=once(a.socket,'close');
  a.socket.close();
  await closed;
  const saved=await join(name,a.cookie);
  assert.equal(saved.state.skill_xp.crafting,20);
  assert.equal(saved.state.skill_xp.prayer,36);
  console.log('Confluence walk, two shared offerings, summit climb and saved XP passed.');
} finally {
  clearTimeout(timeout);
  closePlayers();
}
