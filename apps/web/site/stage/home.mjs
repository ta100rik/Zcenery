// The home page's stage: loads three.js after the page is shown, then lets the faders, the scene buttons,
// Go and scrolling play it. Without WebGL or JavaScript the still picture stays and the faders stay hidden.
import { GROUPS, LOOKS, cameraAt, nextLook } from './looks.mjs';
import { Stage } from './stage.mjs';

const SWEEP_SECONDS = 5;
const show = document.querySelector('.show');
const chapters = [...show.querySelectorAll('.chapter')];
const faders = Object.fromEntries(GROUPS.map((name) => [name, show.querySelector(`input[data-group="${name}"]`)]));
const sceneButtons = [...show.querySelectorAll('button[data-look]')];

let stage, look, chapter = 0;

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

function setLook(name) {
  look = name;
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

function followScroll() {
  const progress = (window.scrollY - show.offsetTop) / chapters[0].offsetHeight;
  stage.setCamera(cameraAt(progress));
  const nearest = Math.min(chapters.length - 1, Math.max(0, Math.round(progress)));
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
  show.querySelectorAll('.go-key').forEach((key) => key.addEventListener('click', () => play(nextLook(look))));
}

async function start() {
  await loadThree();
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  stage = new Stage(show.querySelector('canvas'), { calm });
  setLook(chapters[0].dataset.start);
  followScroll();
  connectControls();
  addEventListener('scroll', followScroll, { passive: true });
  addEventListener('resize', () => { stage.resize(); followScroll(); });
  new IntersectionObserver(([entry]) => stage.setVisible(entry.isIntersecting)).observe(show);
  show.classList.add('live');
}

start().catch((error) => console.warn('The 3D stage is off, the picture stays:', error.message));
