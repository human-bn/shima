const piece = 16 * 1024 * 1024;
const pieces = 8;
const most = 30;
const rest = 60;

let newest = 0;
let last: Promise<void> = Promise.resolve();

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

/**
 * Makes the web part give back the memory of everything that was removed. A page that sleeps never does
 * it by itself. Reserving much memory starts a clean-up, and because nothing is written into the
 * reserved pieces, they cost no real memory. A small clean-up removes only what is young. Therefore one
 * object first outlives a small clean-up, and only a complete one can remove it then.
 */
export async function sweep() {
  last = clean();
  let own: Promise<void>;
  // A newer clean-up takes over, and then this one is finished together with it.
  do {
    own = last;
    await own;
  } while (own !== last);
}

async function clean() {
  const own = ++newest;
  const until = async (gone: () => boolean) => {
    for (let round = 0; round < most && own === newest && !gone(); round++) {
      const held: ArrayBuffer[] = [];
      while (held.length < pieces) held.push(new ArrayBuffer(piece));
      held.length = 0;
      await pause(rest);
    }
  };
  // WebKit keeps a copy of every style that a movement has passed. Another style sheet makes it drop them.
  const sheets = document.adoptedStyleSheets;
  document.adoptedStyleSheets = [...sheets, new CSSStyleSheet()];
  document.body.getBoundingClientRect();
  document.adoptedStyleSheets = sheets;
  let mark: object | null = {};
  const young = new WeakRef({});
  await pause(0);
  await until(() => !young.deref());
  const old = new WeakRef(mark);
  mark = null;
  await pause(0);
  await until(() => !old.deref());
}
