// Starts its own disposable Laravel database and gateway. Never signals an existing preview.
import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { WebSocket } from 'ws';
import { ticketFor } from './test-login.mjs';

const reservations=await Promise.all([0,1,2].map(async()=>{
  const listener=createServer().listen(0,'127.0.0.1');
  await once(listener,'listening');
  return listener;
}));
const [web,game,api]=reservations.map(s=>s.address().port);
await Promise.all(reservations.map(s=>new Promise(resolve=>s.close(resolve))));
const dir=await mkdtemp(join(tmpdir(),'siamscape-shutdown-'));
const origin='http://127.0.0.1:'+web;
const env={...process.env, SIAMSCAPE_EXTERNAL_SERVER:'', SIAMSCAPE_WEB_PORT:web,
  SIAMSCAPE_GAME_PORT:game,SIAMSCAPE_API_PORT:api,SIAMSCAPE_ACCOUNTS_DB:join(dir,'test.sqlite')};
let preview,exit,log;
const timeout=setTimeout(()=>{
  preview?.kill('SIGTERM');
  throw Error('Shutdown test timed out\n'+log);
},45000);
async function start() {
  log='';
  preview=spawn(process.execPath,['web/serve.mjs'],{env,stdio:['ignore','pipe','pipe']});
  exit=once(preview,'exit');
  await new Promise((resolve,reject)=>{
    function output(bytes) {
      log+=bytes;
      if(log.includes('world server listening') && log.includes('Development Server')) resolve();
    }
    preview.stdout.on('data',output);
    preview.stderr.on('data',output);
    exit.then(()=>reject(Error(log)),reject);
  });
}
async function stop(signal) {
  preview.kill(signal);
  const [code]=await exit;
  preview=null;
  assert.equal(code,0,log);
  assert.match(log,/World stopped\. Saved 2 character/,log);
}
function read(socket,type,check=()=>true) {
  return new Promise(resolve=>{
    function receive(bytes) {
      const data=JSON.parse(bytes);
      assert.notEqual(data.type,'join_rejected');
      if(data.type===type && check(data)) {
        socket.off('message',receive);
        resolve(data);
      }
    }
    socket.on('message',receive);
  });
}
async function enter(name,previous) {
  const ticket=await ticketFor(origin,name,previous?.cookie);
  const socket=new WebSocket(origin.replace('http:','ws:')+'/world',{origin});
  await once(socket,'open');
  const send=packet=>socket.send(JSON.stringify(packet));
  const ready=read(socket,'welcome');
  send({type:'join',ticket:ticket.ticket,start:previous?null:'bagan'});
  const {player_id:id,state}=await ready;
  const position=frame=>frame.players.find(p=>p.id===id).position;
  return {socket,send,state,position,cookie:ticket.cookie};
}
try {
  await start();
  const miner=await enter('Miner');
  const walker=await enter('Walker');
  miner.send({type:'move_to',destination:[-517,0,-631]});
  await read(miner.socket,'snapshot',frame=>{
    const [x,,z]=miner.position(frame);
    return Math.hypot(x+517,z+631)<.05;
  });
  miner.send({type:'interact',object_id:'clay_south',interaction_id:'dig_clay',repeat:true});
  const earned=(await read(miner.socket,'player_state')).state;
  assert.equal(earned.inventory.red_clay,1);
  assert.equal(earned.skill_xp.mining,16);
  // Stop while the resource is recovering, immediately after a new arrival.
  walker.send({type:'teleport_to',point:[-517,-636]});
  await read(walker.socket,'snapshot',frame=>walker.position(frame)[2]===-636);
  await stop('SIGTERM');
  const positions=JSON.parse(execFileSync('php',['-r',`
    $db=new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB'));
    echo json_encode($db->query("select name,last_z from characters")->fetchAll(PDO::FETCH_KEY_PAIR));
  `],{env,encoding:'utf8'}));
  assert.equal(positions.Walker,-636);
  await start();
  const resumed=await enter('Miner',miner);
  const arrived=await enter('Walker',walker);
  assert.deepEqual(resumed.state,earned);
  const frame=await read(arrived.socket,'snapshot');
  assert.deepEqual(arrived.position(frame),[-517,0,-636]);
  assert.ok(!frame.work.some(job=>job.object_id==='clay_south'));
  await stop('SIGINT');
  console.log('SIGTERM and SIGINT saved connected characters. Restart restored movement and only completed rewards.');
} finally {
  clearTimeout(timeout);
  if(preview){ preview.kill('SIGTERM'); await exit; }
  await rm(dir,{recursive:true,force:true});
}
