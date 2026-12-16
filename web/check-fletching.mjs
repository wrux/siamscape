// Run with demo login enabled against an isolated test preview.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { api } from './test-login.mjs';
import { join, read, closePlayers } from './test-players.mjs';

const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const timer = setTimeout(() => { throw Error('Kite Meadow timed out'); }, 50000);
try {
  const {name,cookie} = await api(origin,'demo');
  const maker = await join(name,cookie,'kite_meadow');
  const visitor = await join('Kite'+Date.now(),undefined,'kite_meadow');
  const apply = async packet => {
    const changed = read(maker.socket,'player_state');
    maker.send(packet);
    return (await changed).state;
  };
  const trade = async (item,unit_price,buy=true) => {
    const reply = read(maker.socket,'shop');
    const changed = apply({type:'shop',object_id:'kite_buyer',order:{item,quantity:1,buy,unit_price}});
    assert.match((await reply).notice,buy ? /Bought/ : /Sold/);
    return changed;
  };
  const bench = 'kite_table';
  await maker.walk(2.6,126);
  const missing = await maker.act(bench,'make_bamboo_pins');
  assert.match(missing.journal.at(-1),/Workshop Hammer/);
  const loan = await maker.act(bench,'borrow_work_hammer');
  const locked = await maker.act(bench,'make_rain_ribs');
  assert.match(locked.journal.at(-1),/level 25 Fletching/);
  assert.deepEqual(locked.inventory,loan.inventory);
  const busy = read(visitor.socket,'snapshot',p=>p.work.some(w=>w.owner===maker.id && w.interaction_id==='make_bamboo_pins'));
  maker.send({type:'interact',object_id:bench,interaction_id:'make_bamboo_pins',repeat:true,rounds:2});
  await busy;
  const {state} = await read(maker.socket,'player_state',p=>p.state.inventory.bamboo_pins===2);
  assert.equal(state.skill_xp.fletching,loan.skill_xp.fletching+36);
  assert.equal(state.inventory.bamboo,loan.inventory.bamboo-2);
  assert.equal(state.inventory.work_hammer,1);
  await maker.walk(-1.5,129);
  const sold = await trade('bamboo_pins',4,false);
  assert.equal(sold.inventory.baht,loan.inventory.baht+4);
  assert.equal(sold.inventory.bamboo_pins,1);
  for (const [item,price] of [['festival_kite',64],['padauk_canopy',75],['ceremonial_fan',85],['spirit_glider',138]]) {
    await trade(item,price);
    const equipped = await apply({type:'set_worn',item_id:item,worn:true});
    assert.deepEqual(equipped.worn,[item]);
    await read(visitor.socket,'snapshot',p=>p.players.some(a=>a.id===maker.id && a.worn?.[0]===item));
  }
  const gone = once(maker.socket,'close');
  maker.socket.close();
  await gone;
  const back = await join(name,cookie,'kite_meadow');
  assert.deepEqual(back.state.worn,['spirit_glider']);
  assert.equal(back.state.skill_xp.fletching,state.skill_xp.fletching);
  assert.equal(back.state.inventory.bamboo_pins,1);
  assert.equal(back.state.inventory.baht,loan.inventory.baht+4-64-75-85-138);
  console.log('Hammer, level gate, batch, festival trade, shared gear and saved progress passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
