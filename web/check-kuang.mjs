// Exercise Lamphun on a disposable preview with two independent characters.
import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Kuang River timeout'); }, 60000);
try {
  const visitor = await join('Court'+Date.now(),undefined,'hariphunchai');
  const witness = await join('Cotton'+Date.now(),undefined,'kuang');
  async function browse() {
    const reply = read(visitor.socket,'shop');
    visitor.send({type:'shop',object_id:'kuang_weaver'});
    return (await reply).notice;
  }
  assert.match(await browse(),/closer/);
  await visitor.walk(-229.6,-384);
  assert.equal(await browse(),'');
  await visitor.walk(-220,-384);
  const nearby = await read(witness.socket,'snapshot');
  assert.ok(nearby.players.some(p=>p.id===visitor.id && p.position[0]===-220));
  await visitor.walk(-237,-384);
  await visitor.walk(-237,-401);
  await visitor.walk(-232.5,-408);
  const state = await visitor.act('fish_silver_barb_0','borrow_rod');
  assert.equal(state.inventory.rod,1);
  console.log('Golden Court, Cotton Bridge, shop range and footbridge to Silver Barb Landing passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
