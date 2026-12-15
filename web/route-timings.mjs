// Local development display. Only measure pointer-driven routes, never
// collect names, coordinates or packet contents in the timing sample.
export function traceRoutes(canvas, world) {
  const panel = document.createElement('div');
  panel.style.cssText = 'position:fixed;bottom:8px;left:50%;transform:translateX(-50%);pointer-events:none;white-space:pre;background:#19140aec;color:#ffe6af;font:13px/1.5 monospace;padding:5px 12px;z-index:20';
  panel.hidden = true;
  document.body.append(panel);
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
    panel.textContent = [
      'Input to plan ' + ms(start - click) + '    Plan ' + ms(end - start) + ' (' + points + ' points)',
      'Plan to send  ' + ms(sent - end) + '    Input to send ' + ms(sent - click),
      'Input to frame after send ' + ms(frame - click)
    ].join('\n');
  }
}
