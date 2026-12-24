// The home page's stage: loads three.js after the page is shown, then lets the faders, the scene buttons,
// Go and scrolling play it. Without WebGL or JavaScript the still picture stays and the faders stay hidden.
import { GROUPS, LOOKS, cameraAt, nextLook } from './looks.mjs';
import { CodePanel } from './code-panel.mjs';
import { Stage } from './stage.mjs';

const SWEEP_SECONDS = 5;
const show = document.querySelector('.show');
const chapters = [...show.querySelectorAll('.chapter')];
const faders = Object.fromEntries(GROUPS.map((name) => [name, show.querySelector(`input[data-group="${name}"]`)]));
const sceneButtons = [...show.querySelectorAll('button[data-look]')];

const looks = { ...LOOKS, yours: { ...LOOKS.yours } };   // visitors change their own look, not the original

let stage, look, chapter = 0, chapterHeight = 1;

function loadThree() {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = new URL('../assets/vendor/three.min.js', import.meta.url);
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

function paintFader(name) {
  faders[name].style.setProperty('--level', faders[name].value + '%');
}

function setLamps(group) {
  const { color, level, fan = 0 } = looks[look][group];
  stage.setGroup(group, { color, level, fan });
  faders[group].value = Math.round(level * 100);
  faders[group].style.setProperty('--lamp', color);
  paintFader(group);
}

function setLook(name) {
  look = name;
  GROUPS.forEach(setLamps);
  sceneButtons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.look === name)));
}

function play(name) {
  setLook(name);
  stage.sweep(SWEEP_SECONDS);
}

function followScroll() {
  const progress = window.scrollY / chapterHeight;
  const nearest = Math.min(chapters.length - 1, Math.max(0, Math.round(progress)));
  stage.setCamera(cameraAt(stage.glides ? progress : nearest));
  if (nearest === chapter) return;
  chapter = nearest;
  setLook(chapters[chapter].dataset.start);
}

function connectControls() {
  for (const group of GROUPS) {
    faders[group].addEventListener('input', () => {
      stage.setGroup(group, { level: faders[group].value / 100 });
      paintFader(group);
    });
  }
  sceneButtons.forEach((button) => button.addEventListener('click', () => play(button.dataset.look)));
  new CodePanel(show.querySelector('.code-panel'), looks.yours, setLamps);
  show.querySelectorAll('.go-key').forEach((key) => key.addEventListener('click', () => play(nextLook(look))));
}

// Measured once per window size: asking for a height on every scroll makes slow phones stutter.
function fitWindow() {
  chapterHeight = chapters[0].offsetHeight;
  stage.resize();
  followScroll();
}

async function start() {
  if (navigator.connection?.saveData) return;   // the visitor asked for small pages: the picture is enough
  await loadThree();
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  stage = new Stage(show.querySelector('canvas'), { calm, onGiveUp: () => show.classList.remove('live') });
  setLook(chapters[0].dataset.start);
  fitWindow();
  connectControls();
  addEventListener('scroll', followScroll, { passive: true });
  addEventListener('resize', fitWindow);
  show.classList.add('live');
  new IntersectionObserver(([entry]) => show.classList.contains('live') && stage.setVisible(entry.isIntersecting)).observe(show);
}

start().catch((error) => console.warn('The 3D stage is off, the picture stays:', error.message));
