// Disposable preview only. Run twenty synchronised ten-cast batches in one cell.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { WebSocket } from 'ws';
import { api } from './test-login.mjs';

const port = process.env.SIAMSCAPE_WEB_PORT;
assert.ok(port && process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const origin = 'http://127.0.0.1:' + port;
const count = 20;
const sockets = [];
const ticks = new Map();
const rewards = new Map();
const timer = setTimeout(() => { throw Error('Crowd test timed out'); }, 85000);

async function visitor(i) {
  const response = await fetch(origin + '/api/demo', {
    method:'POST', headers:{origin, 'content-type':'application/json'}, body:'{}'
  });
  assert.equal(response.status, 200);
  const cookie = response.headers.getSetCookie().map(c => c.split(';')[0])
    .find(c => c.startsWith('siam_session_'));
  assert.ok(cookie);
  const ticket = await api(origin, 'ticket', await response.json(), cookie);
  const socket = new WebSocket('ws://127.0.0.1:' + port + '/world', {origin});
  sockets.push(socket);
  await once(socket, 'open');
  let player, tick, last, casts = 0;
  const ready = Promise.withResolvers();
  const complete = Promise.withResolvers();
  socket.on('message', bytes => {
    const packet = JSON.parse(bytes);
    assert.notEqual(packet.type, 'join_rejected');
    if (packet.type === 'welcome') {
      player = packet.player_id;
      assert.equal(packet.state.inventory.holy_basil, 30);
      ready.resolve();
    } else if (packet.type === 'snapshot') {
      if (tick !== undefined) assert.equal(packet.tick, tick + 1);
      tick = packet.tick;
      if (i === 0) {
        const now = performance.now();
        if (last) ticks.set(tick, now - last);
        last = now;
      }
    } else if (packet.type === 'player_state') {
      assert.equal(packet.player_id, player);
      casts++;
      assert.equal(packet.state.inventory.holy_basil, 30 - 2 * casts);
      assert.equal(packet.state.inventory.balm, 5 + casts);
      assert.equal(packet.state.skill_xp.sak_yant, 9200 + casts * 9);
      rewards.set(tick, (rewards.get(tick) ?? 0) + 1);
      if (casts === 10) complete.resolve();
    }
  });
  socket.send(JSON.stringify({type:'join', ticket:ticket.ticket, start:'exchange'}));
  await ready.promise;
  return {socket, id:ticket.character_id, complete:complete.promise};
}

try {
  const players = await Promise.all(Array.from({length:count}, (_, i) => visitor(i)));
  assert.equal(new Set(players.map(p => p.id)).size, count);
  // Send the burst immediately after a common snapshot to minimise tick splitting.
  await once(players[0].socket, 'message');
  for (const {socket} of players) socket.send(JSON.stringify({type:'cast', spell:'spell_dew', repeat:true}));
  await Promise.all(players.map(p => p.complete));
  const saved = execFileSync('php', ['-r', `
    $db = new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB'));
    $ids = json_decode($argv[1]);
    $query = $db->prepare('SELECT progress FROM characters WHERE id=?');
    foreach ($ids as $id) {
      $query->execute([$id]);
      $p = json_decode($query->fetchColumn());
      if ($p->inventory->balm !== 15 || $p->inventory->holy_basil !== 10 || $p->skill_xp->sak_yant !== 9290) exit(1);
    }
    echo count($ids);
  `, JSON.stringify(players.map(p => p.id))], {encoding:'utf8'});
  assert.equal(Number(saved), count);
  const samples = [...rewards.keys()].map(t => ticks.get(t)).sort((a,b) => a-b);
  assert.ok(samples.every(Number.isFinite));
  assert.ok(Math.max(...rewards.values()) > 1, 'No simultaneous rewards observed');
  console.log(count, 'characters, 200 private rewards, no skipped ticks, all saved.');
  console.log('Peak simultaneous rewards', Math.max(...rewards.values()),
    'Reward tick intervals (ms)', samples.map(v => v.toFixed(1)).join(', '));
} finally {
  clearTimeout(timer);
  for (const socket of sockets) socket.close();
}
