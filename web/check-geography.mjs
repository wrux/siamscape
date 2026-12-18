// Run against a disposable preview. Check shared work and paths in the new districts.
import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Landscape test timed out'); }, 90000);
try {
  const visitor = (name,where) => join(name+Date.now(),undefined,where);
  const grower = await visitor('Reed','silk_fields');
  const guest = await visitor('Silk','silk_fields');
  const plot = 'paddy_-370_-568_1';
  await Promise.all([grower.walk(-181,-286),guest.walk(-181,-286)]);
  const working = read(guest.socket,'snapshot',p=>p.work.some(
    w=>w.object_id===plot && w.owner===grower.id));
  const picked = grower.act(plot,'pick_rice');
  await working;
  assert.equal((await picked).inventory.sticky_rice,1);
  assert.equal((await guest.act(plot,'pick_rice')).inventory.sticky_rice??0,0);
  const tree = 'land_mulberry_-169_-270_0';
  await grower.walk(-176,-275);
  assert.equal((await grower.act(tree,'borrow_hatchet')).inventory.hatchet,1);
  const cut = await grower.act(tree,'cut_mulberry');
  assert.equal(cut.inventory.mulberry_wood,1);
  assert.equal(cut.skill_xp.woodcraft,26);
  const pilgrim = await visitor('Hill','suthep');
  async function climb(x,expected) {
    await pilgrim.walk(x,-513);
    const view=await read(pilgrim.socket,'snapshot');
    const height=view.players.find(p=>p.id===pilgrim.id).position[1];
    assert.ok(Math.abs(height-expected)<.05, 'Suthep elevation at '+x+' was '+height);
  }
  await climb(-320,15);
  await climb(-334,30);
  await climb(-303,0);
  await pilgrim.walk(-303,-517.32);
  const seam = 'land_limestone_-303_-519_1';
  assert.equal((await pilgrim.act(seam,'borrow_pickaxe')).inventory.pickaxe,1);
  assert.match((await pilgrim.act(seam,'mine_limestone')).journal.at(-1),/level 10 Mining/);
  const scout = await visitor('Scout','tiger_hollow');
  await scout.walk(-33.4,179);
  scout.send({type:'interact',object_id:'hollow_spirit_1',interaction_id:'challenge_tiger'});
  await read(scout.socket,'player_state',p=>p.state.inventory.tiger_seal===1);
  console.log('Shared rice harvest, mulberry XP, mountain ascent and descent, mining requirement and forest encounter passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
