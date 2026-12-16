import { ticketFor } from './test-login.mjs';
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
  const response = await ticketFor(origin,name,cookie);
  const {ticket}=response;
  const socket = new WebSocket('ws://' + host + '/world', { origin });
  sockets.push(socket);
  await once(socket, 'open');
  const player = { socket, cookie: response.cookie, sales: [], changes: [] };
  socket.on('message', data => {
    const packet = JSON.parse(data);
    if (packet.type === 'market_update') player.changes.push(packet.change);
    if (packet.type === 'sales') player.sales.push(packet);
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
  player.shop = async (object_id, order) => {
    const response = await request({type:'shop',object_id,order}, 'shop');
    assert.equal(response.object_id,object_id);
    return response.notice;
  };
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
  const watcher = await connect('Shopper');
  await watcher.trade('browse');
  await buyer.trade('browse');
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
  assert.deepEqual(seller.sales,[]);
  assert.match((await seller.trade('cancel', first)).notice, /Returned/);
  assert.equal(seller.pack.holy_basil, 1);
  // Wait for the buyer's own next ordered reply before checking earlier events.
  await buyer.trade('browse');
  const added = row => ({kind:'listed',offer:{...row,...lot,mine:false,sold:false}});
  const removed = row => ({kind:'removed',...row});
  assert.deepEqual(buyer.changes,[added(first),removed(first)]);
  buyer.socket.send(JSON.stringify({type:'close_market'}));
  // Process a round trip on the buyer socket without reopening the ledger.
  await buyer.shop('da_supplies');
  const second = await list();
  assert.notEqual(second.id, first.id);
  seller.socket.close();
  await sleep(2200);
  await buyer.sort();
  assert.equal(buyer.pack.baht, 2);
  assert.ok((await buyer.trade('browse')).offers.some(o => !o.mine && o.id === second.id));
  assert.deepEqual(buyer.changes,[added(first),removed(first)]);
  assert.match((await buyer.trade('buy', second)).notice, /Bought/);
  assert.match((await buyer.trade('buy', second)).notice, /unavailable/);
  buyer.socket.close();
  seller = await connect('Herbalist', seller.cookie);
  assert.ok((await seller.trade('browse')).offers.some(o => o.mine && o.sold));
  assert.deepEqual(seller.sales,[{type:'sales',reminder:true,offers:[{...lot,...second,mine:true,sold:true}]}]);
  assert.match((await seller.trade('cancel', second)).notice, /changed/);
  assert.match((await seller.trade('collect', second)).notice, /Collected/);
  assert.match((await seller.trade('collect', second)).notice, /no longer/);
  assert.equal(seller.pack.baht, 4);
  await watcher.trade('browse');
  assert.deepEqual(watcher.changes,[added(first),removed(first),added(second),removed(second)]);
  assert.deepEqual(watcher.sales,[]);
  assert.deepEqual(visitor.changes,[]);
  console.log('Live rows passed listing, cancellation, sale, failed orders, private collection, range and closing the counter.');
  buyer = await connect('Merchant', buyer.cookie);
  assert.equal(buyer.pack.holy_basil, 2);
  assert.equal(buyer.pack.baht, undefined);
  console.log('Market passed distance, stock, price, ownership, cancellation, offline sale, duplicate orders and reconnect.');
  const da='da_supplies', cart='mill_cart';
  const basil={item:'holy_basil',quantity:2,buy:false,unit_price:1};
  assert.match(await visitor.shop(da,basil),/closer/);
  assert.match(await buyer.shop(cart,basil),/closer/);
  assert.match(await buyer.shop(counter,basil),/closer/);
  assert.equal(await buyer.shop(da), '');
  assert.match(await buyer.shop(da,{...basil,unit_price:25}),/Price changed/);
  assert.match(await buyer.shop(da,{...basil,item:'baht'}),/doesn't trade/);
  assert.match(await buyer.shop(da,{...basil,quantity:100}),/between/);
  assert.match(await buyer.shop(da,{...basil,quantity:3}),/Not enough items/);
  assert.deepEqual(buyer.pack,{holy_basil:2});
  assert.match(await buyer.shop(da,basil),/Sold 2/);
  assert.deepEqual(buyer.pack,{baht:2});
  assert.match(await buyer.shop(da,{...basil,buy:true,unit_price:2}),/Not enough baht/);
  assert.match(await buyer.shop(da,{...basil,buy:true,unit_price:2,quantity:1}),/Bought 1/);
  assert.deepEqual(buyer.pack,{holy_basil:1});
  buyer.socket.close();
  await once(buyer.socket,'close');
  buyer=await connect('Merchant',buyer.cookie);
  assert.deepEqual(buyer.pack,{holy_basil:1});
  const listed = await buyer.trade('list', lot);
  const own = listed.offers.find(o=>o.mine);
  assert.ok(own);
  buyer.socket.send(JSON.stringify({type:'teleport_to',point:[43,0]}));
  await new Promise(resolve=>{
    function arrived(raw) {
      const packet=JSON.parse(raw);
      if (packet.type==='snapshot' && packet.players.some(p=>p.position[0]===43 && p.name==='Merchant')) {
        buyer.socket.off('message',arrived);
        resolve();
      }
    }
    buyer.socket.on('message',arrived);
  });
  assert.match((await seller.trade('buy',{id:own.id})).notice,/Bought/);
  assert.match((await seller.trade('buy',{id:own.id})).notice,/unavailable/);
  assert.match((await buyer.trade('browse')).notice,/closer/);
  assert.deepEqual(buyer.sales,[{type:'sales',reminder:false,offers:[{...own,sold:true}]}]);
  assert.equal(buyer.pack.baht,undefined);
  assert.deepEqual(visitor.sales,[]);
  assert.equal(seller.sales.length,1);
  const closed = once(seller.socket,'close');
  seller.socket.close();
  await closed;
  seller=await connect('Herbalist', seller.cookie);
  await seller.trade('browse');
  assert.deepEqual(seller.sales,[]);
  console.log('Private remote sale, duplicate suppression and collected proceeds on reconnect passed.');
  console.log('Fixed-price shops passed location, catalogue, quantity, quote, balance and saved purchase checks.');
} finally {
  clearTimeout(timeout);
  for (const socket of sockets) socket.close();
}
