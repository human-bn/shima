# Math

This tab states everything that Math does in release 1, except the graph, which has the tab Graph plan. The numbers MR1, MR2 and so on are used by the tests and prompts. Rules such as M1 stand in the tab Open decisions.

One principle stands above all others here: a wrong answer is never shown. If Math is not sure, it says so in words.

## Window and rows

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR1 | The top bar holds New row, Undo, Redo and Clear all. Clear all appears as soon as a row has content. | The bar is compared with the board in every state. | Approved |
| MR2 | Each row has a number, its input, its answer at the lower right, and ×. A row that can be drawn also has the graph icon beside ×. | Every kind of row is compared with its board. | Approved |
| MR3 | Math opens with the cursor at the end of the last row, or in an empty first row. | Math is opened with and without saved rows. | Approved |
| MR4 | Return adds a row below. An empty last row disappears when the user leaves it. | Return and the arrow keys are pressed in each place. | Approved |
| MR5 | The arrow keys move inside the input, and Up and Down move to the next row at the edge of an input. | A fraction with a root is crossed in all directions. | Approved |
| MR6 | Dragging the number moves a row, and every row below is calculated again. | A definition is moved below its use. | Approved |
| MR7 | An input that is wider than the row scrolls sideways, and its hidden side fades. | A formula with 300 characters is typed. | Approved |
| MR8 | Undo and Redo cover typing, deleting, moving, sliders and Clear all, for at least 200 steps. | 200 random actions are undone and compared step by step. | Approved |
| MR9 | Clear all asks nothing, because Undo brings everything back. | Clear all and Undo are pressed. | Approved |
| MR10 | At most 200 rows. After that, New row is off. | 200 rows with definitions are pasted. | Approved |

Designs: [the first row, steps 1 and 2 (MR3); typing in dark and light, steps 3 and 4 (MR1, MR2); a long input, step 16 (MR7)](../../design/pictures/FilmMath/), [closing and opening again, steps 8 and 9 (MR3); deleting and Undo, steps 20 to 22 (MR8, MR9)](../../design/pictures/FlowMath/), [rows that appear, move and leave](../../design/boards/AnimMath.html) (MR4, MR6).

## Typing

Typing follows Desmos, so that nobody has to learn anything new.

| Typed | Becomes |
| --- | --- |
| / | A fraction with the text before it on top |
| ^ and \_ | A power and an index, left with the right arrow key |
| \* | · |
| sqrt, cbrt, nthroot | A root |
| pi, theta, tau, alpha, infinity | The sign |
| <= >= != | ≤ ≥ ≠ |
| ( or [ | Both brackets, which grow with their content |
| sum, prod, int | The large sign with its limits |
| d/dx | A derivative |
| abs(x) | The value without its sign, between two lines |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR11 | A typed character stands in the next possible picture of the display and never waits for a calculation. | From the key to the finished page, 95 of 100 characters need at most 8 ms on the slow computers. A display with 60 pictures a second adds up to 17 ms, which no program can avoid. | Approved |
| MR12 | Pasted text is understood as LaTeX, as plain text and as Unicode signs such as ², √ and ×. Each line becomes a row. | 100 formulas copied from ten websites are pasted. | Approved |
| MR13 | 2x, 3(x + 1) and xy mean a product. A name with several letters needs an index, as in v\_0. | Each form is compared with its product. | Approved |
| MR14 | The decimal sign is a point. A comma separates the values of a list or of a function. | 1,5 gives two values and 1.5 gives one. | Approved |
| MR15 | Spaces have no meaning, and capital and small letters are different names. | a and A get different values. | Approved |

## What a row can hold

| Kind | Example | Answer |
| --- | --- | --- |
| Arithmetic | 3/4 + 1/3 | = 1.08333, and 13/12 after a click on the fraction button |
| Definition with a plain number | a = 9.81 | None. In use, the row offers a slider (MR18). |
| Definition that must be calculated | R = v² sin(2a)/g | Its value |
| Function | f(x) = x² − 4, then f(3) | = 5 |
| Equation with one unknown | x² − 9 = 0 | x = −3 and 3, each in its own box |
| Inequality with one unknown | x² − 4 < 0 | −2 < x < 2 |
| System over several rows | x + y = 5, then x − y = 1 | x = 3 and y = 2 in the second row |
| List | L = [1, 2, 3], then L² | = [1, 4, 9] in one box |
| List with steps | [1, …, 12] | The whole numbers from 1 to 12 |
| Derivative, integral, sum, product | The integral of x² from 0 to 1 | = 0.333333 |
| Statistics on a list | mean(L), median(L), stdev(L), total(L) | A number |
| Only for the graph | y = 2x + 1, or 3x² − 5x | None, only the graph icon |

The functions are sin, cos, tan, their reciprocals and inverses, sinh, cosh, tanh, exp, ln, log, log with a base, sqrt, abs, sign, floor, ceil, round, mod, gcd, lcm, min, max, n!, nCr and nPr. The constants are π, e and τ. The letters i and e are fixed names, and complex numbers are not part of release 1.

## Names and definitions

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR16 | The rows are read from top to bottom. A letter means what the closest row above it says. | 100 sheets with repeated definitions are compared with a reference. | Approved |
| MR17 | A letter without a definition above it gives “Undefined”, also if it is defined below. Only x and y are different: without a definition they stand for the axes, and the row gets a graph icon. | A definition is placed above and below. | Approved |
| MR18 | The row in use offers “Slider for k” for each undefined letter except x and y. A click adds a row above it with k = 1 and a slider from −10 to 10. A row in use such as k = 2 offers it too, and a click gives this row the slider. Without this click, no row has a slider. x = 3 and y = 2 offer none, because they are also drawn as lines. | The offer is pressed with one and with three missing letters, and in the row k = 2. The row x = 3 is checked too. | Approved |
| MR19 | A click on an end of a slider makes it editable. An end that is empty or on the wrong side turns red, and leaving it brings the old one back. | Both ends are set to wrong values. | Approved |
| MR20 | A typed value beyond one end moves only that end, to twice the value minus the other end. | 50 typed for −10 to 10 gives −10 to 110. | Approved |
| MR21 | An equation always solves its own unknown fresh. A row below can use the result by its letter. | x² = 9 is followed by 2x + 1 and by x² = 16. | Approved |
| MR22 | An equation with too many unknowns waits. The later equation that completes the system shows all answers. Other rows may stand between them. | Systems with two and three rows are tried with rows between them. | Approved |

This table decides what an equation does. “Defined” means that a row above gives the letter a value.

| Letters in the equation | What happens | Example |
| --- | --- | --- |
| One letter, defined or not | It is solved, and an older value is ignored. | x² = 9, then x² = 16 |
| Several, and exactly one is undefined | That one is solved. | a = 2, then ax = 7 |
| Several, and all are defined | x is solved. Without x it is y, then z, then the last letter of the alphabet. | a = 2, x = 3, then ax = 7 gives x = 3.5 |
| x and y, both undefined | It is a curve, and it waits for a second equation. | x + y = 5 |
| Several undefined, others than x and y | It waits for further equations, and a slider is offered for each of them. | kx = 4 without k |
| y = and an expression with x | It is always a curve, even if x or y has a value above. Two such rows are no system, and the graph shows their crossing. | y = 2x + 1, then y = x² − 4 |

## How Math solves

| Input | Method | What is guaranteed |
| --- | --- | --- |
| Arithmetic | Fractions of whole numbers as long as possible. After that, decimals with a known largest error, and more digits until six are certain. | All shown digits are right |
| A value close to zero | Digits are added up to 1,000. If zero is still possible, the value counts as 0, and dividing by it gives “Undefined”. | sin(π) gives 0, not a tiny number |
| Powers of x | All roots at once, then a refinement of each to 17 digits | Every real root, up to the power 100 |
| x only inside sin, cos, tan, each with ax + b | If all values of a fit each other as fractions, one repetition is searched completely | “Endless roots” or “No real solution” is proved |
| Other equations | Interval arithmetic rules out empty stretches, and the rest is refined | No root is missed in the searched stretch |
| Roots where a curve only touches, such as cos(x) = 1 | sin and cos of the same angle become powers. For the rest, the roots of the derivative are tested. | A root that cannot be proved gives “Roots in graph” |
| Both sides always equal, such as sin²(x) + cos²(x) = 1 | Both sides are brought into one simplest form | “True for every x” only if the forms are the same, otherwise “Roots in graph” |
| Inequalities | The roots of both sides, and one test value between each pair | The borders are the same numbers as the roots |
| Linear systems | Elimination with whole numbers | Up to ten unknowns |
| Other systems | Interval arithmetic in two or three unknowns | All solutions, or “Roots in graph” |
| Derivatives | The rules of calculus, applied to the formula itself | The exact derivative |
| Sums and products | Term by term, up to ten million terms | Beyond that, “Took too long” |
| Integrals, also to infinity | Two different methods that must agree in eight digits | Otherwise “Undefined” |

These equations are always in the tests, because simple methods fail on them: cos(x) + cos(√2x) = 2, sin(1/x) = 0, sin(x²) = 0, sin(e^x) = 0, cos(x) = 1, e^x = x + 1.

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR23 | Every root is put back into its equation. A root that does not fit is never shown. | 5,000 equations with known roots are solved, and not one wrong root may appear. | Approved |
| MR24 | Roots go from small to large, and equal roots show once. | Double roots and pairs that differ in the tenth digit are used. | Approved |
| MR25 | At most three boxes show, then “…”. Math calculates up to 100 roots, and more give “Roots in graph”. | Equations with 3, 4, 100 and 101 roots are solved. | Approved |
| MR26 | A row below uses every root and shows the same boxes. A value that does not exist reads “undefined” in its place. | √(x) below x² = 9 is calculated. | Approved |
| MR27 | Three dots appear after 100 ms. After ten seconds, “Took too long” stands in the row. An edit starts again. | An equation that never ends is typed. | Approved |
| MR28 | A new key stops the calculation of the old input within 5 ms. | Ten characters are typed quickly into a slow equation. | Approved |
| MR29 | Only the rows that use a change are calculated again. | The calculated rows are counted in a sheet of 200. | Approved |
| MR30 | Plain arithmetic is ready within 16 ms, and 95 of 100 school equations within 100 ms, on the slow computers. | A list of 500 typical exercises is timed. | Approved |

## Answers and words

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR31 | Answers have six digits, without zeros at the end. | 1/3, 2/4 and 1000000/3 are compared. | Approved |
| MR32 | Very large and very small numbers use a power of ten, as in 6.022 × 10²³. The borders are the same as in Desmos. | Numbers around both borders are compared with Desmos. | Approved |
| MR33 | Numbers beyond 10 to the power of 10,000 give “Too large”. | 9999 to the power of 9999 is typed. | Approved |
| MR34 | The fraction button appears if the value is a fraction with a denominator of at most 9,999. | 13/12, π and 0.1 + 0.2 are compared. | Approved |
| MR35 | A click on a box copies its value with 15 digits, or the fraction that is shown. An inequality is copied as it is written, such as −2 < x < 2. The box is green for one second. | The clipboard is read after each kind of click. | Approved |
| MR36 | A typed list is one box, and a click copies it with its brackets. A long list scrolls inside its box. | Lists with 3 and 100 values are copied. | Approved |
| MR37 | Unfinished input shows its word one second after the last key, or as soon as the row is left. | The time is measured for each word. | Approved |

| Word in the row | When |
| --- | --- |
| Incomplete | Something is missing, such as a bracket or a number |
| Undefined | A letter without definition, a division by zero, the root of a negative number |
| Too large | See MR33 |
| Took too long | See MR27 |
| No real solution | It is proved that no real number fits |
| True for every x | Both sides are always equal |
| Never true | No letter is left, and the sides differ, as in 5 = 7 |
| Endless roots | It is proved that the roots never end |
| Roots in graph | More than 100 roots, or the search has ended without a proof |

## Saving and settings

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| MR38 | The rows are saved half a second after the last change and come back at the next opening. | The program is stopped by force one second after a change. | Approved |
| MR39 | The history setting clears all rows after seven days at first, when the computer turns off, or never. The time counts from the last change, and nothing is cleared while the program is open. | The clock of the test is moved forward. | Approved |
| MR40 | “When computer turns off” compares the last start of the computer with the saved one. On Windows, a shutdown with the fast start does not change that time. The program therefore also saves the message that Windows sends before it shuts down, and it ignores the one before a sign-out. Quitting or updating the program clears nothing. | Restart, shutdown with and without the fast start, sign-out, sleep, Quit and an update are tried. | Approved |
| MR41 | Angles are radians at first, or degrees. A change calculates every row again. | sin(30) is compared in both. | Approved |
| MR42 | The math font has six choices, and Libertinus Serif is the first. | Every font is compared with the board. | Approved |
| MR43 | Everything works without internet, and Math never opens a connection. | The connections are recorded during the whole test. | Approved |

Designs of names and answers: [undefined letters and sliders, steps 7 to 12 (MR17 to MR19); special answers, steps 13 to 15 (MR32, MR33); pasted lines, step 17 (MR12); unfinished rows, step 18 (MR37); several roots, steps 19 to 24 (MR24 to MR26)](../../design/pictures/FilmMath/), [one box for each root](../../design/pictures/RootsOne.png) (MR25), [rows that use every root](../../design/pictures/RootsBelow.png) (MR26), [lists](../../design/pictures/MathList.png) (MR36), [a value past the end of its slider](../../design/pictures/MathWide.png) (MR20), [a slow solve](../../design/pictures/EdgeM5.png) (MR27).

Designs of the tab in settings: [cleared after a set time](../../design/pictures/SettingsMath.png), [when the computer turns off](../../design/pictures/SettingsHistTime.png), [never](../../design/pictures/SettingsHistNever.png) (MR39, MR40), [the six math fonts](../../design/pictures/FontsMath.png) (MR42).

## After release 1

[Tables](../../design/pictures/MathTable.png), [points in the graph](../../design/pictures/MathTableGraph.png) and [regressions](../../design/pictures/MathFit.png) follow after release 1. The tab Tables and plots holds their rules. No code or button for them exists in release 1.
