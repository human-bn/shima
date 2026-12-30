type Task = () => unknown;

/**
 * The engine reads pasted text, and that takes a moment. Whatever comes after it waits, so that a Return
 * never overtakes the text. Without such text, every task runs at once.
 */
export function inOrder() {
  const waiting: Task[] = [];
  /** A task that fails never holds up the others. */
  const run = async (task: Task) => {
    try {
      await task();
    } catch {}
  };
  let busy = false;
  const work = async (first: Promise<unknown>) => {
    busy = true;
    await run(() => first);
    for (let task = waiting.shift(); task; task = waiting.shift()) await run(task);
    busy = false;
  };
  return (task: Task) => {
    if (busy) {
      waiting.push(task);
      return;
    }
    const done = task();
    if (done instanceof Promise) void work(done);
  };
}
