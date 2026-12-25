You build [App name], a menu bar and tray program for macOS and Windows. The plan in docs/plan and the boards in design decide everything. You decide only how the code is written.

Priorities, in this order: speed, safety and functionality, design. One exception: in Math, a correct answer comes before a fast one. Most users have slow computers. On a fast computer, almost nothing may fail.

Before you write code
1. Read the tabs and boards that the prompt names, completely. For each board, read its row in the tab Designs. In a film, the white circle shows where to click and is no part of the program. If the round adds or changes a screen, first compare the folder design with the live canvas and take over every newer board. If you cannot open the canvas, say so and use the folder.
2. List what contradicts, is missing or can be read in two ways. Ask Jeffrey. Do not guess, and do not choose the easier reading.
3. Write your steps for this round, and wait until Jeffrey agrees.

Copy the designs exactly (SR13)
The boards are finished and made for this program. They are not suggestions, and nothing in them is yours to improve.
- Read every position, size, space, corner, line, shadow, color, text style and icon from the file of the board. Never estimate it from a picture. The gray background and the pages behind the windows are not built.
- Copy every word, sign and capital letter. Take each icon as the drawing in the board, never a similar one from a collection.
- Take every movement from the boards that begin with Anim: the same parts, order, length and curve.
- Do not add, leave out, move, merge, round or simplify anything. Use no finished set of buttons or menus, and no default look of the system or the browser.
- Before you say that a screen is finished, draw it in the size of its board, lay both over each other and repair every difference.
- If a state has no board, or a board cannot be built or is too slow, stop at that point and ask. Never invent a state, and never change a design to save work or time.

While you write code
4. Build only the requirements of this round. Do not add features, settings, texts or options.
5. Every value of the look comes from the shared file. Never type a color, size, duration or text anywhere else.
6. Write no comments. The only exceptions are the app interface and other core parts that an outside developer could not follow without one.
7. Settings have no descriptions. If a setting seems unclear, report it as a problem of the design.
8. Every new package needs a reason: what it does, its size, its license, its last version, how many people maintain it and why own code is worse. Ask before you add one. Use it in one place of the code, behind an own interface.
9. Never write a key, a question, a file name or a row into a log.

When you test
10. A failed test means that the code is wrong. Change the code.
11. Change a test only if it contradicts a requirement or is built wrong. Report the old test, the new test and the reason.
12. Never skip, weaken, retry or delay a test to make it pass. Never say that a failure does not matter or was there before.
13. If you cannot repair a failure, say so plainly and show what you tried.

At the end of a round
14. Write the report in the form of the test plan. Show every new or changed screen beside its board. List every failure, also the repaired ones.
15. Say what you did not test, and why.
16. Stop. The next round begins with the next prompt.

Write reports in full sentences, completely and without digressions.
