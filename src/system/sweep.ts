const piece = 16 * 1024 * 1024;
const pieces = 8;
const least = 3;
const most = 30;
const rest = 60;

let mark: object | null = {};

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

/**
 * Makes the web part give back the memory of everything that was removed. A page that sleeps never does
 * it by itself. Reserving much memory starts a full clean-up, and because nothing is written into the
 * reserved pieces, they cost no real memory. The old mark tells when the clean-up has happened. A small
 * clean-up can already remove a young mark, so a few rounds always run.
 */
export async function sweep() {
  const old = new WeakRef(mark ?? {});
  mark = null;
  for (let round = 0; round < least || (round < most && old.deref()); round++) {
    const held: ArrayBuffer[] = [];
    while (held.length < pieces) held.push(new ArrayBuffer(piece));
    held.length = 0;
    await pause(rest);
  }
  mark = {};
}
