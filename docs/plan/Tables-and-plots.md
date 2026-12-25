# Tables and plots

This tab plans the first two additions after release 1. Math gets tables and regressions, and the answers of Juno get plots and diagrams. Release 1 contains none of this. Jeffrey decided on December 24, 2026 that both come later and are designed now.

Both use the drawing code of the tab Graph plan, so the program needs no new chart library.

## Tables in Math

### How a table begins

A click on + opens [a small menu](../../design/pictures/MathAdd.png) (W9). Pasting cells from a spreadsheet also makes a table.

| Entry | What it adds | When it is built |
| --- | --- | --- |
| Row | A normal row | With the menu |
| Table | An empty table with x₁ and y₁ | With the menu |
| Note | A line of plain text, as in Desmos | Later than tables. Its rules and its design follow then, and the entry is missing until that time. |

Return still adds a row below without the menu (MR4), so typing row after row stays as fast as before. In release 1, + has no menu and adds a row at once.

### Rules

| No. | Requirement | Test | Design | Status |
| --- | --- | --- | --- | --- |
| MT1 | A table is one row in the list. It has a number, a graph icon and × like every other row. | A table is moved, deleted and brought back with Undo. | [typing](../../design/pictures/MathTable.png) | Proposed |
| MT2 | A new table has the columns x₁ and y₁. The next table has x₂ and y₂. A click on a heading renames it. | Three tables are added, and one heading is changed. | [typing](../../design/pictures/MathTable.png) | Proposed |
| MT3 | One empty line is always there, and typing into it makes the table longer. One empty column stands on the right. Its cells are locked until it has a heading (MT23). | Twenty lines are typed without a click. A digit is typed into a cell of the empty column, and nothing changes. | [typing](../../design/pictures/MathTable.png) | Proposed |
| MT4 | Tab goes one cell to the right. In the last column with a heading it goes to the first cell of the next line. Shift Tab goes back. Return goes one cell down in the same column. The arrow keys move between cells, and Down in the last empty line leaves the table. | A table is filled with the keyboard only. | [typing](../../design/pictures/MathTable.png) | Proposed |
| MT5 | A cell holds everything that a row can calculate, for example π/2 or 3k. | Cells with sliders and fractions are compared with rows. | [typing](../../design/pictures/MathTable.png) | Proposed |
| MT6 | If a heading holds a formula, the program fills its column. Those cells are gray and cannot be edited. | y₁ − 22 is typed as a heading. | [a calculated column](../../design/pictures/MathTableMore.png) | Proposed |
| MT23 | A column is added by typing into the heading of the empty column. A new name such as y₂ opens it for values, and a formula fills it (MT6). A new empty column then appears on its right. | y₂ and 2x₁ are typed as headings. At six columns, no empty column follows (MT8). | [adding](../../design/pictures/FilmColumns/), steps 1 to 3 | Approved |
| MT24 | A column is deleted in its heading. Backspace empties the heading first, and the values stay but are not drawn. Backspace once more deletes the column with its values and selects the heading on its left. There is no × on a column. If only two columns are left, the second stays without a name. Backspace in the empty heading of the first column deletes the whole table. Undo brings back each of these. | The first, the middle, the last and a calculated column are deleted, and each one is brought back. | [deleting](../../design/pictures/FilmColumns/), steps 4 to 6 | Approved |
| MT25 | Backspace in an empty cell of the first column deletes its line, even if other cells of the line have values. In every other column, Backspace in an empty cell selects the cell on its left. | A line in the middle is deleted with the keyboard and brought back with Undo. | None, because the line only disappears | Approved |
| MT26 | Return in the last line of the first column continues evenly spaced values, so 1 and 2 are followed by 3. The new value is selected, so typing replaces it. Uneven values or a single value are followed by an empty cell. | Return is pressed after 1 and 2, after 1, 2 and 5, and after 1 alone. | None, because only a value appears | Approved |
| MT7 | A table is at most 210 high, which shows five lines and a part of the sixth. More lines scroll inside it, and the headings stay. | A table with 2,000 rows is scrolled on the slow computers. | [a long table](../../design/pictures/MathTableMore.png) | Proposed |
| MT8 | At most 2,000 rows and six columns. More than three columns scroll sideways, and the first one stays. A larger paste is cut, and the row says “Only the first 2,000 rows”. | 3,000 rows are pasted, undone and opened again. A table with six columns is filled. | None yet | Proposed |
| MT9 | Pasted text with tabs becomes a table, and any other text becomes rows (MR12). A first line without numbers becomes the headings. Decimal signs follow the region of the computer. A cell that is no number stays empty. Copying gives the same form back. | A table goes through Excel, Google Sheets and Numbers and back. 2,5, 1,234, 12 % and a date are pasted with an American and a German region. | None, because nothing new is shown | Proposed |
| MT10 | A column name is a list in the rows below, so mean(y₁) and 2x₁ work. | Ten formulas use both columns. | None, because the answer looks as before | Proposed |
| MT11 | Each line gives one point for every column after the first. The first of these columns has the color of the graph icon, and the others take the next curve colors. The icon shows or hides all of them. | 2,000 points stay at the full frame rate while the graph moves. | [points](../../design/pictures/MathTableGraph.png) | Proposed |
| MT12 | A line with an empty or impossible cell has no point. A fit and formulas such as mean(y₁) leave this line out. | A cell with 1/0 stands in the middle. | [points](../../design/pictures/MathTableGraph.png) | Proposed |

These states still need a design before their round: a table with six columns, the message of MT8, a model without a clear y, “No fit found” and the light theme.

## Regressions in Math

A regression finds the curve that fits the points best. Desmos writes it with the sign ∼, and [its users type y₁ ∼ mx₁ + b](https://help.desmos.com/hc/en-us/articles/4406972958733). Math uses the same form, so that nobody learns anything new.

| No. | Requirement | Test | Design | Status |
| --- | --- | --- | --- | --- |
| MT13 | “Fit a curve” appears under a table as soon as two lines are complete. It shows only while the table is in use and has no fit yet. | One, two and three lines are typed. | [the button](../../design/pictures/MathTableGraph.png) | Proposed |
| MT14 | It offers seven kinds with their formulas. Nothing is calculated before the choice. | Each kind is chosen once. | [the kinds](../../design/pictures/MathFitMenu.png) | Proposed |
| MT15 | The choice adds a normal row below the table, so the user can change its formula. The key \~ types the sign ∼. | m is replaced by 2 in the new row. | [the new row](../../design/pictures/MathFit.png) | Proposed |
| MT16 | The row shows each value that was found and R². A click copies one with 15 digits. | Every box is copied. | [the values](../../design/pictures/MathFit.png) | Proposed |
| MT17 | R² shows how well the curve fits, compared with the mean of y as in Desmos. For a model without a clear y, the root of the mean squared error stands there instead, with the name RMSE. | Ten models of both kinds are compared with Desmos. | [the values](../../design/pictures/MathFit.png) | Proposed |
| MT18 | The letters that were found can be used in the rows below. A second fit searches them again and does not take them as fixed. | m · 10 + b is typed below. Then a parabola is fitted below a line, and both use b. | [the values](../../design/pictures/MathFit.png) | Proposed |
| MT19 | A letter from a definition such as b = 0, or from a slider, keeps its value and is not searched. | b = 0 stands above the model. | None, because nothing new is shown | Proposed |
| MT20 | A change in the table calculates the fit again. The old curve stays until the new one is ready. | A point is changed while the graph is watched. | [curve and points](../../design/pictures/MathFit.png) | Proposed |
| MT21 | If the points cannot decide every letter, the row says “Too few points”. This also holds for two points with the same x and a line. | One point, two points with the same x, and five equal points are used. | [the message](../../design/pictures/MathFitFew.png) | Proposed |
| MT22 | If the search does not settle, or a value is not finite, the row says “No fit found”. A poor fit is shown with its low R². | Random points and an S-curve are used. | Like [the message](../../design/pictures/MathFitFew.png) | Proposed |

### How the fit is calculated

1. **Models that are a sum of letters times known values,** such as a line or a parabola, are solved in one step with QR decomposition. They have exactly one best answer if the points can decide every letter.
2. **All other models** are searched from many starting points with the Levenberg-Marquardt method. The best result of all starts counts.
3. The starting points come from the data. A wave, for example, starts at the frequencies that are strongest in the points. If several waves fit equally well, the slowest one counts.
4. The result is checked by starting twice more close to it. If the check finds something better, the search continues.

[NIST](https://www.itl.nist.gov/div898/strd/), the American office for standards, offers data with certified results for exactly this purpose. Every set must agree in at least six digits, or give “No fit found”. A different number is never allowed. R² of the sets NoInt1 and NoInt2 is left out, because NIST defines it in another way there. Sets with more columns than a table are tested directly in the engine.

| Subject | Limit on the slow computers |
| --- | --- |
| A line through 2,000 points | 16 ms |
| Any other of the seven kinds, 200 points | 300 ms, with three dots after 100 ms |
| A model that the user typed | It ends after ten seconds with “Took too long”, like an equation |
| Added size of the program | At most 150 KB |

## Plots and diagrams in the answers of Juno

### What can be drawn

| Kind | Example | Design |
| --- | --- | --- |
| Curves from values | pH while a base is added | [a plot](../../design/pictures/JunoPlot.png) |
| Functions | y = x² − 4 and y = x + 2 | [functions](../../design/pictures/JunoPlotMath.png) |
| Points | A measurement | Like [a plot](../../design/pictures/JunoPlot.png), without the line |
| Bars | pKa of four acids | [bars](../../design/pictures/JunoBars.png) |
| Steps with arrows | How to titrate | [a diagram](../../design/pictures/JunoDiagram.png) |

Pie charts, maps and three dimensions are left out. Bars show shares more clearly than a pie.

### Rules

| No. | Requirement | Test | Design | Status |
| --- | --- | --- | --- | --- |
| JP1 | The model sends only a short description with values. Juno draws the picture on the computer. | The description of 100 plots is read. | [a plot](../../design/pictures/JunoPlot.png) | Proposed |
| JP2 | The description is data and never code. Unknown parts are left out, and a formula is read only by the engine of Math. | A description with a script and an address is played back. | [a failed one](../../design/pictures/JunoPlotFail.png) | Proposed |
| JP3 | A plot is 219 high and a diagram 275, from its first moment and also when it fails. The text below therefore never jumps. A larger picture is made to fit, and Enlarge shows it in full. | An answer is recorded while it arrives. | [arriving](../../design/pictures/JunoPlotWait.png) | Proposed |
| JP4 | The pointer on a curve shows the closest value. | Ten values are compared with the description. | [a value](../../design/pictures/JunoPlot.png) | Proposed |
| JP5 | Copy gives a picture with twice the resolution, a white background and the light colors, in both themes. | It is pasted into Word and Google Docs. | [the buttons](../../design/pictures/JunoPlot.png) | Proposed |
| JP6 | Enlarge fills the chat window. Esc or × leads back to the same place in the chat. | A diagram with 15 boxes is enlarged. | [enlarged](../../design/pictures/JunoPlotBig.png) | Proposed |
| JP7 | “Open in Math” stands only on plots of functions. It adds them as rows y = … below the existing ones, its points as a table, and opens the graph. In such a row, x always stands for the axis. The button is off if the sheet has no room for all rows. | It is pressed with an empty sheet, a full one, and one with x² − 9 = 0. | [the button](../../design/pictures/JunoPlotMath.png) | Proposed |
| JP8 | If the picture cannot be drawn, “Drawing failed” stands above its text, and the rest of the answer stays. | Twenty damaged descriptions are played back. | [failed](../../design/pictures/JunoPlotFail.png) | Proposed |
| JP9 | At most eight curves with 200 points each, 24 bars, 15 boxes, 80 characters in a label and 20 KB in total. More counts as failed. So do an empty axis and a formula that takes longer than two seconds. | Descriptions beyond each limit are used. | [failed](../../design/pictures/JunoPlotFail.png) | Proposed |
| JP10 | The colors are the eight curve colors of the tab Shared parts, in dark and light. | Both themes are compared. | [functions](../../design/pictures/JunoPlotMath.png) | Proposed |
| JP11 | A screen reader gets the title and the values as a table. | VoiceOver and Narrator read a plot. The table is compared with the description. | None, because nothing is shown | Proposed |

Four further rules complete the table:

- **Stop, a lost connection and Quit.** A picture that did not arrive completely shows “Drawing failed” and its text, like every damaged one.
- **Copy under the answer.** It copies the text and leaves out the description. In place of each picture stands its title.
- **Later questions.** The description is sent back as it came, because the model needs it to change its own picture.
- **Arrows of a diagram.** Boxes stand in one column where possible, from top to bottom. An arrow that leads back runs along the left side, with right angles. Dagre places the boxes, and an own step draws the arrows.

### What the model is told

The fixed instructions of release 1 say “Write Markdown without HTML and without pictures”. This sentence becomes “Write Markdown without HTML and without links to pictures”, and the text below follows it. It costs about 450 tokens in each request, which prompt caching mostly saves. This number is an estimate.

```text
You can draw. Draw only if a picture explains more than a sentence, or if the person asks for one. Calculate every value yourself and never invent a measurement. Say the main point of the picture in the text as well.

For curves, points and bars, write a code block named plot that holds JSON:
{"title":"","x":{"label":"","unit":"","from":0,"to":50},"y":{"label":"","unit":""},"series":[],"points":[[25,8.7,"Equivalence point"]]}
Each entry of series has a "name" and exactly one of these: "function":"x^2 - 4", or "values":[[0,2.9],[5,4.1]], or "dots":[[1,2.1],[2,3.9]], or "bars":[["Acetic",4.76],["Formic",3.75]].
Prefer a function to values. Give at most 50 values for a curve and at most 24 bars. Bars stand alone and need no x.

For steps with arrows, write a code block named diagram that holds JSON:
{"title":"","steps":["Add 1 mL","Read the pH","Changed by more than 0.3?"],"arrows":[[0,1],[1,2],[2,0,"no"]]}
Each arrow names the numbers of two steps, counted from 0, and may have a short label. Use at most 15 steps.
```

These are the complete descriptions behind [the functions](../../design/pictures/JunoPlotMath.png) and [the diagram](../../design/pictures/JunoDiagram.png):

```json
{
  "title": "Two functions",
  "x": { "label": "x", "from": -4, "to": 5 },
  "y": { "label": "y" },
  "series": [
    { "function": "x^2 - 4" },
    { "function": "x + 2" }
  ],
  "points": [[-2, 0], [3, 5]]
}
```

```json
{
  "title": "Titration, step by step",
  "steps": [
    "Add 1 mL of NaOH",
    "Read the pH",
    "Changed by more than 0.3?",
    "Steep jump: add 0.1 mL"
  ],
  "arrows": [[0, 1], [1, 2], [2, 0, "no"], [2, 3, "yes"]]
}
```

Unknown names are left out. A missing title, an entry of the wrong kind or a number that is not finite counts as failed (JP8).

### Why no finished library is used

The usual libraries were built and measured on December 24, 2026:

| Library | Purpose | Size in the program |
| --- | --- | --- |
| Mermaid 13 | Diagrams | 2,630 KB |
| Vega and Vega-Lite | Plots | 828 KB |
| ELK | Placing boxes and arrows | 1,496 KB |
| Dagre 3 | Placing boxes and arrows | 51 KB |
| The drawing code of the graph | Plots | 0 KB more, because it is already there |

The recommendation is the code of the graph for plots and Dagre for diagrams. Both are loaded only when an answer contains a picture, so the start stays as fast as before.

| Subject | Limit on the slow computers |
| --- | --- |
| From the complete description to the picture | 100 ms |
| Added size of the program | At most 120 KB |
| Memory of a chat with ten pictures | At most 10 MB more. Pictures out of view are released. |

## Order of building

1. Tables, without the graph.
2. Points in the graph.
3. Regressions, first the engine with the data of NIST, then the buttons.
4. Plots in Juno.
5. Diagrams in Juno.

Each step is a round of its own with the same rules as in release 1. The prompts for them are written when release 1 is finished, because its code decides details here.
