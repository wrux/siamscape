// Run against an isolated accounts preview. Both characters earn their supplies.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { setTimeout as sleep } from 'node:timers/promises';
import { WebSocket } from 'ws';
import { ticketFor } from './test-login.mjs';

const host = '127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const origin = 'http://' + host;
const sockets = [];
async function connect(name, cookie='', start='exchange') {
  const login = await ticketFor(origin, name, cookie);
  const ws = new WebSocket('ws://' + host + '/world', {origin});
  sockets.push(ws);
  const p = {ws, cookie:login.cookie, packets:[]};
  p.send = obj => ws.send(JSON.stringify(obj));
  p.swap = (kind, extra={}) => p.send({type:'swap', action:{kind, revision:p.view?.revision, ...extra}});
  p.wait = async predicate => {
    for (let i=0; i<250; i++) {
      if (predicate(p)) return;
      await sleep(30);
    }
    throw Error(name+' timed out '+JSON.stringify(p.packets.slice(-4)));
  };
  ws.on('message', data => {
    const msg=JSON.parse(data);
    if (msg.type==='snapshot') {
      p.counterFree=!(msg.work??[]).some(job=>job.object_id==='exchange_counter');
      p.traders=msg.players.filter(actor=>actor.can_trade).map(actor=>actor.id);
      return;
    }
    if (msg.type==='welcome') p.id=msg.player_id;
    if (msg.state) {
      p.pack=msg.state.inventory;
      p.journal=msg.state.journal;
    }
    if (msg.type==='swap') p.view=msg.view;
    p.packets.push({type:msg.type, notice:msg.notice||msg.text,view:msg.view});
  });
  await once(ws,'open');
  p.send({type:'join',ticket:login.ticket,start});
  await p.wait(p=>p.id);
  return p;
}
async function open(a,b) {
  a.swap('invite',{player_id:b.id});
  await b.wait(p=>p.view?.incoming);
  b.swap('accept');
  await Promise.all([a,b].map(p=>p.wait(p=>p.view && !p.view.incoming && !p.view.waiting)));
}
try {
  let a=await connect('Orchid'), b=await connect('Jasmine');
  await a.wait(p=>p.traders?.includes(a.id) && p.traders.includes(b.id));
  const far=await connect('Bamboo','','canal');
  far.swap('invite',{player_id:a.id});
  await far.wait(p=>p.packets.some(m=>m.notice?.includes('unavailable')));
  for (const p of [a,b]){
    await p.wait(p=>p.counterFree);
    p.send({type:'interact',object_id:'exchange_counter',interaction_id:'sort_goods'});
    await p.wait(p=>p.pack.holy_basil===1);
  }
  await open(a,b);
  a.swap('set',{item:'holy_basil',quantity:2});
  a.swap('set',{item:'holy_basil',quantity:1});
  await b.wait(p=>p.view.theirs.holy_basil===1);
  await a.wait(p=>p.view.mine.holy_basil===1);
  a.swap('accept');
  await b.wait(p=>p.view.peer_ready);
  const stale=b.view.revision;
  b.swap('set',{item:'baht',quantity:2});
  await a.wait(p=>p.view.theirs.baht===2);
  assert.equal(a.view.ready,false);
  b.swap('accept',{revision:stale});
  a.swap('accept');
  await b.wait(p=>p.view.peer_ready && p.view.mine.baht===2);
  assert.equal(b.view.review,false);
  b.swap('accept');
  await Promise.all([a,b].map(p=>p.wait(p=>p.view.review)));
  b.swap('set',{item:'baht',quantity:0});
  a.swap('accept'); // Even the current revision cannot reuse the first approval.
  b.swap('confirm');
  await a.wait(p=>p.view?.peer_ready);
  assert.equal(a.view.theirs.baht,2);
  assert.equal(a.pack.baht,2);
  a.swap('confirm');
  a.swap('confirm');
  await Promise.all([a,b].map(p=>p.wait(p=>p.view===null)));
  const verify=()=>{
    assert.equal(a.pack.baht,4);
    assert.equal(a.pack.holy_basil,undefined);
    assert.equal(b.pack.holy_basil,2);
    assert.equal(b.pack.baht,undefined);
    assert.deepEqual(a.journal.slice(-2), ['Gave Holy Basil x1 to Jasmine.', 'Received Baht x2 from Jasmine.']);
    assert.deepEqual(b.journal.slice(-2), ['Gave Baht x2 to Orchid.', 'Received Holy Basil x1 from Orchid.']);
  };
  verify();
  await open(b,a);
  a.swap('decline',{token:a.view.token});
  await b.wait(p=>p.view===null);
  verify();
  a.ws.close(); b.ws.close();
  await sleep(350);
  a=await connect('Orchid',a.cookie);
  b=await connect('Jasmine',b.cookie);
  verify();
  await open(a,b);
  a.swap('set',{item:'baht',quantity:4});
  await b.wait(p=>p.view.theirs.baht===4);
  a.ws.close();
  await b.wait(p=>p.view===null);
  verify();
  a=await connect('Orchid',a.cookie);
  await open(b,a);
  b.swap('set',{item:'holy_basil',quantity:2});
  await Promise.all([a,b].map(p=>p.wait(p=>p.view.mine.holy_basil===2 || p.view.theirs.holy_basil===2)));
  a.swap('accept');
  b.swap('accept');
  await Promise.all([a,b].map(p=>p.wait(p=>p.view.review)));
  // A concurrent listing takes one of the items after the review opened.
  b.send({type:'market',object_id:'exchange_counter',order:{kind:'list',item:'holy_basil',quantity:1,price:2}});
  await b.wait(p=>p.pack.holy_basil===1);
  a.swap('confirm');
  b.swap('confirm');
  await Promise.all([a,b].map(p=>p.wait(p=>p.view===null)));
  assert.equal(a.pack.holy_basil,undefined);
  assert.equal(b.pack.holy_basil,1);
  assert.match(b.packets.at(-1).notice,/cancelled/);
  await open(a,b);
  b.send({type:'teleport',city:'bagan'});
  await a.wait(p=>p.view===null);
  assert.match(a.packets.at(-1).notice,/range/);
  console.log('Direct trades passed changed ownership, teleport, range, quantity, reapproval, review lock, duplicate confirmation, decline, saved receipts and balances and disconnect.');
} finally {
  for (const ws of sockets) ws.close();
}
