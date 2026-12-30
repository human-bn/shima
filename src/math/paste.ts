const blocks = "p, div, li, tr, br, h1, h2, h3, h4, h5, h6, dt, dd, table, ul, ol";
const written = "span.f, .katex, mjx-container, .MathJax, .mwe-math-element, math, sup, sub";

const children = (part: Element) => [...part.children].map(latex);
const group = (text = "") => `{${text}}`;

/** Letters of formulas such as 𝑥 are their own signs. They become the usual ones. */
const usual = (text: string) =>
  [...text].map((sign) => (sign >= "\u{1D400}" && sign <= "\u{1D7FF}" ? sign.normalize("NFKC") : sign)).join("");

const both = (part: Element, low: number | null, high: number | null) => {
  const inside = children(part);
  const below = low === null ? "" : `_${group(inside[low])}`;
  const above = high === null ? "" : `^${group(inside[high])}`;
  return `${inside[0] ?? ""}${below}${above}`;
};

/** Reads MathML, the form in which most pages hold their formulas. */
function latex(part: Element): string {
  const inside = () => children(part).join("");
  switch (part.localName) {
    case "mfrac":
      return `\\frac${children(part).map(group).join("")}`;
    case "msqrt":
      return `\\sqrt${group(inside())}`;
    case "mroot":
      return `\\sqrt[${children(part)[1] ?? ""}]${group(children(part)[0])}`;
    case "msup":
    case "mover":
      return both(part, null, 1);
    case "msub":
    case "munder":
      return both(part, 1, null);
    case "msubsup":
    case "munderover":
      return both(part, 1, 2);
    case "mfenced":
      return `${part.getAttribute("open") ?? "("}${children(part).join(",")}${part.getAttribute("close") ?? ")"}`;
    case "mtr":
      return `${inside()}\n`;
    case "semantics":
      return part.firstElementChild ? latex(part.firstElementChild) : "";
    case "mi":
    case "mn":
    case "mo":
    case "mtext":
      return ` ${usual(part.textContent ?? "").trim()} `;
    case "annotation":
    case "annotation-xml":
    case "mspace":
      return "";
    default:
      return inside();
  }
}

function formulaOf(part: Element) {
  const math = part.matches("math") ? part : part.querySelector("math");
  const own = math?.querySelector('annotation[encoding="application/x-tex"]')?.textContent ?? math?.getAttribute("alttext");
  if (own && !math?.querySelector("mtr")) return own.replaceAll(/%\s*\n/g, "").replaceAll(/\s+/g, " ");
  return math ? latex(math) : (part.querySelector("img[alt]")?.getAttribute("alt") ?? usual(part.textContent ?? ""));
}

/** The text of a copied part of a page with its formulas, or null if the page tells nothing more than its text. */
export function fromPage(html: string): string | null {
  const page = new DOMParser().parseFromString(html, "text/html");
  if (!page.querySelector(written)) return null;
  const formulas = new Set<Node>();
  const kept = (text: string) => {
    const node = page.createTextNode(text);
    formulas.add(node);
    return node;
  };
  for (const part of page.querySelectorAll(".katex, mjx-container, .MathJax, .mwe-math-element, math")) {
    if (page.contains(part)) part.replaceWith(kept(` ${formulaOf(part)} `));
  }
  for (const part of page.querySelectorAll("span.f:has(> u + em)")) {
    const [above, below] = [part.querySelector("u"), part.querySelector("em")];
    above?.replaceWith("(", ...above.childNodes, ")/");
    below?.replaceWith("(", ...below.childNodes, ")");
  }
  for (const part of page.querySelectorAll("sup, sub")) {
    const text = part.textContent?.trim();
    part.replaceWith(text ? `${part.localName === "sup" ? "^" : "_"}${group(text)}` : "");
  }
  for (const part of page.querySelectorAll("script, style")) part.remove();
  const text = page.createTreeWalker(page.body, NodeFilter.SHOW_TEXT);
  while (text.nextNode()) {
    const { currentNode: node } = text;
    if (!formulas.has(node)) node.nodeValue = (node.nodeValue ?? "").replaceAll(/\s+/g, " ");
  }
  for (const part of page.querySelectorAll(blocks)) part.after("\n");
  return usual(page.body.textContent ?? "");
}
