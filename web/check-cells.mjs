// Use an isolated test preview. Buffalo Bend straddles x=-128 and z=-320.
import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Cross-cell check timed out'); }, 30000);
const positions = [[-124.4,-306], [-130,-315], [-130.5,-323], [-125.5,-322]];
const bamboo = packet => packet.work.find(w => w.object_id === 'bend_bamboo');
const visible = (packet, player) => packet.players.find(p => p.id === player.id);
try {
  const players = await Promise.all(positions.map(async ([x,z], i) => {
    const player = await join('Cell' + i + Date.now(), undefined, 'buffalo');
    let tick;
    player.socket.on('message', data => {
      const packet = JSON.parse(data);
      if (packet.type === 'player_state') assert.equal(packet.player_id, player.id);
      if (packet.type !== 'snapshot') return;
      if (tick !== undefined) assert.equal(packet.tick, tick + 1);
      tick = packet.tick;
      assert.ok(visible(packet, player));
      for (const actor of packet.players) {
        assert.ok(!('inventory' in actor || 'skill_xp' in actor || 'account_id' in actor));
      }
    });
    await player.walk(x,z);
    return player;
  }));
  const [cutter, walker, observer, traveller] = players;
  const started = players.map(p => read(p.socket, 'snapshot', packet =>
    players.every(actor => visible(packet, actor)) && bamboo(packet)?.owner === cutter.id));
  const harvest = cutter.act('bend_bamboo', 'cut_bamboo');
  await Promise.all(started);
  const crossing = read(observer.socket, 'snapshot', packet =>
    visible(packet, walker)?.position[0] > -128 && bamboo(packet)?.owner === cutter.id);
  traveller.send({type:'teleport', city:'bagan'});
  const [far] = await Promise.all([
    read(traveller.socket, 'snapshot', p => visible(p, traveller).position[0] < -500),
    read(observer.socket, 'snapshot', p => !visible(p, traveller)),
    crossing, walker.walk(-125.7,-315)
  ]);
  assert.equal(bamboo(far), undefined);
  for (const nearby of [cutter, walker, observer]) assert.ok(!visible(far, nearby));
  assert.equal((await harvest).inventory.bamboo, 1);
  traveller.send({type:'teleport_to', point:positions[3]});
  const back = await read(traveller.socket, 'snapshot', p => visible(p, cutter));
  assert.ok(bamboo(back) && !bamboo(back).owner);
  console.log('Four cells, uninterrupted movement, distant culling and depleted bamboo on return passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
