export interface Slider {
  low: string;
  high: string;
}

export interface Row {
  id: number;
  text: string;
  slider?: Slider | null;
  fraction?: boolean;
  /** Whether the graph leaves the curve of this row out. */
  hidden?: boolean;
}

export interface Sheet {
  rows: Row[];
  /** The row in use, or null after a click beside the rows. */
  active: number | null;
  past: Step[];
  future: Step[];
  next: number;
}

interface Step {
  rows: Row[];
  active: number | null;
}

export type Action =
  | { do: "load"; rows: Row[] }
  | { do: "type"; id: number; text: string }
  | { do: "paste"; id: number; texts: string[] }
  | { do: "add"; after: number | null }
  | { do: "remove"; id: number }
  | { do: "move"; id: number; to: number }
  | { do: "offer"; id: number; name: string; own: boolean }
  | { do: "slide"; id: number; text: string; begins: boolean }
  | { do: "end"; id: number; edge: keyof Slider; value: string }
  | { do: "fraction"; id: number }
  | { do: "hide"; id: number }
  | { do: "clear" }
  | { do: "undo" }
  | { do: "redo" }
  /** With `here`, the cursor already has its place in the formula. */
  | { do: "enter"; id: number | null; here?: boolean };

export const most = 200;
const steps = 1000;

const empty = (id: number): Row => ({ id, text: "" });

export const start: Sheet = { rows: [empty(1)], active: 1, past: [], future: [], next: 2 };

export const plain = (text: string) => /^-?(\d+\.?\d*|\.\d+)$/.test(text);

/** The number of a row such as k = 2.5, which a slider can move. */
export function numberOf(text: string) {
  const value = text.slice(text.indexOf("=") + 1).trim();
  return text.includes("=") && plain(value) ? Number(value) : null;
}

export const written = (value: number) => String(Number(value.toPrecision(12)));

/** A value beyond one end moves this end, so that the value stands in the middle. */
export function around(slider: Slider, value: number): Slider {
  const [low, high] = [Number(slider.low), Number(slider.high)];
  if (value > high) return { ...slider, high: written(2 * value - low) };
  if (value < low) return { ...slider, low: written(2 * value - high) };
  return slider;
}

/** Whether an end of a slider can have this value. */
export function fits(slider: Slider, edge: keyof Slider, value: string) {
  if (!plain(value)) return false;
  return edge === "low" ? Number(value) < Number(slider.high) : Number(value) > Number(slider.low);
}

const saved = (sheet: Sheet, rows: Row[], active = sheet.active): Sheet => ({
  ...sheet,
  rows,
  active,
  past: [...sheet.past.slice(1 - steps), { rows: sheet.rows, active: sheet.active }],
  future: [],
});

const change = (rows: Row[], id: number, by: Partial<Row>) =>
  rows.map((row) => (row.id === id ? { ...row, ...by } : row));

/** An empty last row disappears when the user leaves it. */
function left(sheet: Sheet, active: number | null): Row[] {
  const last = sheet.rows.at(-1);
  const gone = sheet.rows.length > 1 && last?.text === "" && last.id === sheet.active && active !== last.id;
  return gone ? sheet.rows.slice(0, -1) : sheet.rows;
}

function insert(sheet: Sheet, at: number, texts: string[], then: "last" | "keep", before = sheet.rows): Sheet {
  const room = texts.slice(0, most - before.length);
  if (!room.length && before === sheet.rows) return sheet;
  const added = room.map((text, place) => ({ id: sheet.next + place, text }));
  const last = added.at(-1);
  const next = saved(sheet, before.toSpliced(at, 0, ...added), then === "last" && last ? last.id : sheet.active);
  return { ...next, next: sheet.next + added.length };
}

export function act(sheet: Sheet, action: Action): Sheet {
  const place = "id" in action ? sheet.rows.findIndex(({ id }) => id === action.id) : -1;
  const row = sheet.rows[place];
  switch (action.do) {
    case "load": {
      const rows = action.rows.length ? action.rows : [empty(1)];
      const next = Math.max(...rows.map(({ id }) => id)) + 1;
      return { ...start, rows, next, active: rows.at(-1)?.id ?? null };
    }
    case "type": {
      if (!row || row.text === action.text) return sheet;
      const value = numberOf(action.text);
      const slider = row.slider && value !== null ? around(row.slider, value) : row.slider;
      return saved(sheet, change(sheet.rows, action.id, { text: action.text, ...(slider ? { slider } : {}) }), action.id);
    }
    case "paste": {
      if (!row) return sheet;
      const [first = "", ...others] = action.texts;
      if (row.text) return insert(sheet, place + 1, action.texts, "last");
      return insert(sheet, place + 1, others, "last", change(sheet.rows, action.id, { text: first }));
    }
    case "add": {
      const at = action.after === null ? sheet.rows.length : sheet.rows.findIndex(({ id }) => id === action.after) + 1;
      return insert(sheet, at, [""], "last");
    }
    case "remove": {
      if (!row) return sheet;
      const rows = sheet.rows.filter(({ id }) => id !== action.id);
      if (!rows.length) return { ...saved(sheet, [empty(sheet.next)], sheet.next), next: sheet.next + 1 };
      const active = sheet.active === action.id ? null : sheet.active;
      return saved(sheet, rows, active);
    }
    case "move": {
      if (!row || action.to === place) return sheet;
      return saved(sheet, sheet.rows.toSpliced(place, 1).toSpliced(action.to, 0, row));
    }
    case "offer": {
      if (!row) return sheet;
      const slider = { low: "-10", high: "10" };
      if (action.own) {
        const value = numberOf(row.text) ?? 0;
        return saved(sheet, change(sheet.rows, action.id, { slider: around(slider, value) }));
      }
      const next = insert(sheet, place, [`${action.name}=1`], "keep");
      return next === sheet ? sheet : { ...next, rows: change(next.rows, sheet.next, { slider }) };
    }
    case "slide": {
      if (!row) return sheet;
      const rows = change(sheet.rows, action.id, { text: action.text });
      return action.begins ? saved(sheet, rows) : { ...sheet, rows };
    }
    case "end": {
      if (!row?.slider || !fits(row.slider, action.edge, action.value) || row.slider[action.edge] === action.value) return sheet;
      const ends = { ...row.slider, [action.edge]: written(Number(action.value)) };
      const value = numberOf(row.text);
      return saved(sheet, change(sheet.rows, action.id, { slider: value === null ? ends : around(ends, value) }));
    }
    case "fraction":
      return row ? saved(sheet, change(sheet.rows, action.id, { fraction: !row.fraction })) : sheet;
    case "hide":
      return row ? { ...sheet, rows: change(sheet.rows, action.id, { hidden: !row.hidden }) } : sheet;
    case "clear": {
      if (sheet.rows.every(({ text }) => !text)) return sheet;
      return { ...saved(sheet, [empty(sheet.next)], sheet.next), next: sheet.next + 1 };
    }
    case "undo":
    case "redo": {
      const [from, to] = action.do === "undo" ? [sheet.past, sheet.future] : [sheet.future, sheet.past];
      const step = from.at(-1);
      if (!step) return sheet;
      const [rest, other] = [from.slice(0, -1), [...to, { rows: sheet.rows, active: sheet.active }]];
      const both = action.do === "undo" ? { past: rest, future: other } : { past: other, future: rest };
      return { ...sheet, ...step, ...both };
    }
    case "enter":
      return action.id === sheet.active ? sheet : { ...sheet, rows: left(sheet, action.id), active: action.id };
  }
}

/** The step of a slider: the smallest of 1, 2 and 5 with a power of ten that one unit of the screen can reach. */
export function stepOf(slider: Slider, width: number) {
  const part = (Number(slider.high) - Number(slider.low)) / width;
  const power = 10 ** Math.floor(Math.log10(part));
  return [1, 2, 5, 10].map((factor) => factor * power).find((step) => step >= part * (1 - 1e-9)) ?? 10 * power;
}

export function slid(slider: Slider, share: number, width: number) {
  const [low, high] = [Number(slider.low), Number(slider.high)];
  const step = stepOf(slider, width);
  const value = Math.round((low + share * (high - low)) / step) * step;
  return written(Math.min(high, Math.max(low, value)));
}

/** The steps of Undo share almost all of their rows, so each row is written only once. */
export interface Packed {
  rows: Row[];
  /** The numbers of the rows in every state, with the row in use: the past, the present and the future. */
  states: [number[], number | null][];
  past: number;
  next: number;
}

export function pack({ rows, active, past, future, next }: Sheet): Packed {
  const all = new Map<Row, number>();
  const numberOf = (row: Row) => {
    if (!all.has(row)) all.set(row, all.size);
    return all.get(row) as number;
  };
  const states = [...past, { rows, active }, ...future].map((step): [number[], number | null] => [step.rows.map(numberOf), step.active]);
  return { rows: [...all.keys()], states, past: past.length, next };
}

export function unpack({ rows, states, past, next }: Packed): Sheet {
  const steps = states.map(([numbers, active]): Step => ({ rows: numbers.map((number) => rows[number] as Row), active }));
  return { ...(steps[past] as Step), past: steps.slice(0, past), future: steps.slice(past + 1), next };
}
