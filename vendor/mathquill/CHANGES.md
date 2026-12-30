# Changes to MathQuill

The source is commit bb9974ab637e1dd57673fe8c96a00c85cfc3da37 of https://github.com/desmosinc/mathquill, version 0.10.1, under the Mozilla Public License 2.0.

- The font Symbola and the folder src/fonts are removed.
- The styles in src/css are translated to mathquill.css with less 4.9.1 and omit-font-face.
- Every font name in mathquill.css is replaced by the variable --formula-font.
- The files are joined and translated by tools/mathquill.mjs instead of the Makefile.
- The lines for old versions of Firefox, Opera and Internet Explorer are removed from mathquill.css.
- In src/commands/math.ts (chToCmd), src/services/latex.ts (the parser of commands) and src/publicapi.ts (cmd), the code asks isMQNodeClass before it uses new, because an arrow function cannot be used with new in modern JavaScript.
- In src/commands/math/commands.ts, the drawings of the root and of the brackets come from Libertinus Serif. A bracket is the sign of the font, and its drawing is only used where it grows with its content.
- In the same file, an open bracket stays open: it is written as \left( … \right., it can be read again, and neither a loss of the focus nor a new reading closes it.
- In the same file, abs( becomes two lines, and ) closes them.
- In src/commands/math/basicSymbols.ts, the letter e carries the class mq-euler, and != becomes ≠.
- In src/services/scrollHoriz.ts, the scrolling to the cursor waits for the next picture.
- In src/services/focusBlur.ts and src/publicapi.ts, a field that is removed stops its blinking cursor and its other timers, and no longer listens to the window.
