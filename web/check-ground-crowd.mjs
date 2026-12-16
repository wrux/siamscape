// Run on a fresh isolated preview. Leaves temporary piles until world shutdown.
import assert from 'node:assert/strict';
import {setTimeout as delay} from 'node:timers/promises';
import {join, read, closePlayers} from './test-players.mjs';

const port = process.env.SIAMSCAPE_WEB_PORT;
assert.ok(port && process.env.SIAMSCAPE_ACCOUNTS_DB?.includes('test'));
const origin = 'http://127.0.0.1:' + port;
const timer = setTimeout(() => { throw Error('Ground crowd check timed out'); }, 85000);

async function visitor(start) {
  const response = await fetch(origin + '/api/demo', {
    method:'POST', headers:{origin, 'content-type':'application/json'}, body:'{}'
  });
  assert.equal(response.status, 200);
  const cookie = response.headers.getSetCookie().map(v => v.split(';')[0]).find(v => v.startsWith('siam_session_'));
  assert.ok(cookie);
  const {name} = await response.json();
  const player = await join(name, cookie, start);
  let balance = player.state.inventory.baht;
  const slot = player.state.pack_slots.indexOf('baht');
  assert.ok(slot >= 0);
  let piles = [];
  player.socket.on('message', raw => {
    const packet = JSON.parse(raw);
    if (packet.type === 'ground') piles = packet.items;
  });
  async function act(action, delta) {
    const reply = read(player.socket,'player_state');
    player.send({type:'ground',action});
    const {state} = await reply;
    balance += delta;
    assert.equal(state.inventory.baht, balance);
    if (!delta) assert.match(state.journal.at(-1), /Too many items/);
  }
  return {
    id:player.id,
    piles:() => piles,
    async visitGrove() {
      const cleared = read(player.socket,'ground',p => p.items.length === 0);
      player.send({type:'teleport_to',point:[-276,-381.7]});
      await cleared;
    },
    drop:(expected = true) => act({kind:'drop', item:'baht', slot, quantity:1, expected:balance}, expected ? -1 : 0),
    take:() => act({kind:'take', id:piles[0].id}, 1)
  };
}

try {
  const market = await Promise.all(Array.from({length:22}, () => visitor('exchange')));
  const grove = await visitor('carvers');
  assert.equal(new Set([...market, grove].map(p => p.id)).size, 23);
  const last = market.at(-1);
  // 21 full personal allowances and four from the final shopper.
  for (let round = 0; round < 12; round++) {
    await Promise.all(market.slice(0, round < 4 ? 22 : 21).map(p => p.drop()));
    await delay(240);
  }
  assert.ok(market.every(p => p.piles().length === (p === last ? 4 : 12)));
  const ids = market.flatMap(p => p.piles().map(item => item.id));
  assert.equal(new Set(ids).size, 256);
  assert.deepEqual(grove.piles(), []);
  await last.drop(false);
  await grove.drop();
  await delay(240);
  assert.equal(grove.piles().length, 1);
  assert.ok(!ids.includes(grove.piles()[0].id));
  await market[0].take();
  await last.drop();
  await delay(240);
  assert.equal(market[0].piles().length, 11);
  assert.equal(last.piles().length, 5);
  await market[1].visitGrove();
  assert.deepEqual(market[1].piles(), []);
  await market[1].drop(false);
  await grove.take();
  await delay(240);
  assert.deepEqual(grove.piles(), []);
  console.log('23 characters, 256 private piles at Chatuchak. Grove drop, pickup, local capacity recovery and personal limit after travel passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
