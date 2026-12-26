// Realistic pictures for devices that can only draw the light version of the stage. When nothing moves, the picture
// of the same moment replaces the drawing; as soon as something moves, the drawing is back.
import { NARROW, photoOf } from './looks.mjs';

const FOLDER = new URL('../assets/stage/', import.meta.url).href;
const WIDEST = 2.1;   // width / height of the widest window that the pictures fit

export class Photos {
  // `show` is the part of the page with the stage; its picture stands behind the drawing.
  constructor(show) {
    this.show = show;
    this.wide = show.querySelector('.show-stage img');
    this.narrow = show.querySelector('.show-stage source');
  }

  hide() {
    this.wanted = null;
    this.show.classList.remove('photo');
  }

  // Shows the picture of this scene, if there is one and once it has arrived.
  async reveal(chapter, look) {
    const shape = this.wide.clientWidth / this.wide.clientHeight, narrow = shape < NARROW;
    const file = shape > WIDEST ? null : photoOf(chapter, look, narrow);
    if (!file || file === this.wanted) return;
    this.wanted = file;
    const picture = new Image();
    picture.src = FOLDER + file;
    await picture.decode().catch(() => { this.wanted = null; });
    if (this.wanted !== file) return;
    if (narrow) this.narrow.srcset = picture.src;
    else this.wide.src = picture.src;
    this.show.classList.add('photo');
  }
}
