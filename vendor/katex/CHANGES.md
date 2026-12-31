# Changes to the style of KaTeX 0.19.1

- Only the thirteen fonts that formulas in answers can need are here, and only as woff2.
- The letters of formulas come from the math font of the program (src/apps/juno/formula.css). KaTeX_Main stays as the reserve for signs that this font does not have.

- The rule for the high contrast of Internet Explorer is gone, because no web part of the program knows it.

The other rules are unchanged. The code of KaTeX comes from its package.
