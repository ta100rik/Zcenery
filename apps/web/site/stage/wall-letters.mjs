// The words on the home page's LED wall, as lamps that are on or off. The wall is seven lamps high for one
// word, like the squares on a GitHub profile. No drawing here (code-wall.mjs draws it).

const LETTERS = {
  O: ['.###.', '#...#', '#...#', '#...#', '#...#', '#...#', '.###.'],
  P: ['####.', '#...#', '#...#', '####.', '#....', '#....', '#....'],
  E: ['#####', '#....', '#....', '####.', '#....', '#....', '#####'],
  N: ['#...#', '##..#', '#.#.#', '#.#.#', '#..##', '#...#', '#...#'],
  C: ['.####', '#....', '#....', '#....', '#....', '#....', '.####'],
  D: ['####.', '#...#', '#...#', '#...#', '#...#', '#...#', '####.'],
};
const LETTER_ROWS = 7;
const MARGIN = 3;   // dark lamps around the words

const wordRows = (word) => Array.from({ length: LETTER_ROWS }, (_, row) => [...word].map((letter) => LETTERS[letter][row]).join('.'));

// The whole wall: `lines` of words, each line a list of words side by side. Answers rows of true (on) and false.
export function wallOf(lines) {
  const blank = (width) => '.'.repeat(width);
  const texts = lines.map((words) => {
    const rows = words.map(wordRows);
    return Array.from({ length: LETTER_ROWS }, (_, row) => rows.map((word) => word[row]).join(blank(3)));
  });
  const width = Math.max(...texts.map((text) => text[0].length));
  const between = [blank(width), blank(width)];
  const middle = texts.flatMap((text, i) => (i ? [...between, ...text] : text));
  const margin = Array(MARGIN).fill(blank(width));
  return [...margin, ...middle, ...margin].map((row) => [...`${blank(MARGIN)}${row}${blank(MARGIN)}`].map((lamp) => lamp === '#'));
}
