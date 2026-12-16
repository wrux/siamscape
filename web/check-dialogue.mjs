// Isolated preview only. Two independent conversations with a patrolling resident.
import assert from 'node:assert/strict';
import { join, read, closePlayers } from './test-players.mjs';

const timer = setTimeout(() => { throw Error('Dialogue check timed out'); }, 90000);
try {
  const a = await join('Silk'+Date.now(), undefined, 'chiang-mai');
  const b = await join('Bloom'+Date.now(), undefined, 'chiang-mai');
  const player = (s, visitor) => s.players.find(p => p.id === visitor.id);
  const near = async visitor => {
    visitor.send({type:'teleport_to_resident',object_id:'malee'});
    await read(visitor.socket,'snapshot',s => {
      const [x,,z] = player(s,visitor).position;
      return Math.hypot(x-s.npcs.malee[0],z-s.npcs.malee[1]) < 2;
    });
  };
  const talk = visitor => visitor.act('malee','talk_malee');
  const speaking = (s, visitor) => player(s,visitor)?.talking_to === 'malee';
  const moved = (s, pos) => Math.hypot(s.npcs.malee[0]-pos[0],s.npcs.malee[1]-pos[1]) > 0.1;
  await near(a);
  await talk(a);
  const first = await read(b.socket,'snapshot',s => speaking(s,a));
  const visitor = player(first,a);
  const [x,,z] = visitor.position;
  const [u,v] = first.npcs.malee;
  assert.equal(visitor.facing,Math.round(Math.atan2(u-x,v-z)*180/Math.PI));
  assert.ok(!('dialogue_steps' in visitor));
  await near(b);
  await talk(b);
  await read(a.socket,'snapshot',s => speaking(s,a) && speaking(s,b));
  a.send({type:'end_dialogue'});
  const alone = await read(a.socket,'snapshot',s => !speaking(s,a) && speaking(s,b));
  const held = await read(a.socket,'snapshot',s => s.tick >= alone.tick+100);
  assert.deepEqual(held.npcs.malee,first.npcs.malee);
  b.send({type:'end_dialogue'});
  await read(a.socket,'snapshot',s => !speaking(s,b) && moved(s,held.npcs.malee));
  console.log('Facing, concurrent visitors, goodbye and patrol resumption passed.');
  await near(a);
  await talk(a);
  await read(b.socket,'snapshot',s => speaking(s,a));
  a.send({type:'teleport',city:'chiang-mai'});
  await read(b.socket,'snapshot',s => player(s,a)?.position[2] === -466 && !speaking(s,a));
  await near(a);
  await talk(a);
  const last = await read(b.socket,'snapshot',s => speaking(s,a));
  a.socket.close();
  await read(b.socket,'snapshot',s => !player(s,a) && moved(s,last.npcs.malee));
  console.log('Teleport and disconnect release the resident.');
  if (process.argv.includes('--expiry')) {
    await near(b);
    await talk(b);
    const start = await read(b.socket,'snapshot',s => speaking(s,b));
    const now = performance.now();
    await read(b.socket,'snapshot',s => !speaking(s,b));
    assert.ok(performance.now()-now > 58000);
    await read(b.socket,'snapshot',s => moved(s,start.npcs.malee));
    console.log('Idle conversation expired and the patrol resumed.');
  }
} finally {
  clearTimeout(timer);
  closePlayers();
}
