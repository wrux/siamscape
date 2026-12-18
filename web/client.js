const canvas = document.querySelector('canvas');
const loading = document.querySelector('#loading');
const status = loading.querySelector('p');
const progress = loading.querySelector('progress');
const retry = loading.querySelector('form');

// Fullscreen the document so the account menu stays above the Bevy canvas.
const screenButton = document.querySelector('#fullscreen');
const screenNotice = document.querySelector('#screen-notice');
const root = document.documentElement;
const inFullscreen = () => Boolean(document.fullscreenElement || document.webkitFullscreenElement);
let noticeTimer;
function syncFullscreen() {
  const active = inFullscreen();
  screenButton.setAttribute('aria-pressed', String(active));
  screenButton.title = active ? 'Exit fullscreen' : 'Enter fullscreen';
  screenButton.setAttribute('aria-label', screenButton.title);
  screenNotice.textContent = '';
  if (!canvas.inert) canvas.focus({preventScroll:true});
}
for (const event of ['fullscreenchange','webkitfullscreenchange']) {
  document.addEventListener(event, syncFullscreen);
}
screenButton.onclick = async () => {
  try {
    if (inFullscreen()) {
      await (document.exitFullscreen || document.webkitExitFullscreen).call(document);
    } else {
      await (root.requestFullscreen || root.webkitRequestFullscreen).call(root);
    }
    syncFullscreen();
  } catch {
    // Embedded browsers can deny fullscreen. Keep the world and connection alive.
    screenNotice.textContent = 'Fullscreen unavailable here. Open the game in a browser tab to try again.';
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => { screenNotice.textContent = ''; }, 5500);
    canvas.focus({preventScroll:true});
  }
};

let failed = false;
let waitingForTicket = false;
let joining = false;
const definitions = new Map();
const params = new URLSearchParams(location.search);
let name, username, inGame;
let world;

retry.onsubmit = event => {
  event.preventDefault();
  location.reload();
};

function leaveWorld() {
  failed = true;
  world?.stop();
  canvas.inert = true;
}

async function connect() {
  if (failed) return;
  let session;
  try {
    const response = await fetch('/api/ticket',{method:'POST',
      headers:{'Content-Type':'application/json'},body:JSON.stringify({name,username}),signal:AbortSignal.timeout(12000)});
    if (response.status===401) { leaveWorld(); (await import('./account.mjs')).leave('/signin'); return; }
    if (response.status===403) return fail('This test login is disabled. Sign out and use a regular account.',true);
    if (response.status===422) return fail((await response.json()).message,true);
    if (!response.ok) throw Error('Account service unavailable');
    session=await response.json();
    waitingForTicket = false;
  } catch {
    if (failed) return;
    waitingForTicket = true;
    if (!loading.hidden) status.textContent = 'Waiting for the account service… Retrying shortly.';
    setTimeout(connect,2000);
    return;
  }
  if (failed) return;
  const url = new URL('/world',location.href);
  url.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
  world.attach(new WebSocket(url), session.local ? {name,account_id:name} : {ticket:session.ticket});
}
window.siamDefinition = key => definitions.get(key);
window.siamBegin = () => {
  if (joining || failed) return;
  joining = true;
  status.textContent = 'Entering the world…';
  connect();
};
window.siamLoading = (loaded,total,waiting) => {
  if (failed || waitingForTicket || total === 0) return;
  progress.max = total;
  progress.value = loaded;
  const message = loaded < total ? 'Preparing the scenery…'
    : waiting ? 'Joining the world…' : 'Lighting the streets…';
  if (status.textContent !== message) status.textContent = message;
};
window.siamLoadError = path => fail('Could not load ' + path);
window.siamChartOpen = open => document.querySelector('#leave').classList.toggle('beside-chart',open);
window.siamReady = () => {
  if (failed) return;
  window.siamBegin();
  loading.hidden = true;
  canvas.inert = false;
  canvas.focus({preventScroll:true});
  inGame(username ? leaveWorld : null);
};
canvas.oncontextmenu = event => event.preventDefault();
canvas.onpointerdown = () => canvas.focus();
function fail(error, chooseName = false) {
  if (failed) return;
  failed = true;
  world?.stop();
  if (!chooseName) console.error(error);
  canvas.inert = true;
  loading.hidden = false;
  loading.classList.remove('gate');
  document.querySelector('#account').hidden=true;
  document.querySelector('#leave').hidden=true;
  loading.classList.add('failed');
  progress.hidden = true;
  loading.querySelector('#hint').hidden = true;
  retry.hidden = false;
  status.textContent = String(error);
  if (chooseName) {
    retry.querySelector('button').textContent = 'Choose character';
  }
}
window.addEventListener('error', event => fail(event.message));
window.addEventListener('unhandledrejection', event => fail(event.reason));
try {
  if (!document.createElement('canvas').getContext('webgl2')) throw Error('WebGL 2 is unavailable in this browser.');
  const access = await import('./account.mjs');
  inGame=access.inGame;
  ({name,username}=await access.chooseCharacter());
  const { worldLink } = await import('./world-link.mjs');
  world = worldLink({
    start: params.get('start'),
    retry: () => setTimeout(connect, 2000),
    reject: reason => fail(reason, true),
  });
  window.siamRead = world.read;
  window.siamSend = world.send;
  // Graphics preferences belong to this browser, independent of character saves.
  window.siamGraphics = () => {
    try {
      const saved = localStorage.getItem('siamscape.graphics');
      if (['0', '1', '2'].includes(saved)) return Number(saved);
    } catch { /* Private browsing can disable storage. */ }
    return window.devicePixelRatio > 1.5 ? 1 : 0;
  };
  window.siamSaveGraphics = mode => {
    try { localStorage.setItem('siamscape.graphics', String(mode)); }
    catch { /* Storage is optional in private browsing. */ }
  };
  window.siamCanvasWidth = () => canvas.clientWidth;
  window.siamCanvasHeight = () => canvas.clientHeight;
  window.siamSceneSize = () => {};
  window.siamRouteStart = window.siamRouteEnd = () => {};
  if (params.get('timings') === '1') {
    const { traceRoutes } = await import('./route-timings.mjs');
    traceRoutes(canvas, world);
  }
  await Promise.all(['gameplay.ron','prefabs.ron','world.ron'].map(async key => {
    const response = await fetch('/assets/definitions/' + key);
    if (!response.ok) throw Error('Missing ' + key);
    definitions.set(key, await response.text());
  }));
  status.textContent = 'Loading the game…';
  const { default: init } = await import('/game.js');
  await init();
} catch (error) { fail(error); }
