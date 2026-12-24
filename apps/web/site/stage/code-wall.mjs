// The LED wall above the GitHub button: it lights up when you reach it, follows the mouse or finger, and a
// click sends a ring of light over it. It draws only while a lamp changes, and only the lamps that do.
import { wallOf } from './wall-letters.mjs';

const COLORS = [[255, 178, 36], [255, 61, 129], [56, 212, 242]];   // left to right
const OFF = [24, 31, 46];
const NARROW = 700;             // pixels; narrower walls get the words under each other
const WAVE_COLUMNS_PER_SECOND = 45;
const RING_LAMPS_PER_SECOND = 34;
const RING_SECONDS = 1.8;
const TORCH_REACH = 3.6;        // lamps around the mouse that light up
const FADE_PER_SECOND = 2.6;
const DARK = 0.01;

const mix = (a, b, t) => a.map((value, i) => value + (b[i] - value) * t);

function colorAt(share) {
  const place = share * (COLORS.length - 1);
  const left = Math.min(COLORS.length - 2, Math.floor(place));
  return mix(COLORS[left], COLORS[left + 1], place - left);
}

class CodeWall {
  constructor(canvas, calm) {
    this.canvas = canvas;
    this.pen = canvas.getContext('2d');
    this.calm = calm;             // the visitor asked for less motion: no wave and no rings
    this.wave = calm ? Infinity : 0;
    this.rings = [];
    this.fit();
  }

  fit() {
    const width = this.canvas.clientWidth;
    if (!width || width === this.width) return;
    this.width = width;
    const letters = wallOf(width < NARROW ? [['OPEN'], ['CODE']] : [['OPEN', 'CODE']]);
    const columns = letters[0].length;
    this.pitch = width / columns;
    const sharpness = Math.min(2, devicePixelRatio);
    this.canvas.style.height = `${this.pitch * letters.length}px`;
    this.canvas.width = Math.round(width * sharpness);
    this.canvas.height = Math.round(this.pitch * letters.length * sharpness);
    this.pen.setTransform(sharpness, 0, 0, sharpness, 0, 0);
    this.lamps = letters.flatMap((row, y) => row.map((on, x) => ({ x, y, on, color: colorAt(x / columns), extra: 0, shown: null })));
    this.wake();
  }

  lampUnder(event) {
    return { x: event.offsetX / this.pitch - 0.5, y: event.offsetY / this.pitch - 0.5 };
  }

  shineAt({ x, y }) {
    for (const lamp of this.lamps) {
      const near = 1 - Math.hypot(lamp.x - x, lamp.y - y) / TORCH_REACH;
      if (near > lamp.extra) lamp.extra = near;
    }
    this.wake();
  }

  ringFrom(place) {
    if (this.calm) return;
    this.rings.push({ ...place, age: 0 });
    this.wake();
  }

  wake() {
    this.frame ||= requestAnimationFrame((time) => this.tick(time));
  }

  tick(time) {
    this.frame = 0;
    const seconds = Math.min(0.05, (time - (this.last ?? time)) / 1000);
    this.wave += seconds * WAVE_COLUMNS_PER_SECOND;
    this.rings.forEach((ring) => { ring.age += seconds; });
    this.rings = this.rings.filter((ring) => ring.age < RING_SECONDS);
    let busy = this.rings.length > 0 || this.wave < this.width / this.pitch + 6;
    for (const lamp of this.lamps) {
      lamp.extra = Math.max(0, lamp.extra - seconds * FADE_PER_SECOND);
      this.rings.forEach((ring) => this.hit(lamp, ring));
      this.draw(lamp);
      busy ||= lamp.extra > DARK;
    }
    this.last = busy ? time : undefined;
    if (busy) this.wake();
  }

  hit(lamp, ring) {
    const distance = Math.abs(Math.hypot(lamp.x - ring.x, lamp.y - ring.y) - ring.age * RING_LAMPS_PER_SECOND);
    const strength = (1 - distance / 1.8) * (1 - ring.age / RING_SECONDS);
    if (strength > lamp.extra) lamp.extra = strength;
  }

  draw(lamp) {
    const behindWave = this.wave - lamp.x;
    const flash = Math.max(0, 1 - Math.abs(behindWave - 2) / 3) * 0.8;   // the front of the wave
    const lit = lamp.on && behindWave > 0 ? 1 : 0;
    const base = mix(OFF, lamp.color, Math.min(1, Math.max(lit, flash * 0.6, lamp.extra * 0.9)));
    const color = mix(base, [255, 255, 255], Math.max(lit * lamp.extra * 0.75, lit * flash)).map(Math.round).join();
    if (color === lamp.shown) return;
    lamp.shown = color;
    const gap = Math.max(1, this.pitch * 0.14);
    const size = this.pitch - gap;
    this.pen.fillStyle = `rgb(${color})`;
    this.pen.fillRect(lamp.x * this.pitch + gap / 2, lamp.y * this.pitch + gap / 2, size, size);
  }
}

function start(canvas) {
  const wall = new CodeWall(canvas, matchMedia('(prefers-reduced-motion: reduce)').matches);
  canvas.addEventListener('pointermove', (event) => wall.shineAt(wall.lampUnder(event)));
  canvas.addEventListener('pointerdown', (event) => wall.ringFrom(wall.lampUnder(event)));
  addEventListener('resize', () => wall.fit());
}

// The wave starts when the wall comes into view, so nobody misses it.
const canvas = document.querySelector('.code-wall');
new IntersectionObserver((entries, observer) => {
  if (!entries.some((entry) => entry.isIntersecting)) return;
  observer.disconnect();
  start(canvas);
}, { threshold: 0.35 }).observe(canvas);
