let last = 0;
let longest = 0;
let count = 0;
let timer = 0;

export async function ticks(begin: boolean) {
  if (begin) {
    last = performance.now();
    longest = 0;
    count = 0;
    timer = window.setInterval(() => {
      longest = Math.max(longest, performance.now() - last);
      last = performance.now();
      count += 1;
    }, 50);
  } else window.clearInterval(timer);
  return { longest, count };
}
