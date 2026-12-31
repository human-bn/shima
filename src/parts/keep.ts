type Give = () => unknown;

const givers = new Map<string, Give>();
let left: Record<string, unknown> = {};

/**
 * A closed program can renew its page to give memory back, and the new page goes on where the old one
 * stopped. Every part names here what only the page knows, such as the steps of Undo, as plain data.
 */
export function keep(name: string, give: Give) {
  givers.set(name, give);
  return () => {
    if (givers.get(name) === give) givers.delete(name);
  };
}

/** What the old page has left for a part. It is given once. */
export function kept<Content>(name: string): Content | null {
  const content = left[name] as Content | undefined;
  delete left[name];
  return content ?? null;
}

export const handOver = () => JSON.stringify(Object.fromEntries([...givers].map(([name, give]) => [name, give()])));

export function receive(content: string) {
  left = JSON.parse(content);
}

const forgets = new Set<() => void>();
/** Calls this after the user has deleted everything. */
export const whenEmpty = (forget: () => void) => void forgets.add(forget);
export const emptied = () => {
  for (const forget of forgets) forget();
};
