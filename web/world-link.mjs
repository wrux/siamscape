// Browser frames can stop while a tab is hidden. Keep ordered state messages
// across frames, but never let commands or old socket callbacks cross a login.
const snapshot = '{"type":"snapshot",';
const deadline = 12000;

export function worldLink({start, retry, reject, clock = globalThis}) {
  const inbox = [];
  let current;
  let joined = false;
  let rejectedRetries = 0;

  function attach(socket, credentials) {
    const connection = { socket, ready: false };
    current = connection;
    let lastFrame = clock.performance.now();
    function retire() {
      if (current !== connection) return;
      current = undefined;
      clock.clearTimeout(connection.timer);
      if (inbox.at(-1) !== '') inbox.push('');
      socket.close();
      retry();
    }
    function check() {
      if (current !== connection) return;
      const remaining = deadline - (clock.performance.now() - lastFrame);
      if (remaining <= 0) retire();
      else connection.timer = clock.setTimeout(check, remaining);
    }
    connection.timer = clock.setTimeout(check, deadline);
    socket.onopen = () => {
      if (current === connection) socket.send(JSON.stringify({type:'join', start, ...credentials}));
    };
    socket.onclose = retire;
    socket.onmessage = ({data}) => {
      if (current !== connection) return;
      if (data.startsWith('{"type":"join_rejected",')) {
        // A previous connection can briefly still own the character. A new
        // ticket is required for every attempt, including a rejected join.
        if (joined && rejectedRetries++ < 3) return retire();
        current = undefined;
        clock.clearTimeout(connection.timer);
        socket.close();
        reject(JSON.parse(data).reason);
        return;
      }
      if (data.startsWith('{"type":"welcome",')) {
        start = null;
        joined = true;
        rejectedRetries = 0;
        connection.welcomed = true;
      }
      if (data.startsWith(snapshot)) {
        lastFrame = clock.performance.now();
        connection.ready = connection.welcomed;
        if (inbox.at(-1)?.startsWith(snapshot)) {
          inbox[inbox.length - 1] = data;
          return;
        }
      }
      if (inbox.length >= 256) {
        inbox.length = 0;
        return retire();
      }
      inbox.push(data);
    };
  }

  return {
    attach,
    read: () => inbox.shift(),
    send(packet) {
      if (!current?.ready || current.socket.readyState !== 1) return false;
      current.socket.send(packet);
      return true;
    },
    stop() {
      const connection = current;
      current = undefined;
      if (connection) {
        clock.clearTimeout(connection.timer);
        connection.socket.close();
      }
    },
  };
}
