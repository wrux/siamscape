// Run only on an isolated server with a test accounts database.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {once} from 'node:events';
import {setTimeout as delay} from 'node:timers/promises';
import {join, read, closePlayers} from './test-players.mjs';

const timer=setTimeout(()=>{throw Error('Ground item check timed out')},65000);
async function act(player,action){
  const reply=read(player.socket,'player_state');
  player.send({type:'ground',action});
  return (await reply).state;
}
// Fail exactly this newly registered test character's progress writes.
async function failSave(name, player, action) {
  assert.match(name,/^[A-Za-z]+[0-9]+$/);
  const sql=statement=>execFileSync('php',['-r',
    "$db=new PDO('sqlite:'.getenv('SIAMSCAPE_ACCOUNTS_DB')); $db->exec($argv[1]);",statement]);
  const trigger='fail_ground_'+name;
  sql(`CREATE TRIGGER ${trigger} BEFORE UPDATE OF progress ON characters
    WHEN OLD.name='${name}' BEGIN SELECT RAISE(ABORT,'simulated ground save failure'); END`);
  try {
    const state=await act(player,action);
    assert.match(state.journal.at(-1),/Could not save/);
    return state;
  } finally {
    sql(`DROP TRIGGER ${trigger}`);
  }
}
async function reconnect(player,name){
  const closed=once(player.socket,'close');
  player.socket.close();
  await closed;
  return join(name,player.cookie,'buffalo');
}
try {
  const names=['Rice','Field','Reed'].map(prefix=>prefix+Date.now());
  const [owner,a,b]=await Promise.all(names.map(name=>join(name,undefined,'buffalo')));
  const near=p=>p.walk(-118.3,-322.34);
  await Promise.all([near(owner),near(a)]);
  const picked=await owner.act('paddy_-231_-640_0','pick_rice');
  const item='sticky_rice';
  const drop={kind:'drop',slot:picked.pack_slots.indexOf(item),item,expected:1,quantity:1};
  assert.equal(picked.inventory[item],1);
  assert.ok(drop.slot>=0);
  assert.equal((await act(owner,{...drop,expected:2})).inventory[item],1);
  await delay(250);
  assert.equal((await failSave(names[0],owner,drop)).inventory[item],1);
  await delay(250);
  const privateView=read(owner.socket,'ground');
  const visible=[a,b].map(p=>read(p.socket,'ground'));
  const start=Date.now();
  const dropped=await act(owner,drop);
  assert.equal(dropped.inventory[item],undefined);
  const {items:[pile]}=await privateView;
  assert.equal(pile.item,item);
  assert.equal(pile.public,false);
  const take={kind:'take',id:pile.id};
  assert.match((await act(a,take)).journal.at(-1),/no longer here/);
  await delay(250);
  assert.match((await act(owner,drop)).journal.at(-1),/pack changed/);
  const returned=await reconnect(owner,names[0]);
  assert.equal(returned.state.inventory[item],undefined);
  console.log('Stale drops and early pickup refused. Owner debit survived reconnect.');
  for(const view of await Promise.all(visible)){
    assert.deepEqual(view.items,[{...pile,public:true}]);
  }
  assert.ok(Date.now()-start>=19900);
  assert.match((await act(b,take)).journal.at(-1),/closer/);
  await near(b);
  assert.equal((await failSave(names[1],a,take)).inventory[item],undefined);
  await delay(250);
  console.log('Failed saves rolled back both drop and pickup.');
  const cleared=[a,b,returned].map(p=>read(p.socket,'ground',msg=>!msg.items.length));
  const results=await Promise.all([act(a,take),act(b,take)]);
  const counts=results.map(s=>s.inventory[item]??0);
  assert.deepEqual([...counts].sort(),[0,1]);
  await Promise.all(cleared);
  const saved=await Promise.all([reconnect(a,names[1]),reconnect(b,names[2])]);
  assert.deepEqual(saved.map(p=>p.state.inventory[item]??0),counts);
  console.log('Public after 20s. Distance checked. Two simultaneous pickups yielded one saved stack and cleared all views.');
}finally{
  clearTimeout(timer);
  closePlayers();
}
