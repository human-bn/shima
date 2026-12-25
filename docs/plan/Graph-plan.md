# Graph plan

The graph draws what the rows say, beside the rows, while the user types. It is part of the first version and is built directly after Math. The limits below are approved, and round 7 measures them.

![Left: two curves with the points of the row in use, and the pointer on a crossing. Right: two shaded inequalities.](pictures/graph.png)

## Rules with numbers

Each rule is one requirement, and its test carries its number. The sections below hold the details.

| No. | Rule | Design | Test |
| --- | --- | --- | --- |
| GR1 | A row that can be drawn has a graph icon in the color of its curve. With the graph closed, a click opens it. With the graph open, a click hides or shows the curve (M7). | [Curves](../../design/pictures/GraphCurves.png), [hidden](../../design/pictures/GraphHide.png) | Every kind of row is drawn, hidden and shown. |
| GR2 | The pointer on a curve shows a point with its coordinates. | [Reading a value](../../design/pictures/GraphTrace.png) | 100 places on ten curves are compared with the engine. |
| GR3 | The row in use shows its zeros, turning points and crossings. A click copies the exact point. | [Points](../../design/pictures/GraphPoints.png) | Every point is compared with the solver. |
| GR4 | Dragging moves the view, the wheel zooms at the pointer, and three buttons zoom and reset. | [Zoomed in](../../design/pictures/GraphZoom.png) | The place under the pointer stays in place at every step. |
| GR5 | An inequality is shaded. Its edge is dashed if it does not belong to the answer. | [Inequalities](../../design/pictures/GraphShade.png) | All four signs are drawn. |
| GR6 | A curve follows its slider while the slider moves. | [A held slider](../../design/pictures/GraphMove.png) | Frame times are recorded. |
| GR7 | Equations that are not y = … are drawn as well. | [A circle and a line](../../design/pictures/GraphImplicit.png) | The difficult curves of this tab are drawn. |
| GR8 | The answer of a system is marked where its lines cross. | [A system](../../design/pictures/GraphSolve.png) | Ten systems are compared with the solver. |
| GR9 | An equation with only x is drawn as upright lines, one for each root in view. | [Endless roots](../../design/pictures/GraphRoots.png) | sin(10x) = 0 is moved and zoomed. |
| GR10 | A curve breaks at a jump. No false upright line appears. | None, because it is the absence of a fault | 1/x and tan(x) are drawn at five zoom levels. |
| GR11 | The graph is 440 wide at first. Its edge can be dragged from 240 up to 16 from the edge of the display. The width is saved. | [A small display](../../design/pictures/FilmMaster/) (step 23) | It is dragged to both ends and opened again. |
| GR12 | The targets under “Speed and correctness” hold. | None | Each one is measured. |
| GR13 | The limits under “Staying small and fast” hold. | None | Each one is measured with and without the graph. |
| GR14 | Closing and opening the window brings the graph back as it was. After a new start of the program, the graph is closed, hidden curves stay hidden, and the view begins at the origin. | None, because nothing new is shown | The graph is moved and one curve is hidden. Then the window is closed and opened, and the program is quit and started. |

## What can be drawn

| Input | Example | Design |
| --- | --- | --- |
| Functions | y = 2x + 1, y = 3 sin(x) | [curves](../../design/pictures/GraphCurves.png) |
| Equations that are not y = … | x² + y² = 25, x = 3 | [circle and line](../../design/pictures/GraphImplicit.png) |
| Equations with only x | x² − 9 = 0, sin(10x) = 0 | [each root is a line](../../design/pictures/GraphRoots.png) |
| Inequalities | y > x² − 4 | [shaded areas](../../design/pictures/GraphShade.png) |
| Systems | x + y = 5 and x − y = 1 | [the answer is the crossing](../../design/pictures/GraphSolve.png) |
| Rows with sliders | y = kx² − 4 | [the curve follows the slider](../../design/pictures/GraphMove.png) in the row above |

Polar curves, curves with a parameter and single points are not part of release 1. Tables and regressions follow after it, as the tab Tables and plots says.

## How the user works with it

- **Color.** Each row that can be drawn has a graph icon beside × in the color of its curve. A click on the icon [hides the curve](../../design/pictures/GraphHide.png), and the icon turns gray.
- **Reading a value.** With the pointer on a curve, [a point and its coordinates](../../design/pictures/GraphTrace.png) follow it.
- **Points of interest.** The row in focus shows its zeros, turning points and crossings. [A click on a point](../../design/pictures/GraphPoints.png) copies its coordinates with full precision.
- **Moving and zooming.** Dragging moves the graph, and scrolling zooms at the pointer. [Three buttons](../../design/pictures/GraphZoom.png) zoom in, zoom out and go back to the first view.
- **Inequalities.** The edge is dashed when it is not part of the answer, and solid when it is.

## How a curve is drawn

1. Math reads the row as it does today, so the graph and the answers use the same engine.
2. The function is calculated once for every column of pixels.
3. Places where the curve bends sharply get more points, until the line looks smooth.
4. A jump, as in y = 1/x, is found with interval arithmetic, and the line is broken there. No false vertical line appears.
5. An equation that is not y = … is searched in squares. Interval arithmetic rules out empty squares, and only the others are divided further.
6. Points of interest are found roughly from the curve, and then the solver calculates them exactly. The graph and the rows always show the same number.

The calculation runs apart from the window, so typing and scrolling never wait for a curve.

## Speed and correctness

| Subject | Target |
| --- | --- |
| A new curve | It is visible within 100 ms after the last key. |
| Moving, zooming and sliders | The full frame rate of the display is kept. A curve may be coarser while it moves, and it is sharp within 100 ms after release. |
| Very difficult curves | A curve that needs more than two seconds is drawn as far as it is known, with the three dots beside its row. |
| Many curves | Twenty curves at once keep the targets above. |

## Staying small and fast

The graph must not make the rest of the program heavier. A round fails if one of these limits or of the targets above is broken. They are measured on the three slow computers of the tab Test plan.

If a computer still cannot keep the frame rate, the graph draws fewer points while it moves. It becomes sharp again within 100 ms after release, so movement stays smooth and the result stays correct.

| Subject | Limit |
| --- | --- |
| Starting the program | No code of the graph is loaded at the start. The start is as fast as it is without the graph. |
| First opening | The grid is visible within 150 ms after the first click on the button. |
| Size of the program | The graph adds at most 300 KB. It is drawn with its own code on a canvas, without a graph library. |
| Memory | An open graph with twenty curves uses at most 40 MB, and closing it frees that memory. |
| At rest | Nothing is calculated or drawn while no row, slider or view changes. |

## How it is tested

- Known curves are compared with saved pictures at several zoom levels.
- Every point of interest is compared with the exact value from the solver.
- A set of difficult curves is always included: 1/x, tan(x), sin(1/x), √x, |x|, x^(1/3) and x² + y² = 0.
- Frame times are recorded while a slider moves and while the graph is dragged.
- Start time, added size, memory and work at rest are measured with and without the graph, on all three slow computers.

## Order of building

1. Grid, axes, moving and zooming
2. Functions, colors and hiding
3. Reading values and points of interest
4. Sliders
5. Inequalities
6. Equations that are not y = …

## Agreed if the limits hold

1. **More than four curves.** There are eight fixed colors, which then repeat.
2. **Size.** The graph is 440 pixels wide, and the user can drag the edge of the window. The program keeps the chosen width (GR11).
3. **Scrolling.** Scrolling zooms at the pointer, as in Desmos.
