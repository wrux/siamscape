// Use an isolated preview with demo accounts enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { join, read, closePlayers } from './test-players.mjs';
import { api } from './test-login.mjs';

const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const timer = setTimeout(() => { throw Error('Bagan seal test timed out'); }, 60000);
try {
  const {name,cookie} = await api(origin,'demo');
  const maker = await join(name,cookie,'bagan');
  const watcher = await join('Clay'+Date.now(),undefined,'bagan');
  const observe = id => read(watcher.socket,'snapshot',p=>p.work.some(
    w=>w.owner===maker.id && w.interaction_id===id));
  const apply = async packet => {
    const changed = read(maker.socket,'player_state');
    maker.send(packet);
    return (await changed).state;
  };
  await maker.walk(-517,-631);
  await maker.act('clay_south','dig_clay');
  await maker.walk(-516.6,-641);
  const fired = await maker.act('tablet_kiln','fire_tablet');
  assert.equal(fired.inventory.blank_tablet,1);
  await maker.walk(-507.15,-640);
  const missing = await maker.act('sun_desk','inscribe_wind');
  assert.match(missing.journal.at(-1),/Bamboo Stylus/);
  const borrowed = await maker.act('sun_desk','borrow_seal_stylus');
  const locked = await maker.act('sun_desk','inscribe_rain');
  assert.match(locked.journal.at(-1),/level 35 Runecraft/);
  assert.deepEqual(locked.inventory,borrowed.inventory);
  const [,inscribed] = await Promise.all([observe('inscribe_wind'), maker.act('sun_desk','inscribe_wind')]);
  assert.equal(inscribed.inventory.wind_seal,1);
  assert.equal(inscribed.inventory.blank_tablet,undefined);
  assert.equal(inscribed.skill_xp.runecraft,fired.skill_xp.runecraft+25);
  const [,cast] = await Promise.all([observe('cast_wind'),apply({type:'cast',spell:'cast_wind'})]);
  assert.equal(cast.inventory.wind_seal,undefined);
  assert.equal(cast.inventory.saa_paper,fired.inventory.saa_paper-1);
  assert.equal(cast.inventory.paper_kite,1);
  assert.equal(cast.skill_xp.sak_yant,fired.skill_xp.sak_yant+29);
  await maker.walk(-509,-638.5);
  const bought = await apply({type:'shop',object_id:'seal_trader',
    order:{item:'tide_seal',quantity:2,buy:true,unit_price:18}});
  assert.equal(bought.inventory.tide_seal,2);
  assert.equal(bought.inventory.baht,cast.inventory.baht-36);
  const complete = read(maker.socket,'player_state',p=>p.state.inventory.prawn_curry===4);
  maker.send({type:'cast',spell:'cast_tide',repeat:true});
  const {state} = await complete;
  assert.equal(state.inventory.tide_seal,undefined);
  assert.equal(state.inventory.river_prawn,cast.inventory.river_prawn-4);
  assert.equal(state.skill_xp.sak_yant,cast.skill_xp.sak_yant+70);
  const closed = once(maker.socket,'close');
  maker.socket.close();
  await closed;
  const back = await join(name,cookie,'bagan');
  assert.deepEqual(back.state.inventory,state.inventory);
  assert.deepEqual(back.state.skill_xp,state.skill_xp);
  console.log('Clay to seal to kite, shared work, two Tide Pots, private XP and reconnect passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
