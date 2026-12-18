// Run against an isolated test preview. Two potters share the same beds and kiln.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Thuriang pottery timeout'); }, 70000);
try {
  const name = 'Glaze' + Date.now();
  const first = await join(name, undefined, 'thuriang');
  const other = await join('Clay' + Date.now(), undefined, 'thuriang');
  const dig = player => player.act('thuriang_west','dig_pottery_clay');
  await Promise.all([first.walk(-90,-297),other.walk(-90,-297)]);
  const shared = read(other.socket,'snapshot',p=>p.work.some(
    w=>w.object_id==='thuriang_west' && w.owner===first.id));
  const clay = dig(first);
  await shared;
  const mined = await clay;
  assert.equal(mined.inventory.red_clay,1);
  assert.equal(mined.skill_xp.mining,16);
  assert.ok(!mined.diary_stamps?.includes('dig_clay'),'only Bagan awards the diary stamp');
  assert.deepEqual((await dig(other)).inventory,{});
  await other.walk(-90,-302);
  assert.equal((await other.act('thuriang_east','dig_pottery_clay')).inventory.red_clay,1);
  await first.walk(-85,-294.5);
  const fired = await first.act('thuriang_kiln','fire_celadon');
  assert.deepEqual(fired.inventory,{celadon_bowl:1});
  assert.equal(fired.skill_xp.crafting,20);
  await other.walk(-85,-294.5);
  assert.deepEqual((await other.act('thuriang_kiln','fire_jar')).inventory,{clay_jar:2});
  await first.walk(-84,-290);
  const sale = read(first.socket,'player_state');
  first.send({type:'shop',object_id:'thuriang_trader',
    order:{item:'celadon_bowl',buy:false,quantity:1,unit_price:6}});
  assert.deepEqual((await sale).state.inventory,{baht:6});
  const closed = once(first.socket,'close');
  first.socket.close();
  await closed;
  const returning = await join(name,first.cookie);
  assert.deepEqual(returning.state.inventory,{baht:6});
  assert.equal(returning.state.skill_xp.crafting,20);
  const visitor = await join('Lake'+Date.now(),undefined,'sa_si');
  await visitor.walk(-150,-267.25);
  await visitor.walk(-150,-260);
  console.log('Shared beds, local diary scope, kiln variants, saved sale and island crossing passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
