// The piece of code on the home page that visitors can change. It is written out from the look it belongs to
// in looks.mjs, so what you read is what lights the stage. A click on a value picks the next one.
import { COLORS } from './looks.mjs';

const LEVELS = [0, 0.3, 0.6, 1];
const FANS = [-1, -0.5, 0, 0.5, 1];   // how far the beams spread

const nameOf = (color) => Object.keys(COLORS).find((name) => COLORS[name] === color);
const inCode = (number) => (Number.isInteger(number) ? number.toFixed(1) : String(number));

// The value after `now`: the next higher number, and from the highest back to the lowest.
export const nextNumber = (choices, now) => choices.find((choice) => choice > now) ?? choices[0];

export function nextColor(now) {
  const all = Object.values(COLORS);
  return all[(all.indexOf(now) + 1) % all.length];
}

const CHANGES = {
  color: (lamp) => ({ ...lamp, color: nextColor(lamp.color) }),
  level: (lamp) => ({ ...lamp, level: nextNumber(LEVELS, lamp.level) }),
  fan: (lamp) => ({ ...lamp, fan: nextNumber(FANS, lamp.fan) }),
};

export class CodePanel {
  // `look` is changed in place; `onChange` hears which group changed.
  constructor(element, look, onChange) {
    this.element = element;
    this.look = look;
    this.onChange = onChange;
    this.write();
  }

  write() {
    const lines = Object.keys(this.look).map((group) => this.lineFor(group));
    this.element.replaceChildren(this.text(`// ${this.element.dataset.hint}\n`, 'hint'), 'yours: {\n', ...lines.flat(), '}');
  }

  lineFor(group) {
    const { fan } = this.look[group];
    const values = [this.button(group, 'color'), ', ', this.button(group, 'level')];
    if (fan !== undefined) values.push(', ', this.button(group, 'fan'));
    return [`  ${group}: `.padEnd(9), 'lamp(', ...values, '),\n'];
  }

  text(content, className) {
    const span = document.createElement('span');
    span.className = className;
    span.textContent = content;
    return span;
  }

  button(group, part) {
    const button = document.createElement('button');
    button.type = 'button';
    this.label(button, group, part);
    button.addEventListener('click', () => {
      this.look[group] = CHANGES[part](this.look[group]);
      this.label(button, group, part);
      this.onChange(group);
    });
    return button;
  }

  label(button, group, part) {
    const value = this.look[group][part];
    button.textContent = part === 'color' ? nameOf(value) : inCode(value);
    button.setAttribute('aria-label', `${group} ${part} ${button.textContent}`);
    if (part === 'color') button.style.setProperty('--lamp', value);
  }
}
