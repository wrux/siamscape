import { accountQueue } from './ticket-response.mjs';
import { createServer, request as forward } from 'node:http';
import { connect } from 'node:net';
import { serveAsset } from './asset-response.mjs';
import { access, constants, mkdir, open } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { spawn, execFileSync } from 'node:child_process';
import { extname, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { WebSocketServer, WebSocket } from 'ws';

process.chdir(fileURLToPath(new URL('..', import.meta.url)));
const port = Number(process.env.SIAMSCAPE_WEB_PORT || 4173);
const gamePort = Number(process.env.SIAMSCAPE_GAME_PORT || 7788);
const apiPort = Number(process.env.SIAMSCAPE_API_PORT || port + 1000);
// The TanStack Start website. The gateway proxies every path it doesn't own to it.
const sitePort = Number(process.env.SIAMSCAPE_SITE_PORT || port + 2000);
const external = Boolean(process.env.SIAMSCAPE_EXTERNAL_SERVER);
const db = resolve(process.env.SIAMSCAPE_ACCOUNTS_DB || 'data/world.sqlite');
// One Laravel Rust backend serves the account API on apiPort and the world on gamePort.
const backend = resolve('target/debug/siamscape-backend');
const env = { ...process.env, SIAMSCAPE_ACCOUNTS_DB:db,
  SIAMSCAPE_TEST_ACCOUNT:process.env.SIAMSCAPE_TEST_ACCOUNT ?? (external?'false':'true'),
  SERVER_HOST:'127.0.0.1', SERVER_PORT:String(apiPort), SIAMSCAPE_BIND:`127.0.0.1:${gamePort}` };
if (!external) {
  await mkdir(resolve(db,'..'), {recursive:true});
  await (await open(db,'a',0o600)).close();
  execFileSync(backend,['migrate','--force'],{stdio:'inherit',env,cwd:'backend'});
}

const enqueueAccount = accountQueue();

async function accountRequest(req,res,path) {
  if (req.method !== 'POST' || req.headers.origin !== 'http://' + req.headers.host ||
      req.headers['content-type'] !== 'application/json') return res.writeHead(403).end();
  let body = '';
  req.setEncoding('utf8');
  for await (const chunk of req) {
    body += chunk;
    if (body.length > 2048) return res.writeHead(413).end();
  }
  return enqueueAccount(res, () => fetch(`http://127.0.0.1:${apiPort}${path}`, {
    method:'POST',headers:{'content-type':'application/json',accept:'application/json',
      'x-siam-gateway':'1',cookie:req.headers.cookie || ''},body,signal:AbortSignal.timeout(4000)
  }));
}
const hosts = new Set([`127.0.0.1:${port}`, `localhost:${port}`]);
const types = {
  '.html':'text/html; charset=utf-8', '.js':'text/javascript', '.mjs':'text/javascript', '.wasm':'application/wasm',
  '.ron':'text/plain', '.glb':'model/gltf-binary', '.png':'image/png', '.ttf':'font/ttf'
};
const assets = resolve('assets');
const pages = new Map([
  ['/account.mjs','web/account.mjs'],
  ['/route-timings.mjs', 'web/route-timings.mjs'],
  ['/world-link.mjs', 'web/world-link.mjs'],
  ['/game', 'web/index.html'], ['/client.js', 'web/client.js'],
  ['/game.js', 'target/browser/game.js'], ['/game_bg.wasm', 'target/browser/game_bg.wasm']
]);
const server = createServer(async (req, res) => {
  if (!hosts.has(req.headers.host)) return res.writeHead(403).end();
  try {
    const path = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
    if (/^\/api\/(session|demo|login|register|logout|password|recover|ticket|hiscores|characters)$/.test(path)) return await accountRequest(req,res,path);
    // Older links such as /?start=pak_nam open the game directly.
    const search = new URL(req.url, 'http://localhost').search;
    if (path === '/' && /[?&](start|name|timings)=/.test(search)) return res.writeHead(302,{location:'/game'+search}).end();
    let file = pages.get(path);
    if (!file && path.startsWith('/assets/')) {
      file = resolve('.' + path);
      if (!file.startsWith(assets + sep)) throw Error();
    }
    if (!file) return proxySite(req,res);
    await serveAsset(req,res,file,types[extname(file)] || 'application/octet-stream');
  } catch {
    if (res.destroyed || res.writableEnded) return;
    if (res.headersSent) res.destroy();
    else res.writeHead(404).end();
  }
});

function proxySite(req,res) {
  const upstream = forward({host:'127.0.0.1', port:sitePort, method:req.method, path:req.url, headers:req.headers}, reply => {
    res.writeHead(reply.statusCode, reply.headers);
    reply.pipe(res);
  });
  upstream.on('error', () => {
    if (res.headersSent) return res.destroy();
    res.writeHead(503,{'Content-Type':'text/plain; charset=utf-8'}).end('The website is starting. Refresh in a moment.');
  });
  req.pipe(upstream);
}

const bridge = new WebSocketServer({ server, path: '/world', maxPayload: 4096,
  verifyClient: ({ origin, req }) => hosts.has(req.headers.host) && origin === 'http://' + req.headers.host
});
// Release the character even when a lost network never delivers a close event.
// WebSocket pongs are handled by the browser even when rendering is suspended.
const waitingForPong = new WeakSet();
const heartbeat = setInterval(() => {
  for (const socket of bridge.clients) {
    if (socket.readyState !== WebSocket.OPEN) continue;
    if (waitingForPong.has(socket)) socket.terminate();
    else {
      waitingForPong.add(socket);
      socket.ping();
    }
  }
}, 6000);
heartbeat.unref();
bridge.on('close', () => clearInterval(heartbeat));
bridge.on('connection', socket => {
  socket.on('pong', () => waitingForPong.delete(socket));
  const tcp = connect(gamePort, '127.0.0.1');
  tcp.setNoDelay(true);
  createInterface({ input:tcp }).on('error', () => socket.close()).on('line', packet => {
    if (socket.bufferedAmount > 1024 * 1024) socket.terminate();
    else if (socket.readyState === WebSocket.OPEN) socket.send(packet);
  });
  socket.on('message', data => {
    if (tcp.writableLength > 65536 || data.includes(10)) return socket.terminate();
    tcp.write(data.toString() + '\n');
  });
  tcp.on('error', () => socket.close()).on('close', () => socket.close());
  socket.on('error', () => tcp.destroy()).on('close', () => tcp.destroy());
});

const children = new Set();
let stopping = false;
let exitCode = 0;
function shutdown(code,signal='SIGTERM') {
  if (code) exitCode = code;
  if (!stopping) {
    stopping = true;
    server.close();
    clearInterval(heartbeat);
    // Keep the gateway alive until the backend has flushed the world's final saves.
    // An external backend is owned by another process and receives no signal.
    for (const child of children) child.kill(signal);
  }
  if (!children.size) process.exit(exitCode);
}
let world;
function launch(command,args,settings,managed=false,cwd='backend') {
  const child=spawn(command,args,{stdio:managed?['pipe','inherit','inherit']:'inherit',env:settings,cwd});
  children.add(child);
  child.on('error',error=>console.error(command,error.message));
  child.on('close',(code,signal) => {
    children.delete(child);
    // Only the backend's world can confirm that all saves finished. Never relaunch
    // after a crash, a failed shutdown or an explicit gateway stop.
    if (managed && code===75) {
      if (!stopping) return startWorld();
      return shutdown(0);
    }
    const interrupted = signal === 'SIGTERM' || signal === 'SIGINT';
    shutdown(code ?? (interrupted ? 0 : 1));
  });
  return child;
}
function startWorld() {
  world=launch(backend,[],{...env,SIAMSCAPE_PREVIEW_CONTROL:'true'},true);
  world.stdin.on('error',error=>{ if (!stopping) console.error('World control pipe:',error.message); });
}
// The website is optional: if it fails, the gateway keeps the game and account API running.
// Isolated test gateways start their own copy beside a running preview, hence --bypass-lock.
function startSite() {
  const site=spawn('npm',['run','dev','--','--host','127.0.0.1','--port',String(sitePort),'--strictPort','--bypass-lock'],
    {stdio:'inherit',cwd:'site',env:{...env,SIAMSCAPE_SITE_PORT:String(sitePort)}});
  children.add(site);
  site.on('error',error=>console.error('Website',error.message));
  site.on('close',code=>{
    children.delete(site);
    if (stopping) { if (!children.size) process.exit(exitCode); return; }
    console.error(`Website stopped (exit ${code}). The game is still at http://127.0.0.1:${port}/game`);
  });
}
let checking=false;
async function restartWorld() {
  if (checking || stopping || !world) return;
  checking=true;
  const current=world;
  try {
    await access(backend,constants.X_OK);
    execFileSync('target/debug/validate-content',[],{stdio:'inherit',env});
    if (!stopping && current===world && current.stdin.writable) current.stdin.write('restart\n');
  } catch (error) {
    console.error('Restart cancelled. Check the world build and definitions.',error.message);
  } finally {
    checking=false;
  }
}
process.on('exit', () => { for (const child of children) child.kill(); });
for (const signal of ['SIGINT','SIGTERM']) process.on(signal, () => shutdown(0,signal));
server.listen(port, '127.0.0.1', () => {
  startSite();
  if (!external) {
    startWorld();
    process.on('SIGUSR2',restartWorld);
    if (process.stdin.isTTY) {
      console.log('Type restart and press Enter to reload the Rust backend and world.');
      createInterface({input:process.stdin,terminal:false}).on('line',line=>{
        if (line.trim()==='restart') restartWorld();
      });
    }
  }
  console.log(`Website at http://127.0.0.1:${port}/ · Game at http://127.0.0.1:${port}/game`);
});
