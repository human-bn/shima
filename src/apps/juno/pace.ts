/** The usual time from one word to the next. */
const WORD = 32;
/** However many words wait, they stand there after this time. */
const LONGEST = 1000;

/** Lets the words of an answer appear one by one, although they arrive in blocks. */
export class Pace {
  /** How much of the text stands there, in signs. */
  shown = 0;
  private due = 0;
  /** The most words that have waited since the last pause. They set the speed. */
  private most = 0;

  /** Moves on to this moment and tells whether anything still waits. */
  step(text: string, now: number): boolean {
    if (this.shown >= text.length) {
      this.due = Math.max(this.due, now);
      this.most = 0;
      return false;
    }
    const waiting = text.slice(this.shown).match(/\s*\S+/g) ?? [];
    this.most = Math.max(this.most, waiting.length);
    const each = Math.min(WORD, LONGEST / Math.max(1, this.most));
    if (now - this.due > LONGEST) this.due = now - each;
    for (const word of waiting) {
      if (this.due + each > now) return true;
      this.due += each;
      this.shown += word.length;
    }
    this.shown = text.length;
    return false;
  }

  /** Nobody looks, so nothing has to appear slowly. */
  skip(text: string) {
    this.shown = text.length;
  }
}
