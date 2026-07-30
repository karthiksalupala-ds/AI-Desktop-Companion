/**
 * Lightweight canvas chart primitives for the ADK performance panel.
 * No external dependencies.
 */
'use strict';

class LineChart {
  constructor(canvas, opts = {}) {
    this.canvas  = canvas;
    this.ctx     = canvas.getContext('2d');
    this.data    = [];
    this.maxPts  = opts.maxPoints || 60;
    this.color   = opts.color || '#58a6ff';
    this.fill    = opts.fill !== undefined ? opts.fill : true;
    this.minY    = opts.minY !== undefined ? opts.minY : 0;
    this.maxY    = opts.maxY !== undefined ? opts.maxY : 100;
    this.label   = opts.label || '';
    this.unit    = opts.unit  || '';
    this._raf    = null;
    this._dirty  = true;

    // HiDPI
    this._resize();
    this._ro = new ResizeObserver(() => { this._resize(); this._dirty = true; this._draw(); });
    this._ro.observe(canvas);
  }

  push(value) {
    this.data.push(value);
    if (this.data.length > this.maxPts) this.data.shift();
    this._dirty = true;
    this._schedDraw();
  }

  _resize() {
    const dpr = window.devicePixelRatio || 1;
    const rect = this.canvas.getBoundingClientRect();
    this.canvas.width  = rect.width  * dpr;
    this.canvas.height = rect.height * dpr;
    this.ctx.scale(dpr, dpr);
    this._w = rect.width;
    this._h = rect.height;
  }

  _schedDraw() {
    if (!this._raf) this._raf = requestAnimationFrame(() => { this._raf = null; this._draw(); });
  }

  _draw() {
    if (!this._dirty) return;
    this._dirty = false;
    const { ctx, data, _w: W, _h: H } = this;
    ctx.clearRect(0, 0, W, H);

    if (data.length < 2) {
      ctx.fillStyle = '#6e7681';
      ctx.font = '11px JetBrains Mono, monospace';
      ctx.fillText('Waiting for data...', 8, H / 2);
      return;
    }

    const maxVal = Math.max(this.maxY, ...data);
    const minVal = this.minY;
    const range  = maxVal - minVal || 1;

    const toX = (i) => (i / (this.maxPts - 1)) * W;
    const toY = (v) => H - ((v - minVal) / range) * (H - 20) - 4;

    // Grid lines
    ctx.strokeStyle = '#21262d';
    ctx.lineWidth = 1;
    [0.25, 0.5, 0.75].forEach(f => {
      const y = H - f * (H - 20) - 4;
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(W, y); ctx.stroke();
    });

    // Fill
    if (this.fill) {
      const grad = ctx.createLinearGradient(0, 0, 0, H);
      grad.addColorStop(0, this.color + '55');
      grad.addColorStop(1, this.color + '00');
      ctx.beginPath();
      ctx.moveTo(toX(0), H);
      data.forEach((v, i) => ctx.lineTo(toX(i), toY(v)));
      ctx.lineTo(toX(data.length - 1), H);
      ctx.closePath();
      ctx.fillStyle = grad;
      ctx.fill();
    }

    // Line
    ctx.beginPath();
    ctx.strokeStyle = this.color;
    ctx.lineWidth = 2;
    ctx.lineJoin = 'round';
    data.forEach((v, i) => i === 0 ? ctx.moveTo(toX(i), toY(v)) : ctx.lineTo(toX(i), toY(v)));
    ctx.stroke();

    // Latest value dot
    const last = data[data.length - 1];
    ctx.beginPath();
    ctx.arc(toX(data.length - 1), toY(last), 3, 0, Math.PI * 2);
    ctx.fillStyle = this.color;
    ctx.fill();

    // Latest value label
    ctx.fillStyle = this.color;
    ctx.font = '10px JetBrains Mono, monospace';
    ctx.fillText(`${last.toFixed(1)}${this.unit}`, toX(data.length - 1) - 28, toY(last) - 6);
  }

  destroy() {
    this._ro.disconnect();
    if (this._raf) cancelAnimationFrame(this._raf);
  }
}

window.LineChart = LineChart;
