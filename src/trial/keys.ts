interface Seen {
  /** From the key of the system to the finished page. */
  time: number;
  /** The part of it in the page. */
  own: number;
}

let seen: Seen[] = [];
let late = 0;
let from = { key: 0, page: 0 };

const down = (event: KeyboardEvent) => {
  from = { key: event.timeStamp, page: performance.now() };
};

async function typed() {
  const { key, page } = from;
  for (let turn = 0; turn < 10; turn++) await Promise.resolve();
  const place = document.querySelector(".math");
  place?.getBoundingClientRect();
  const now = performance.now();
  seen.push({ time: now - key, own: now - page });
  const formula = place?.querySelector(".line[data-active=true] .formula")?.textContent;
  setTimeout(() => {
    if (place?.querySelector(".line[data-active=true] .formula")?.textContent !== formula) late++;
  }, 20);
}

/** Notes how long each real key needs until its sign stands on the finished page. */
export function keys(begin: boolean) {
  if (begin) {
    seen = [];
    late = 0;
    window.addEventListener("keydown", down, true);
    window.addEventListener("input", typed);
  } else {
    window.removeEventListener("keydown", down, true);
    window.removeEventListener("input", typed);
  }
  return { seen, late };
}
