const canvas = document.querySelector('canvas');
const loading = document.querySelector('#loading');
const status = loading.querySelector('p');
const definitions = new Map();
const inbox = [];
let socket;
const params = new URLSearchParams(location.search);
const name = params.get('name') || 'Wayfarer';

async function connect() {
  let session;
  try {
    const issue = () => fetch('/api/ticket',{method:'POST',
      headers:{'Content-Type':'application/json'},body:JSON.stringify({name})});
    // Serialize first-time visits so two tabs share the same browser identity.
    const response = navigator.locks ? await navigator.locks.request('siam-guest', issue) : await issue();
    if (response.status===422) return fail('Choose a name with up to 24 letters, numbers, spaces, underscores or hyphens.');
    if (!response.ok) throw Error('Account service unavailable');
    session=await response.json();
  } catch {
    setTimeout(connect,2000);
    return;
  }
  let rejected=false;
  socket = new WebSocket('ws://' + location.host + '/world');
  socket.onopen = () => socket.send(JSON.stringify({type:'join',start:params.get('start'),
    ...(session.local ? {name,account_id:name} : {ticket:session.ticket})}));
  socket.onclose = () => {
    if (rejected) return;
    inbox.push('');
    setTimeout(connect, 2000);
  };
  socket.onmessage = ({data}) => {
    if (data.startsWith('{"type":"join_rejected",')) {
      rejected=true;
      fail(JSON.parse(data).reason);
      return;
    }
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
  if (socket.readyState === WebSocket.OPEN) socket.send(packet);
};
window.siamReady = () => {
  loading.hidden = true;
  loading.style.display = 'none';
  canvas.focus();
  connect();
};
canvas.oncontextmenu = event => event.preventDefault();
canvas.onpointerdown = () => canvas.focus();
function fail(error) {
  console.error(error);
  loading.hidden = false;
  loading.style.display = 'grid';
  status.textContent = String(error);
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
  status.textContent = 'Starting Bevy…';
  const { default: init } = await import('/game.js');
  await init();
} catch (error) { fail(error); }
