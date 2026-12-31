import "./formula.css";
import { render } from "katex";
import "katex/contrib/mhchem";

/** Draws a formula into a part of the page. A mistake in it shows the text as it arrived. */
export function draw(text: string, part: HTMLElement, display: boolean) {
  try {
    render(text, part, { displayMode: display, output: "html", throwOnError: true, trust: false, strict: "ignore", maxSize: 20, maxExpand: 500 });
  } catch {
    part.textContent = text;
  }
}
