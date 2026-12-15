import test from 'node:test';
import assert from 'node:assert/strict';
import { worldLink } from './world-link.mjs';

function fixture() {
  let now = 0, timer;
  const clock = {
    performance: { now: () => now },
    setTimeout(callback, ms) { return timer = {callback, due:now+ms}; },
    clearTimeout(id) { if (timer === id) timer = undefined; },
  };
  const events = [];
  const link = worldLink({clock, start:'parasol', retry:()=>events.push('retry'), reject:r=>events.push(r)});
  function join(ticket) {
    const socket = {
      readyState:1, packets:[],
      send(data) { this.packets.push(JSON.parse(data)); },
      close() { this.readyState = 3; },
      receive(type, fields) { this.onmessage({data:JSON.stringify({type,...fields})}); },
    };
    link.attach(socket, {ticket});
    socket.onopen();
    return socket;
  }
  return {join, link, events, expire() { now = timer.due; timer.callback(); }};
}

test('only accept commands after the first world snapshot and keep ordered updates', () => {
  const {link, join} = fixture();
  const socket = join('a');
  const move = '{"type":"move"}';
  socket.receive('welcome',{player_id:1});
  assert.equal(link.send(move),false);
  socket.receive('snapshot',{tick:1});
  socket.receive('snapshot',{tick:2});
  socket.receive('chat',{text:'hello'});
  socket.receive('snapshot',{tick:3});
  assert.equal(link.send(move),true);
  assert.deepEqual(socket.packets,[{type:'join',start:'parasol',ticket:'a'},{type:'move'}]);
  assert.deepEqual(Array.from({length:4},()=>JSON.parse(link.read())),[
    {type:'welcome',player_id:1},{type:'snapshot',tick:2},{type:'chat',text:'hello'},{type:'snapshot',tick:3},
  ]);
});

test('a stalled stream cannot send late updates or override saved location', () => {
  const {link, join, events, expire} = fixture();
  const old = join('a');
  old.receive('welcome',{player_id:1});
  link.read();
  expire();
  assert.equal(old.readyState,3);
  assert.equal(link.read(),'');
  const fresh = join('b');
  old.onclose();
  old.receive('snapshot',{tick:99});
  assert.equal(link.read(),undefined);
  assert.deepEqual(fresh.packets,[{type:'join',ticket:'b',start:null}]);
  link.stop();
  fresh.onclose();
  assert.deepEqual(events,['retry']);
});

test('retry an interrupted first join with the chosen district, surface rejection', () => {
  const {join, events} = fixture();
  join('a').onclose();
  const fresh = join('b');
  assert.equal(fresh.packets[0].start,'parasol');
  fresh.receive('join_rejected',{reason:'taken'});
  fresh.onclose();
  assert.deepEqual(events,['retry','taken']);
});

test('resume from a new login when a sleeping tab overflows its queue', () => {
  const {join, link, events} = fixture();
  const socket = join('a');
  for(let i=0;i<300;i++) socket.receive('chat',{text:String(i)});
  assert.equal(link.read(),'');
  assert.equal(link.read(),undefined);
  assert.deepEqual(events,['retry']);
});

test('commands during reconnect stay out of both the old and replacement world', () => {
  const {link, join} = fixture();
  const old = join('a');
  old.receive('welcome',{player_id:1});
  old.receive('snapshot',{tick:1});
  assert.equal(link.send('{"type":"move_to","destination":[1,0,2]}'),true);
  old.onclose();
  assert.equal(link.send('{"type":"stop_walking"}'),false);
  const fresh = join('b');
  old.receive('snapshot',{tick:2});
  assert.equal(link.send('{"type":"toggle_run"}'),false);
  fresh.receive('welcome',{player_id:2});
  assert.equal(link.send('{"type":"stop_walking"}'),false);
  fresh.receive('snapshot',{tick:3});
  assert.equal(link.send('{"type":"move_to","destination":[3,0,4]}'),true);
  assert.equal(link.send('{"type":"stop_walking"}'),true);
  assert.deepEqual(old.packets.slice(1),[{type:'move_to',destination:[1,0,2]}]);
  assert.deepEqual(fresh.packets.slice(1),[
    {type:'move_to',destination:[3,0,4]}, {type:'stop_walking'}
  ]);
});
