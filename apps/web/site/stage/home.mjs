// The home page's stage: loads three.js after the page is shown, then lets the faders, the scene buttons,
// Go and scrolling play it. Without WebGL or JavaScript the still picture stays and the faders stay hidden.
import { CAMERAS, GROUPS, LOOKS, cameraAt, nextLook, walkAround } from './looks.mjs';
import { onDrag } from './drag.mjs';
import { Photos } from './photos.mjs';

const SWEEP_SECONDS = 5;
const show = document.querySelector('.show');
const chapters = [...show.querySelectorAll('.chapter')];
const faders = Object.fromEntries(GROUPS.map((name) => [name, show.querySelector(`input[data-group="${name}"]`)]));
const sceneButtons = [...show.querySelectorAll('button[data-look]')];

const backstage = document.getElementById('code');
const MOST_AROUND = 0.8;        // radians that a visitor can walk around backstage, to each side
const MOST_UP = 4, MOST_DOWN = -3;   // metres

let stage, look, chapter = 0, chapterHeight = 1;
let walk = { angle: 0, lift: 0 };
let fadersMoved = false;
const photos = new Photos(show);

function loadScript(file) {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = new URL(`../assets/vendor/${file}`, import.meta.url);
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

function paintFader(name) {
  faders[name].style.setProperty('--level', faders[name].value + '%');
}

function setLook(name) {
  look = name;
  fadersMoved = false;
  for (const group of GROUPS) {
    const lamp = LOOKS[name][group];
    stage.setGroup(group, lamp);
    faders[group].value = Math.round(lamp.level * 100);
    faders[group].style.setProperty('--lamp', lamp.color);
    paintFader(group);
  }
  sceneButtons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.look === name)));
}

function play(name) {
  setLook(name);
  stage.sweep(SWEEP_SECONDS);
}

// On slow devices a realistic picture takes over while the stage stands still, if there is one of this moment.
function onDrawn(moving) {
  const asPlanned = !fadersMoved && String(stage.view?.from) === String(CAMERAS[chapter].from);
  if (moving || stage.realistic || !asPlanned) photos.hide();
  else photos.reveal(chapter, look);
}

function followScroll() {
  const progress = window.scrollY / chapterHeight;
  const nearest = Math.min(chapters.length - 1, Math.max(0, Math.round(progress)));
  if (nearest !== chapter) enterChapter(nearest);
  const view = cameraAt(stage.glides ? progress : nearest);
  stage.setCamera(walkAround(view, walk.angle, walk.lift));
}

function enterChapter(number) {
  chapter = number;
  walk = { angle: 0, lift: 0 };
  play(chapters[chapter].dataset.start);
}

const limit = (value, least, most) => Math.min(most, Math.max(least, value));

function lookAround(right, down) {
  if (chapters[chapter] !== backstage) return;
  walk.angle = limit(walk.angle - right * 2, -MOST_AROUND, MOST_AROUND);
  walk.lift = limit(walk.lift + down * 8, MOST_DOWN, MOST_UP);
  followScroll();
}

function connectControls() {
  onDrag(backstage, lookAround);
  for (const group of GROUPS) {
    faders[group].addEventListener('input', () => {
      fadersMoved = true;
      stage.setGroup(group, { level: faders[group].value / 100 });
      paintFader(group);
    });
  }
  sceneButtons.forEach((button) => button.addEventListener('click', () => play(button.dataset.look)));
  show.querySelector('.go-key').addEventListener('click', () => play(nextLook(look)));
}

// Measured once per window size: asking for a height on every scroll makes slow phones stutter.
function fitWindow() {
  chapterHeight = chapters[0].offsetHeight;
  stage.resize();
  followScroll();
}

// The opening movement. A device that doesn't draw steadily yet keeps the picture until the visitor scrolls or plays.
function open(steady) {
  if (stage.gaveUp) return;
  show.classList.add('live');
  if (steady) stage.sweep(SWEEP_SECONDS);
}

async function start() {
  if (navigator.connection?.saveData) return;   // the visitor asked for small pages: the picture is enough
  if (document.readyState !== 'complete') await new Promise((resolve) => { addEventListener('load', resolve, { once: true }); });   // the page itself comes first
  await loadScript('three.min.js');
  await loadScript('GLTFLoader.min.js');
  const { Stage } = await import('./stage.mjs');   // needs three.js
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  stage = new Stage(show.querySelector('canvas'), { calm, onDrawn, onGiveUp: () => show.classList.remove('live') });
  setLook(chapters[0].dataset.start);
  fitWindow();
  connectControls();
  addEventListener('scroll', followScroll, { passive: true });
  addEventListener('resize', fitWindow);
  open(await stage.ready);
  new IntersectionObserver(([entry]) => show.classList.contains('live') && stage.setVisible(entry.isIntersecting)).observe(show);
}

start().catch((error) => console.warn('The 3D stage is off, the picture stays:', error.message));
