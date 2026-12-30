export interface Modifiers {
  shiftKey?: boolean;
  metaKey?: boolean;
  ctrlKey?: boolean;
  altKey?: boolean;
  /** The place on the keyboard, such as KeyS. */
  code?: string;
}

/** Sends a key to the part in use, in the order in which a web part does it. */
export function press(key: string, modifiers: Modifiers = {}) {
  const target = document.activeElement;
  const settings = { key, bubbles: true, cancelable: true, ...modifiers };
  const taken = !target?.dispatchEvent(new KeyboardEvent("keydown", settings));
  const letter = key === "Enter" ? "\n" : key;
  if (letter.length === 1 && !taken && !modifiers.metaKey && !modifiers.ctrlKey && !modifiers.altKey) {
    target?.dispatchEvent(new KeyboardEvent("keypress", settings));
    document.execCommand("insertText", false, letter);
  }
  target?.dispatchEvent(new KeyboardEvent("keyup", settings));
}
