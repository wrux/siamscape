// Run on an isolated preview with an empty exchange.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { setTimeout as sleep } from 'node:timers/promises';
import { WebSocket } from 'ws';

const host = '127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin = 'http://' + host;
const counter = 'exchange_counter';
const sockets = [];
const timeout = setTimeout(() => { throw Error('Market test timed out'); }, 25000);

async function connect(name, cookie = '', start = 'exchange') {
  const response = await fetch(origin + '/api/ticket', {
    method: 'POST', headers: { 'content-type': 'application/json', origin, cookie },
    body: JSON.stringify({ name })
  });
  assert.equal(response.status, 200);
  const { ticket } = await response.json();
  const socket = new WebSocket('ws://' + host + '/world', { origin });
  sockets.push(socket);
  await once(socket, 'open');
  const player = { socket, cookie: response.headers.get('set-cookie').split(';')[0] };
  socket.on('message', data => {
    const packet = JSON.parse(data);
    if (packet.state) player.pack = packet.state.inventory;
  });
  function request(payload, type) {
    return new Promise(resolve => {
      function receive(raw) {
        const packet = JSON.parse(raw);
        if (packet.type === 'join_rejected') throw Error(packet.reason);
        if (packet.type === type) {
          socket.off('message', receive);
          resolve(packet);
        }
      }
      socket.on('message', receive);
      socket.send(JSON.stringify(payload));
    });
  }
  await request({ type: 'join', ticket, start }, 'welcome');
  player.trade = (kind, fields = {}) => request({
    type: 'market', object_id: counter, order: { kind, ...fields }
  }, 'market');
  player.sort = () => request({
    type: 'interact', object_id: counter, interaction_id: 'sort_goods'
  }, 'player_state');
  return player;
}

try {
  let seller = await connect('Herbalist');
  let buyer = await connect('Merchant');
  const visitor = await connect('Visitor', '', 'canal');
  assert.match((await visitor.trade('browse')).notice, /closer/);
  const lot = { item: 'holy_basil', quantity: 1, price: 2 };
  assert.match((await seller.trade('list', lot)).notice, /Not enough items/);
  await seller.sort();
  assert.equal(seller.pack.holy_basil, 1);
  assert.match((await seller.trade('list', { ...lot, price: 0 })).notice, /Invalid/);
  assert.match((await seller.trade('list', { ...lot, item: 'baht' })).notice, /cannot/);
  const list = async () => {
    const result = await seller.trade('list', lot);
    assert.match(result.notice, /Listed/);
    assert.equal(seller.pack.holy_basil, undefined);
    return { id: result.offers.find(o => o.mine).id };
  };
  const first = await list();
  assert.match((await seller.trade('buy', first)).notice, /unavailable/);
  assert.match((await buyer.trade('cancel', first)).notice, /changed/);
  assert.match((await buyer.trade('buy', first)).notice, /Not enough baht/);
  assert.match((await seller.trade('cancel', first)).notice, /Returned/);
  assert.equal(seller.pack.holy_basil, 1);
  const second = await list();
  assert.notEqual(second.id, first.id);
  seller.socket.close();
  await sleep(2200);
  await buyer.sort();
  assert.equal(buyer.pack.baht, 2);
  assert.ok((await buyer.trade('browse')).offers.some(o => !o.mine && o.id === second.id));
  assert.match((await buyer.trade('buy', second)).notice, /Bought/);
  assert.match((await buyer.trade('buy', second)).notice, /unavailable/);
  buyer.socket.close();
  seller = await connect('Herbalist', seller.cookie);
  assert.ok((await seller.trade('browse')).offers.some(o => o.mine && o.sold));
  assert.match((await seller.trade('cancel', second)).notice, /changed/);
  assert.match((await seller.trade('collect', second)).notice, /Collected/);
  assert.match((await seller.trade('collect', second)).notice, /no longer/);
  assert.equal(seller.pack.baht, 4);
  buyer = await connect('Merchant', buyer.cookie);
  assert.equal(buyer.pack.holy_basil, 2);
  assert.equal(buyer.pack.baht, undefined);
  console.log('Market passed distance, stock, price, ownership, cancellation, offline sale, duplicate orders and reconnect.');
} finally {
  clearTimeout(timeout);
  for (const socket of sockets) socket.close();
}
