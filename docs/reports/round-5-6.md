# Rounds 5 and 6: Math

Math works on this Mac without the graph, and no wrong answer of the engine is known. **One limit is not met:** in the rows of Math, too many typed signs need longer than 8 ms (MR11). Four faults were found after the last test. They are repaired in the branch `round-3`, so use the program of that branch.

Tested on this Mac, as Jeffrey asked: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent. GitHub builds every state for Windows and runs all tests on a Mac with Intel, on a Mac with an Apple chip and on Windows. Slow computers are not measured.

## Built

| Subject | Requirements |
| --- | --- |
| The engine | MR12 to MR17, MR21 to MR34 |
| Window, rows and keyboard | MR1 to MR11 |
| Names and sliders | MR17 to MR20 |
| Answers and words | MR31 to MR37 |
| Saving | MR38, A93, B16, and from MR39 the clearing after seven days |
| No connections | MR43 |

Each of these has at least one test with its number. MR40, the choices of MR39, MR41 and MR42 and the graph are not built, as Jeffrey said. Angles are radians. The graph icon and the button at the edge are there and do nothing.

**First repair:** The thickening of text is switched off on macOS. The ink of formulas now differs from the board pictures by at most 2 percent, and the small labels are 6 percent lighter.

## The engine

| Test | Result |
| --- | --- |
| 5,000 equations with known answers | 0 wrong |
| The same equations in SymPy 1.14 and PARI 2.15.4 | No contradiction left. Every difference was a fault or a limit of those programs, and 32 of them were checked again by hand. |
| 18,000 calculations with large numbers, compared with FLINT | 0 wrong |
| More than 20,000 random formulas, compared with a numerical check | 0 wrong |
| 9,600 rows with extreme numbers, such as x^0.0001 > 3, compared with an exact tool | 0 wrong, after the repair of failure 3 |
| Random and broken input, one hour | 13,763,977 rows, no crash and no endless calculation, at most 132 MB |

The two other programs were used only for testing. They are neither in the program nor in the repository.

How often each word appears in the 5,000 equations: "No real solution" 602 times, "Endless roots" 204, "True for every x" 200 and "Roots in graph" 6. These six are cos(x) + cos(√2x) = 2, sin(1/x) = 0, sin(x²) = 0, sin(eˣ) = 0 and two mixed equations. During the hour, 16 rows needed between 290 and 524 ms while my other builds used the processor. Alone, each of them needs at most 136 ms. In an earlier run of 6.4 million random rows, two thirds could not be read, and among the rest the words were "Undefined" 828,990 times, "Too large" 62,492, "Took too long" after a quarter of a second 45,047, "Endless roots" 44,403, "No real solution" 26,508, "Roots in graph" 13,459, "True for every x" 4,373 and "Never true" 3,535.

**The library for exact numbers** is `num-bigint` 0.5.1 with its part `num-integer` 0.1.47. It has the license MIT or Apache 2.0, needs no GMP, and uses no command of a processor newer than 2003. `dashu` is faster for small numbers, but it had several wrong results in 2026 and changes quickly. `malachite` and `rug` have licenses that are not allowed. The largest common divisor is my own code, because the one of the library was the slowest part. The library is used only inside the engine.

## Tests

| Kind | Result |
| --- | --- |
| Unit tests and checks of the project | 44 of 44 passed, and all eight checks |
| Rust tests | 55 of 55 passed |
| System tests on this Mac | 66 of 66 passed with the final version |
| GitHub, macOS on Apple and Intel chips and Windows | The last three versions passed everything |

The steps of FlowMath and one test for each requirement run in the real window with the keyboard and the mouse of the page. The usual keys ⌘A, ⌘C, ⌘V, ⌘X and ⌘Z and the keys 1 to 3 are pressed as real keys. For MR12, 100 formulas were copied from eleven websites: Wikipedia, MathsIsFun, ProofWiki, PlanetMath, Paul's Online Notes, DLMF, OpenStax, the Encyclopedia of Mathematics, Purplemath, BYJU'S and Cuemath.

## Numbers

The numbers are in [round-5-6.json](round-5-6.json).

| Subject | Result | Limit |
| --- | --- | --- |
| Arithmetic (MR30) | 95 of 100 within 0.14 ms | 16 ms |
| School equations (MR30) | 95 of 100 within 1.7 ms, slowest 5.9 ms | 100 ms |
| The end of a calculation after a stop (MR28) | At most 0.5 ms, and the longest time without a question is 1.3 ms | 5 ms |
| A typed sign in a field of its own, 500 signs (MR11) | 500 of 500 within 8 ms | 999 of 1,000 within 8 ms |
| **A typed sign in the rows of Math, 1,000 signs (MR11)** | **706 of 1,000 within 8 ms in one very long row, and 918 with 200 rows. This fails.** | 999 of 1,000 within 8 ms |
| Opening Math with 200 rows | The rows stand there after 120 ms | — |
| Opening the program, page asleep, 100 times | Median 35.5 ms, 95 of 100 within 47.1 ms, slowest 72.2 ms | 100 ms |
| Opening the program, page awake, 100 times | Median 35.8 ms, 95 of 100 within 47.3 ms, slowest 56.0 ms | 100 ms |
| Changing the app, 100 times | Median 35.5 ms, 95 of 100 within 63.7 ms, slowest 65.9 ms, 0 of 308 frames late | 100 ms |
| Keyboard back in the other program, 20 times | Median 13 ms, slowest 26 ms | 100 ms |
| Memory while closed, Math never used | 73 MB after ten minutes | 120 MB |
| Memory 30 seconds after using Math | 82 MB with an empty sheet, 88 MB with 5 rows, 113 MB with 200 rows, and **121 MB with 20 rows of large fractions, which is 1 MB too much** | 120 MB |
| Processor while closed, ten minutes | 0.022 percent | 0.1 percent |

## The screens beside their boards

In the same browser engine, 22 of 34 states have the same pixels as their board. In 21 of them, only the Undo arrow differs, which is on in the boards because something was typed before. A permanent test compares the places of all parts in 21 states with the files of the boards and allows one unit. The pictures below show the real window over the same background.

![FilmMath, steps 1, 2, 4, 7, 8 and 9](round-5-6-boards-1.png)

![FilmMath, steps 10 to 15](round-5-6-boards-2.png)

![FilmMath, steps 16 to 21](round-5-6-boards-3.png)

![FilmMath, steps 22 and 23, MathList, RootsOne, RootsBelow and MathWide](round-5-6-boards-4.png)

FilmMath steps 5 and 6, the pointer states, the dots of EdgeM5 and the movements of AnimMath were compared by their times, colors and places, but not as pictures.

## Failures

All of them are repaired, but typing in the rows of Math is still not proved to be fast enough on slow computers. One failure is only very likely explained.

**Answers that would have been wrong**

1. Inequalities with several endless families of roots, such as cosh(√6 · sin x) < 4, gave "No real solution", because only the first family was kept. Now all families are joined, and each stretch is tried with real numbers before it is shown.
2. A row that was stopped in the middle could leave broken digits for the rows below. The next calculation then showed 0.901254 instead of 0.982793. A new test stops a row at every possible moment and compares the next answer.
3. Solutions that lie very far out or very close to zero were lost. ln(x) > 100000 and x^0.0001 > 3 gave "No real solution". My 5,000 equations did not contain such numbers, so I wrote a separate proof for them. It found this failure in five kinds of rows.
4. While I repaired failure 2, I made the limit for "Too large" breakable in the same way. I found it before any test did, and it never left this Mac.
5. Formulas from websites lost their raised numbers. x² − 4 = 0 from OpenStax arrived as x2 − 4 = 0, which would have given x = 2. The program now reads the formula itself from the copied page.
6. A pasted line that cannot be calculated could lose a sign, for example its minus. Now every sign stays.
7. A pasted b/2a became b/2 · a. Now 2a stands below. 1/2x stays ½ · x.

**Memory**

8. My test of broken input once needed 3 GB of memory for a moment. Jeffrey saw it. The very likely cause is a root as small as 2 to the power of −1,000,000,000, which the engine wrote as a complete fraction. I could not repeat the exact moment, but the final hour stayed below 132 MB. A second cause was that nested sums were copied again and again.
9. After Math was used with 200 rows, the closed program kept 191 MB. The reason was that every row was a complete input field, and that WebKit keeps old memory. Now only the row in use is a field, and the page cleans up after closing.

**Crashes, hangs and speed**

10. Deeply nested input and sin(x) with an exponent of 20 digits ended the test program.
11. After a stop, some calculations went on for up to 21 ms. Jeffrey's limit is 5 ms. My old test stopped at chosen moments and missed this; GitHub found it. The engine now reads the stop switch at every question. A search for the slowest rows then found one that went on for 2.1 seconds, 2^x = 3^(x − 99991), and lists of 9,999 values that needed 7.7 ms on GitHub's Mac with Intel. Both are repaired.
12. A loop that writes digits never ended after a stop.
13. A row could show the three dots for ever after it was moved.
14. Each typed sign caused two layouts of the page, and 200 rows needed half a second to appear. Now it is one layout, and 200 rows need 0.12 seconds.
15. A damaged file that could still be read would have replaced the good second copy.

**Found after the last test of round 6**

These four were found while I built round 3. They are repaired in the branch `round-3`, and its report has the new numbers.

16. A row that was dragged past one other row jumped to the end of the list (MR6). My test had only two rows, so it could not see this.
17. Every list with more than 50 entries must draw only its visible rows. I forgot this rule of Shared parts, and Math drew all 200 rows. This also was the reason why the closed program needed 1 MB too much.
18. With a blue, violet or rose accent, a second curve would have had the same color as the first one.
19. Typing in the rows of Math is slower than the limit. My first measurement used a separate field and hid this.

**Look**

20. The keys 1 to 3 changed the app although a text field was in use.
21. While an end of a slider was edited, a row stayed marked, unlike on the board.
22. In the WebKit of macOS, each fraction was half a unit lower than on the board.
23. The cursor made a row with a tall fraction one unit higher.

**Faults of my tests:** A quit was awaited although the program ends faster than it can answer. Positions were read before macOS had placed the icon. The generator of the equations claimed one root for some equations that have two. The clock of the saving test began too early. The first version of the board places was measured before all letters were loaded. My own notice about the battery covered the screen during one run, so the helper window of the tests now stands above all notices. The three dots were measured with a separate order, which came too late on slow computers.

**The keyboard that once did not return on GitHub:** It did not happen again. The test stays.

**Not explained:** On GitHub's Mac with Intel, the closed program once needed 0.25 percent of the processor instead of at most 0.1. It passed in every run since, and on this Mac it needs 0.022 percent.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| Typing (MR11) | An open bracket is written as closed | It is written as open | FilmMath 18 shows "Incomplete" for it (MR37). |
| Pasted text (MR12) | A line with ± loses it | The line keeps every sign | The old result was wrong. |
| Stop (MR28) | Stops at eight chosen moments | The same, and two new tests stop at every question and measure every stretch | The old one missed failure 8. |
| Saving (MR38) | Counts from the first change, 980 to 1,300 ms | Counts from the last change, 500 to 800 ms | The requirement says "after the last change". |
| Dots (MR27) | The time is read with a second order | The time is measured inside the page with the same order | The second order came too late on a slow computer. |
| Start of all window tests | Begins when the page is ready | Also waits until macOS has placed the icon | The window stands below the icon (A28). |
| Movements (SR7) | Begins at once | Opens the program once before | A held picture stands where the window was last opened. |

## Decisions of mine

- Several unknown letters, as in kx = 4, wait without the word "Undefined", as the table in Math says. Logic diagram 6 says otherwise.
- `!=` becomes ≠, as the table says. 3! = 6 must therefore be typed as 6 = 3!.
- 1,5 shows two boxes, because a comma separates values (MR14).
- 0⁰ is 1, mod(−7, 3) is 2, and odd roots of negative numbers are real, as in Desmos.
- In the row in use, only "Incomplete" and "Undefined" wait for one second. Answers and all other words appear at once.
- The page and the engine use `num-bigint` and no other new package.
- I changed our copy of MathQuill. Each change stands in `vendor/mathquill/CHANGES.md`.

## Differences from the designs

- **Brackets:** Math says that brackets grow with their content. FlowMath shows small brackets around a fraction. I followed Math.
- **Root:** FilmMath draws a line over the root, and AnimMath and RootsBelow draw none. I always draw it.
- **Scrollbar:** The boards have it 2 units from the edge, and Shared parts says 4. I took 2. Its length shows how much of the list is seen, while the boards draw it with a fixed length.
- **Label "Copy":** It stands 21 units below the pointer, as Shared parts says. FilmMath has about 22.
- **No board exists** for sums, products, integrals, roots with a number, an index, an empty place in a formula, a row that is dragged, a pressed button and the keyboard ring inside Math. I used the parts and colors that exist. A dragged row follows the pointer without a look of its own.
- **Angles:** FlowMath 11 to 16 use degrees, so their numbers differ until round 3.

## Not tested

Slow computers, Windows on a real computer and with real keys, macOS 14 and 15, two displays, VoiceOver, sleep and waking, a full disk, eight hours of use, and all connections of the computer. For MR43, only the connections of the program itself were read.

## Questions

1. **Brackets around a fraction:** Shall they grow, as Math says and as it is built, or stay small, as FlowMath shows?
2. **x + y = 5 below a solved x² = 9:** I count only a definition such as x = 3 as a value there, because FilmMath 3 shows it that way. Is that right?
3. **The fraction button** appears only if a fraction was typed in the row, as on the boards. MR34 names 0.1 + 0.2 as an example, which would then show none. Which one do you want?

## To try

1. Open Math with 2, and type 3x^2, the right arrow key, and -5x-4=0.
2. Move the pointer over a box, wait for "Copy", and click.
3. Press Return and type 5/6, the right arrow key, and +1/4. Press a/b.
4. Type 3k+2 in a new row and wait one second. Press "Slider for k" and drag the slider.
5. Click on the 10 at the right end of the slider, type 90, and press Return.
6. Copy a formula from Wikipedia and paste it into a row.
7. Type x+y=5 and x-y=1 in two rows.
8. Drag the number of a row to another place.
9. Press Clear all, and then ⌘ Z.
10. Quit the program with ⌘ Q, start it again, and see that the rows are still there.
