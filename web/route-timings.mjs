// Local development display. Only elapsed times and counts enter the samples.
export function traceRoutes(canvas, world) {
  const panel = document.createElement('div');
  panel.style.cssText = 'position:fixed;bottom:8px;left:50%;transform:translateX(-50%);pointer-events:none;white-space:pre;background:#19140aec;color:#ffe6af;font:13px/1.5 monospace;padding:5px 12px;z-index:20';
  panel.hidden = true;
  document.body.append(panel);
  const frames = document.createElement('div');
  const route = document.createElement('div');
  panel.append(frames, route);
  // Bevy drains its inbound queue once per Update. Count the final empty
  // read, not the number of packets or browser animation callbacks.
  let scene = '';
  let last, elapsed = 0;
  const intervals = [];
  window.siamSceneSize = (width, height) => {
    scene = width + ' x ' + height;
    // A resize or new preset starts a separate timing sample.
    last = undefined;
    elapsed = 0;
    intervals.length = 0;
    frames.textContent = '';
  };
  window.siamRead = () => {
    const packet = world.read();
    if (packet === undefined) {
      const now = performance.now();
      if (!canvas.inert && last !== undefined && now - last < 1000) {
        intervals.push(now - last);
        elapsed += now - last;
        if (elapsed >= 2000) {
          intervals.sort((a,b) => a - b);
          const p95 = intervals[Math.ceil(intervals.length * 0.95) - 1];
          frames.textContent = (1000 * intervals.length / elapsed).toFixed(1) +
            ' updates/s    p95 ' + p95.toFixed(1) + ' ms    World ' + scene + '    HUD ' + canvas.width + ' x ' + canvas.height;
          panel.hidden = false;
          intervals.length = 0;
          elapsed = 0;
        }
      } else {
        intervals.length = 0;
        elapsed = 0;
      }
      last = now;
    }
    return packet;
  };
  let click, sample;
  canvas.addEventListener('pointerdown', () => { click = performance.now(); });
  window.siamRouteStart = () => {
    const start = performance.now();
    if (click === undefined || start - click > 10000) return;
    sample = { click, start };
    click = undefined;
  };
  window.siamRouteEnd = points => {
    if (!sample || sample.end !== undefined) return;
    sample.end = performance.now();
    sample.points = points;
    display(sample);
  };
  window.siamSend = packet => {
    if (!world.send(packet) || !sample || sample.sent !== undefined ||
        !packet.startsWith('{"type":"move_to",')) return;
    const current = sample;
    current.sent = performance.now();
    display(current);
    requestAnimationFrame(() => {
      if (current !== sample) return;
      current.frame = performance.now();
      display(current);
    });
  };
  function display({click, start, end, points, sent, frame}) {
    const ms = value => Number.isFinite(value) ? value.toFixed(1) + ' ms' : '…';
    panel.hidden = false;
    route.textContent = [
      'Input to plan ' + ms(start - click) + '    Plan ' + ms(end - start) + ' (' + points + ' points)',
      'Plan to send  ' + ms(sent - end) + '    Input to send ' + ms(sent - click),
      'Input to frame after send ' + ms(frame - click)
    ].join('\n');
  }
}
