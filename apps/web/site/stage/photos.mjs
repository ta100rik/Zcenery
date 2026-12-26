// Realistic pictures for devices that can only draw the light version of the stage. When nothing moves, the picture
// of the same moment replaces the drawing; as soon as something moves, the drawing is back.
import { photoOf } from './looks.mjs';

const FOLDER = new URL('../assets/stage/', import.meta.url).href;
const WIDEST = 2.1, NARROWEST = 0.9;   // width / height of the windows that the pictures fit

export class Photos {
  // `show` is the part of the page with the stage; its picture stands behind the drawing.
  constructor(show) {
    this.show = show;
    this.image = show.querySelector('.show-stage img');
  }

  hide() {
    this.wanted = null;
    this.show.classList.remove('photo');
  }

  // Shows the picture of this scene, if there is one and once it has arrived.
  async reveal(chapter, look) {
    const shape = innerWidth / innerHeight;
    const file = shape < NARROWEST || shape > WIDEST ? null : photoOf(chapter, look);
    if (!file || file === this.wanted) return;
    this.wanted = file;
    const picture = new Image();
    picture.src = FOLDER + file;
    await picture.decode().catch(() => { this.wanted = null; });
    if (this.wanted !== file) return;
    this.image.src = picture.src;
    this.show.classList.add('photo');
  }
}
