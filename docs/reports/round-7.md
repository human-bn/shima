# Round 7: the graph

The graph works beside the rows of Math, and on this Mac it keeps every limit of the Graph plan. It draws functions, equations, inequalities, systems and sliders, and every marked point is the exact number of the solver.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent. The slow computers of the test plan were not at hand, so the limits are proved only for this Mac.

## Built

GR1 to GR14, SR3, A32 and A35. Each of them has at least one test with its number.

## Tests

| Kind | Result |
| --- | --- |
| Unit tests and checks of the project | 60 of 62 pass here. The other two, and the check for new package versions, need a network that does not break off, and they pass on GitHub. |
| Rust tests | 94 of 94 |
| Window tests on this Mac | 155 of 155. One more exists only for Windows. |
| GitHub | Windows passes completely. On the Macs, the test of the tip fails (see Failures), and the Mac with Intel could twice not build the disk image, because its search index held it. I switched this index off there. |

- **Values (GR2):** 100 places on each of ten curves are the same numbers that the engine gives for a row.
- **Points (GR3, GR8):** Every point comes from the solver. Ten systems have their crossing exactly where the row has its answer.
- **Difficult curves:** 1/x, tan(x), sin(1/x), √x, |x|, x^(1/3) and x² + y² = 0 are drawn. At five zoom levels, no false upright line appears (GR10).
- **Rows:** The engine still solves the 5,000 equations with known answers without a wrong one.

## Numbers

The numbers are in [round-7.json](round-7.json).

| Subject | Round 7 | Limit |
| --- | --- | --- |
| First opening of the graph, 10 times | Median 12 ms, slowest 14 ms | 150 ms |
| A new curve after the last key, 10 times | Median 10 ms, slowest 14 ms | 100 ms |
| Dragging and zooming with 20 curves | 1 of 721 frames late, by 9 ms | Full frame rate |
| A slider that moves 19 curves | 0 of 241 frames late | Full frame rate |
| Sharp after release | Dragging 4 ms, wheel 84 ms | 100 ms |
| Size of the program | 162 KB more | 300 KB |
| Memory with 20 curves | 0 MB more after opening, 16 MB more one second after a movement | 40 MB |
| At rest | Nothing is drawn or calculated | Nothing |
| Code of the graph at the start | Not loaded | Not loaded |

**Memory while the graph moves:** For the moment of a movement, the memory rises by about 50 MB, because WebKit collects the garbage of the pictures only later. One second after the movement the program cleans up by itself.

**The other limits, with the final version of this night:**

| Subject | Round 3 without the graph | With the graph | Limit |
| --- | --- | --- | --- |
| Opening, page asleep, 100 times | 95 of 100 within 52.5 ms, slowest 55.1 ms | 95 of 100 within 43.1 ms, slowest 47.6 ms | 100 ms |
| Opening, page awake, 100 times | 95 of 100 within 52.6 ms, slowest 57.1 ms | 95 of 100 within 46.2 ms, slowest 51.8 ms | 100 ms |
| Changing the app, 100 times | 95 of 100 within 64.5 ms, slowest 65.4 ms | 95 of 100 within 65.2 ms, slowest 66.5 ms | 100 ms |
| A typed sign, 1 to 48 rows | 999 of 1,000 within 8 ms | 999 of 1,000 within 8 ms | 999 of 1,000 within 8 ms |
| **A typed sign, 150 to 198 rows** | 993 of 1,000 within 8 ms | **998 of 1,000 within 8 ms. This fails by 1 sign.** | 999 of 1,000 within 8 ms |
| Memory while closed, Math never used | 75 MB | 83 MB | 120 MB |
| Memory 30 seconds after using Math | Not measured again | 90 MB with an empty sheet, 94 with 5 rows, 99 with 20 rows of large fractions, 106 with 200 rows | 120 MB |
| **Memory while closed, after ten minutes of random use without any rest** | 107 MB, with short rests | **124 to 128 MB. This fails by up to 8 MB.** With short rests it is 116 to 121 MB. | 120 MB |
| Processor while closed, ten minutes | 0.015 percent | 0.016 percent | 0.1 percent |

The closed program needs 8 MB more, because its invisible window always keeps the room for the graph. Therefore the graph opens without a jump.

## The screens beside their boards

![Curves, inequalities, and a circle with a line](round-7-boards-1.png)

![A system, points, and endless roots](round-7-boards-2.png)

The pictures show the real window. I also laid the graph over nine boards in the same browser engine. The grid, the numbers, the curves and the points lie exactly on them. Two differences are left:

- **The curve of the row in use:** It is 3 pixels wide in the program and 2.2 on the boards. Shared parts asks for 3 (question 1).
- **Dashes:** The dashes of an open edge begin at another place of the curve than on the board.

I did not lay FilmMaster 12, 14 and 23, FilmMath 24 to 26 and FlowMath 16 over the program. FilmMaster 23 and FilmMath 26 show the same parts as the nine boards, and tests check the place and the width of the window by numbers.

## Failures

**Open: typing in a long sheet.** With 150 to 198 rows, 998 of 1,000 signs are finished within 8 ms, and the limit is 999. The slowest one needed 13 ms. The graph was closed, and without the graph it was 993, so it does not come from the graph. I do not know the cause of the last late sign.

**Open: memory after heavy use.** After ten minutes of random use without any rest, the closed program holds 124 MB, and the limit is 120. After normal use it is 90 to 106 MB. The first version with the graph held 138 MB. What is left does not come back with time, and it still grows slowly: 124 MB after 3,340 actions, 125 after 6,732 and 128 after 10,534. Its largest parts are 32 MB for the page and 19 MB for the pictures of the window, and the program part grew from 35 to 43 MB. One part is known: the room for the graph costs 8 MB (question 3).

**Open: the tip at the first launch.** On GitHub's virtual Macs, the tip is sometimes still moving 300 ms after the very first opening, and the test fails. I first suspected the graph, so I compared both rounds there with 16 first starts each. The tip came to rest after 0.1 to 1.7 seconds without the graph, and after 0.1 to 1.1 seconds with it. The graph is therefore not the cause. The test waits a fixed time that such a computer does not keep, and no requirement names that time. I did not change the test (question 2).

All other failures are repaired.

1. **The memory was far over the limit.** After eight seconds of movement, the program needed 290 MB more, and closing the graph gave nothing back. My drawing made two small objects for every point, and one for every small area of an inequality, 60 times a second.
2. The lowest point of y = |x| − 1 was not marked, and neither was the zero of √x, where the curve begins.
3. The axes were too dark, because a color and a size had the same name.
4. The graph stood one point too far to the left, and the pointer read its value one point beside its place.
5. After the wheel stopped, the graph was sharp after 108 ms instead of 100.

**Faults of my tests:** Two of ten pairs of rows were no systems by the plan, because “y = an expression with x” is always a curve. The test for loaded code asked WebKit for a list that stays empty in this program, so it now looks for the style file of the graph. The color test expected the dark look, but the computers of GitHub are light.

## Changed tests

None. The faults above were in new tests of this round.

## Decisions of mine

- The grid has lines at every 1, 10 or 100, a stronger one at every fifth, and a number where it has at least 40 points of room. This gives exactly the grids of the three boards.
- While the graph moves, it draws only every third column if a picture takes longer than a frame.

## Not tested

The finished program in `out/program` was built from the same code as the test versions, and its signature is checked. I have not started it myself, because you were at the Mac by then. I also did not test:

The three slow computers, Windows on a real computer, a trackpad with two fingers, and a real display with a width of 780. For the last one, the places were calculated and tested.

## Questions

1. **Width of the curve in use:** Shall it be 3 pixels as in Shared parts, or 2.2 as on the boards? I recommend 3, because people who hardly see the difference between blue and violet need it.
2. **The test of the tip:** May it wait until the tip rests, instead of 300 ms? The place of the tip would be tested as strictly as now.
3. **The room for the graph:** Shall the window keep it always, for 8 MB, so that the graph opens without a jump? The other way is a smaller window until the graph is opened for the first time, and then one visible jump. I recommend to keep it.

## To try

1. Type y = x² − 4 and click the icon at its right end. The graph opens.
2. Type y = 2x + 1 in a new row. Click a point where the curves cross, and paste it somewhere.
3. Move the pointer along a curve.
4. Drag the graph, turn the wheel, and press the house.
5. Type k = 1 and y = kx² above each other, and move the slider of k.
6. Type y > x² − 4.
7. Type x² + y² = 25 and x = 3.
8. Drag the right edge of the graph, close the program and open it again.
