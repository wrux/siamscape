// Exercise the two sides of Phrae on an isolated preview with demo login.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Phrae timeout');},85000);
const origin='http://127.0.0.1:'+(process.env.SIAMSCAPE_WEB_PORT||4174);
try {
  const response=await fetch(origin+'/api/demo',{method:'POST',headers:{origin,'content-type':'application/json'},body:'{}'});
  assert.equal(response.status,200);
  const cookie=response.headers.getSetCookie().map(v=>v.split(';')[0]).find(v=>v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name}=await response.json();
  const carver=await join(name,cookie,'phrae');
  const visitor=await join('Teak'+Date.now(),undefined,'phrae');
  const before=carver.state;
  const tree='phrae_teak_0';
  async function walk(x,z) {
    await Promise.all([carver.walk(x,z),visitor.walk(x,z)]);
  }
  await walk(-143,-505.4);
  assert.match((await visitor.act(tree,'gather_teak')).journal.at(-1),/level 5 Woodcutting/);
  assert.equal((await carver.act(tree,'borrow_hatchet')).inventory.hatchet,1);
  const shared=id=>read(visitor.socket,'snapshot',p=>p.work.some(w=>w.object_id===id&&w.owner===null));
  const felled=shared(tree);
  assert.equal((await carver.act(tree,'gather_teak')).inventory.teak_log,1);
  await felled;
  await walk(-138,-515.2);
  const carved=await carver.act('phrae_bench','carve_elephant');
  assert.equal(carved.inventory.teak_elephant,1);
  assert.ok(!carved.inventory.teak_log);
  for(const x of [-128,-110,-98]) await walk(x,-512);
  await walk(-98,-533.1);
  const offered=shared('phrae_shrine');
  const result=await carver.act('phrae_shrine','offer_elephant');
  assert.ok(!result.inventory.teak_elephant);
  await offered;
  const gone=once(carver.socket,'close');
  carver.socket.close();
  await gone;
  const back=await join(name,cookie);
  for(const [skill,gain] of [['woodcraft',37],['crafting',54],['prayer',58]]) {
    assert.equal(back.state.skill_xp[skill],before.skill_xp[skill]+gain);
  }
  console.log('Phrae grove, shared stump, carving, road, pillars, offering and saved XP passed.');
} finally {
  closePlayers();
  clearTimeout(timer);
}
