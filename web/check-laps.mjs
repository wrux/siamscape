// Run on an isolated preview with demo characters enabled.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { api } from './test-login.mjs';
import { join, read, closePlayers } from './test-players.mjs';

const origin = 'http://127.0.0.1:' + (process.env.SIAMSCAPE_WEB_PORT || 4174);
const timer = setTimeout(() => { throw Error('Agility course timed out'); }, 165000);
async function travel(player, x, z, teleport = false) {
  player.send(teleport ? {type:'teleport_to', point:[x,z]} : {type:'move_to', destination:[x,0,z]});
  let last;
  for (let i=0; i<450; i++) {
    const packet = await read(player.socket,'snapshot');
    last = packet.players.find(p=>p.id === player.id).position;
    if (Math.hypot(last[0]-x,last[2]-z)<0.08) return;
  }
  assert.fail('Failed to reach '+[x,z]+' from '+last);
}
try {
  const {name,cookie} = await api(origin,'demo');
  const runner = await join(name,cookie,'canal');
  const novice = await join('Lap'+Date.now(),undefined,'canal');
  let xp = runner.state.skill_xp.agility;
  const records = {};
  for (const [key,level,reward,start,stops] of [
    ['canal',10,95,[30.5,-0.5],[['ruby',31.7,-8.5],['sun',54.4,-5.5],['jade',54.2,10.5],['finish',31.9,2.3]]],
    ['wall',25,180,[-258.5,-486],[['ruby',-280.5,-486],['sun',-282,-536.5],['jade',-231.5,-538],['indigo',-230,-487.5],['finish',-250.5,-486]]]
  ]) {
    const quest = key+'_lap';
    const begin = p=>p.act(key+'_drum','start_'+quest);
    await Promise.all([runner,novice].map(p=>travel(p,...start,true)));
    const locked = await begin(novice);
    assert.match(locked.journal.at(-1),new RegExp('level '+level+' Agility'));
    assert.equal(locked.trial,undefined);
    let state = await begin(runner);
    assert.equal(state.trial.quest,quest);
    for (const [index,[step,x,z]] of stops.entries()) {
      await travel(runner,x,z);
      const flag = key+'_'+step;
      state = await runner.act(flag,'tag_'+flag);
      assert.equal(state.quest_steps[quest],index+1);
      assert.equal(state.skill_xp.agility,xp+(step==='finish'?reward:0));
    }
    xp += reward;
    assert.equal(state.trial,undefined);
    assert.equal(state.completions[quest],1);
    records[quest] = state.best_ms[quest];
    assert.ok(records[quest]>0);
    console.log(quest,records[quest],'ms,',reward,'XP');
  }
  const closed = once(runner.socket,'close');
  runner.socket.close();
  await closed;
  const saved = (await join(name,cookie,'canal')).state;
  assert.equal(saved.skill_xp.agility,xp);
  for (const [quest,value] of Object.entries(records)) assert.equal(saved.best_ms[quest],value);
  console.log('Both Agility gates, ordered laps, private rewards and saved times passed.');
} finally {
  clearTimeout(timer);
  closePlayers();
}
