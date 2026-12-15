const canvas = document.querySelector('canvas');
const loading = document.querySelector('#loading');
const status = loading.querySelector('p');
const progress = loading.querySelector('progress');
const retry = loading.querySelector('form');
const character = retry.querySelector('input');
let failed = false;
let joining = false;
const definitions = new Map();
const inbox = [];
let socket;
const params = new URLSearchParams(location.search);
const name = params.get('name') || 'Wayfarer';
let start = params.get('start');

retry.onsubmit = event => {
  event.preventDefault();
  if (character.hidden) return location.reload();
  const next = character.value.trim();
  if (!/^[\p{L}\p{M}0-9 _-]{1,24}$/u.test(next)) {
    character.setCustomValidity('Choose 1–24 letters, numbers, spaces, underscores or hyphens.');
    character.reportValidity();
    return;
  }
  params.set('name',next);
  location.search = params.toString();
};
character.oninput = () => character.setCustomValidity('');

async function connect() {
  if (failed) return;
  let session;
  try {
    const issue = () => fetch('/api/ticket',{method:'POST',
      headers:{'Content-Type':'application/json'},body:JSON.stringify({name}),signal:AbortSignal.timeout(6000)});
    // Serialize first-time visits so two tabs share the same browser identity.
    const response = navigator.locks ? await navigator.locks.request('siam-guest', issue) : await issue();
    if (response.status===422) return fail('Choose a name with up to 24 letters, numbers, spaces, underscores or hyphens.',true);
    if (!response.ok) throw Error('Account service unavailable');
    session=await response.json();
  } catch {
    setTimeout(connect,2000);
    return;
  }
  if (failed) return;
  let rejected=false;
  socket = new WebSocket('ws://' + location.host + '/world');
  socket.onopen = () => socket.send(JSON.stringify({type:'join',start,
    ...(session.local ? {name,account_id:name} : {ticket:session.ticket})}));
  socket.onclose = () => {
    if (failed || rejected) return;
    inbox.push('');
    setTimeout(connect, 2000);
  };
  socket.onmessage = ({data}) => {
    if (data.startsWith('{"type":"join_rejected",')) {
      rejected=true;
      fail(JSON.parse(data).reason,true);
      return;
    }
    // A district link applies only to the first successful connection.
    if (data.startsWith('{"type":"welcome",')) start = null;
    // Background tabs suspend animation frames. Only the newest position snapshot
    // matters, while welcomes, journal changes and disconnects must stay ordered.
    const snapshot = '{"type":"snapshot",';
    if (data.startsWith(snapshot) && inbox.at(-1)?.startsWith(snapshot)) {
      inbox[inbox.length - 1] = data;
    } else if (inbox.length < 256) inbox.push(data);
    else {
      inbox.length = 0;
      socket.close();
    }
  };
}
window.siamDefinition = key => definitions.get(key);
window.siamRead = () => inbox.shift();
window.siamSend = packet => {
  if (socket?.readyState === WebSocket.OPEN) socket.send(packet);
};
window.siamBegin = () => {
  if (joining || failed) return;
  joining = true;
  status.textContent = 'Entering Krung Thep…';
  connect();
};
window.siamLoading = (loaded,total,waiting) => {
  if (failed || total === 0) return;
  progress.max = total;
  progress.value = loaded;
  const message = loaded < total ? 'Preparing the scenery…'
    : waiting ? 'Joining the world…' : 'Lighting the streets…';
  if (status.textContent !== message) status.textContent = message;
};
window.siamLoadError = path => fail('Could not load ' + path);
window.siamReady = () => {
  if (failed) return;
  window.siamBegin();
  loading.hidden = true;
  canvas.inert = false;
  canvas.focus({preventScroll:true});
};
canvas.oncontextmenu = event => event.preventDefault();
canvas.onpointerdown = () => canvas.focus();
function fail(error, chooseName = false) {
  if (failed) return;
  failed = true;
  socket?.close();
  if (!chooseName) console.error(error);
  canvas.inert = true;
  loading.hidden = false;
  loading.classList.add('failed');
  progress.hidden = true;
  loading.querySelector('#hint').hidden = true;
  retry.hidden = false;
  status.textContent = String(error);
  if (chooseName) {
    retry.querySelector('button').textContent = 'Enter world';
    character.value = name;
    character.hidden = false;
    character.focus();
    character.select();
  }
}
window.addEventListener('error', event => fail(event.message));
window.addEventListener('unhandledrejection', event => fail(event.reason));
try {
  if (!document.createElement('canvas').getContext('webgl2')) throw Error('WebGL 2 is unavailable in this browser.');
  await Promise.all(['gameplay.ron','prefabs.ron','world.ron'].map(async key => {
    const response = await fetch('/assets/definitions/' + key);
    if (!response.ok) throw Error('Missing ' + key);
    definitions.set(key, await response.text());
  }));
  status.textContent = 'Loading the game…';
  const { default: init } = await import('/game.js');
  await init();
} catch (error) { fail(error); }
