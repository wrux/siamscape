// Run on the isolated preview with two fresh characters.
import assert from 'node:assert/strict';
import {closePlayers,join,read} from './test-players.mjs';

const timeout = setTimeout(()=>{throw Error('Saen Pung crossing timed out');},75000);
try {
  const players = await Promise.all(['North','South'].map(prefix=>
    join(prefix+Date.now(),undefined,'saen_pung')));
  const both = z=>Promise.all(players.map(player=>player.walk(-271,z)));
  await both(-487);
  const crossings = new Set();
  const observe = bytes=>{
    const frame=JSON.parse(bytes);
    if(frame.type!=='snapshot') return;
    for(const player of frame.players) {
      if(!players.some(p=>p.id===player.id)) continue;
      const [x,,z]=player.position;
      if(z>=-479 && z<=-471) {
        assert.ok(Math.abs(x+271)<2.51,'walked off the new bridge');
        crossings.add(player.id);
      }
    }
  };
  players[0].socket.on('message',observe);
  await both(-462);
  await players[0].walk(-272.8,-460.34);
  assert.equal(crossings.size,2);
  const state=await players[0].act('paddy_-540_-916_0','pick_rice');
  assert.equal(state.inventory.sticky_rice,1);
  crossings.clear();
  await both(-487);
  await both(-500);
  assert.equal(crossings.size,2);
  const frame=await read(players[1].socket,'snapshot');
  for(const {id} of players) {
    const [x,,z]=frame.players.find(p=>p.id===id).position;
    assert.ok(Math.hypot(x+271,z+500)<.05);
  }
  console.log('Two players crossed Saen Pung, picked rice and returned through the residential lane.');
} finally {
  closePlayers();
  clearTimeout(timeout);
}
