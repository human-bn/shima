/** A prompt that is open, or a field that takes every key. Only one of each can be there. */
interface Layers {
  prompt: { cancel: () => void; confirm: () => void } | null;
  /** Takes a key before everything else, and tells whether it did. */
  capture: ((event: KeyboardEvent) => boolean) | null;
}

export const layers: Layers = { prompt: null, capture: null };
