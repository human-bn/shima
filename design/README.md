# The designs

The boards decide how every screen looks and moves. They are copied exactly (SR13 in docs/plan/Shared-parts.md). What each board shows and which rules belong to it stands in docs/plan/Designs.md.

- **boards** holds one file for each board. It opens in any browser without the internet, and it holds every exact value. `--accent` is the accent color, here orange, and `--on-accent` is the text on it.
- **pictures** holds each board in twice its size. A film is a folder with one picture for each step. The white circle that shows where to click appears only in the file, not in the pictures.
- **fonts** holds the fonts of the boards with their licenses.

A film shows its list of steps at the left, and only the area beside the list belongs to the design. In a board that begins with Anim, a click plays a movement. The gray background, the web pages and the papers behind the windows are never built.

The live canvas is https://claude.ai/artifact/6422ryassUbZBNPVpK4CSm and belongs to Jeffrey. If it cannot be opened, this folder counts.

## Master app

| Board | Shows | Size |
| --- | --- | --- |
| [EdgeS1b](boards/EdgeS1b.html), [picture](pictures/EdgeS1b.png) | The tip on eight screens · it stands in the bar itself, left of the icon, so it never covers the program | 1404 × 1200 |
| [EdgeS1w](boards/EdgeS1w.html), [picture](pictures/EdgeS1w.png) | Windows · first launch, the icon is hidden · the tip stands in the taskbar | 1536 × 864 |
| [EdgeS7](boards/EdgeS7.html), [picture](pictures/EdgeS7.png) | Esc · the first press closes whatever is open inside the window, the second closes the program; with nothing open, one press is enough | 1580 × 668 |
| [EdgeS8](boards/EdgeS8.html), [picture](pictures/EdgeS8.png) | Updates · every state | 800 × 564 |
| [EdgeS9](boards/EdgeS9.html), [picture](pictures/EdgeS9.png) | A source was opened from an answer · its window stands in front, and the program stays above all others | 1440 × 900 |
| [FilmMaster](boards/FilmMaster.html), [pictures](pictures/FilmMaster/) | Opening, Windows, right click, displays · 23 steps, click through them | 1860 × 1032 |
| | 1. First launch<br>2. Juno is default, dark<br>3. Juno is default, light<br>4. Math is first, so it opens, dark<br>5. Math is first, so it opens, light<br>6. After pressing 3<br>7. Six apps<br>8. Juno is default<br>9. File Converter<br>10. Settings<br>11. Typing, macOS<br>12. Graph open, macOS<br>13. Typing, Windows<br>14. Graph open, Windows<br>15. Right click on the icon<br>16. Clicked<br>17. After things finish<br>18. Windows, nothing running<br>19. What the library gives a developer for that block<br>20. An update was downloaded<br>21. Two displays<br>22. A small screen, 1366 × 768 at 125%<br>23. The same screen with the graph open | |
| [TrayOpen](boards/TrayOpen.html), [picture](pictures/TrayOpen.png) | Right click while the program is open · the panel stands in front, and the program stays open | 1440 × 900 |
| [TrayOpenWin](boards/TrayOpenWin.html), [picture](pictures/TrayOpenWin.png) | The same on Windows | 1536 × 864 |
| [WinGlassA](boards/WinGlassA.html), [picture](pictures/WinGlassA.png) | Background on Glass · the page behind shines through a little | 1536 × 864 |
| [WinGlassB](boards/WinGlassB.html), [picture](pictures/WinGlassB.png) | Background on Solid · the same color without anything behind it | 1536 × 864 |

## Settings

| Board | Shows | Size |
| --- | --- | --- |
| [EdgeS2a](boards/EdgeS2a.html), [picture](pictures/EdgeS2a.png) | Pointer on the keys · the area around them darkens | 680 × 612 |
| [EdgeS2b](boards/EdgeS2b.html), [picture](pictures/EdgeS2b.png) | App shortcut clicked · the next keys pressed replace it, Esc keeps the old one | 680 × 612 |
| [EdgeS2c](boards/EdgeS2c.html), [picture](pictures/EdgeS2c.png) | Another app already uses those keys · red, the old ones keep working | 680 × 612 |
| [EdgeS2d](boards/EdgeS2d.html), [picture](pictures/EdgeS2d.png) | Two seconds later · the old keys are back | 680 × 612 |
| [SettingsConverter](boards/SettingsConverter.html), [picture](pictures/SettingsConverter.png) | File Converter | 680 × 612 |
| [SettingsDeleteAll](boards/SettingsDeleteAll.html), [picture](pictures/SettingsDeleteAll.png) | General · Delete all pressed · the confirmation prompt | 680 × 612 |
| [SettingsFont](boards/SettingsFont.html), [picture](pictures/SettingsFont.png) | General · Font clicked · more than three choices open a list, each name in its own font | 680 × 612 |
| [SettingsGeneral](boards/SettingsGeneral.html), [picture](pictures/SettingsGeneral.png) | General | 680 × 612 |
| [SettingsGeneralEnd](boards/SettingsGeneralEnd.html), [picture](pictures/SettingsGeneralEnd.png) | General · scrolled to the end, the tabs stay | 680 × 612 |
| [SettingsHistNever](boards/SettingsHistNever.html), [picture](pictures/SettingsHistNever.png) | Math · never cleared | 680 × 612 |
| [SettingsHistTime](boards/SettingsHistTime.html), [picture](pictures/SettingsHistTime.png) | Math · cleared when the computer turns off, which includes a restart, a shutdown and an update · the darker box is gone | 680 × 612 |
| [SettingsJuno](boards/SettingsJuno.html), [picture](pictures/SettingsJuno.png) | Juno · no key yet | 680 × 612 |
| [SettingsJunoAddr](boards/SettingsJunoAddr.html), [picture](pictures/SettingsJunoAddr.png) | Juno · Other address clicked · Submit appears with the first character | 680 × 612 |
| [SettingsJunoEnd](boards/SettingsJunoEnd.html), [picture](pictures/SettingsJunoEnd.png) | Juno · scrolled to the end | 680 × 612 |
| [SettingsJunoKeyAsk](boards/SettingsJunoKeyAsk.html), [picture](pictures/SettingsJunoKeyAsk.png) | Juno · Submit pressed, the key fits more than one provider · only the probable ones are listed | 680 × 612 |
| [SettingsJunoKeyCheck](boards/SettingsJunoKeyCheck.html), [picture](pictures/SettingsJunoKeyCheck.png) | Juno · Submit pressed · the key is checked once with its provider | 680 × 612 |
| [SettingsJunoKeyDelete](boards/SettingsJunoKeyDelete.html), [picture](pictures/SettingsJunoKeyDelete.png) | Juno · × on a key · the confirmation prompt | 680 × 612 |
| [SettingsJunoKeyFree](boards/SettingsJunoKeyFree.html), [picture](pictures/SettingsJunoKeyFree.png) | Juno · a Gemini key is saved · its sentence stands under its own row | 680 × 612 |
| [SettingsJunoKeyFreeM](boards/SettingsJunoKeyFreeM.html), [picture](pictures/SettingsJunoKeyFreeM.png) | Juno · a Mistral key is saved · the sentence names Mistral | 680 × 612 |
| [SettingsJunoKeyOffline](boards/SettingsJunoKeyOffline.html), [picture](pictures/SettingsJunoKeyOffline.png) | Juno · no internet · the key stays, and Submit works again | 680 × 612 |
| [SettingsJunoKeyOther](boards/SettingsJunoKeyOther.html), [picture](pictures/SettingsJunoKeyOther.png) | Juno · Other pressed · every other provider in a list | 680 × 612 |
| [SettingsJunoKeyOtherPick](boards/SettingsJunoKeyOtherPick.html), [picture](pictures/SettingsJunoKeyOtherPick.png) | Juno · Claude chosen · it takes the place of Other, and the key is checked once | 680 × 612 |
| [SettingsJunoKeyRefused](boards/SettingsJunoKeyRefused.html), [picture](pictures/SettingsJunoKeyRefused.png) | Juno · rejected · the red line stands above the sentence | 680 × 612 |
| [SettingsJunoKeys](boards/SettingsJunoKeys.html), [picture](pictures/SettingsJunoKeys.png) | Juno · keys saved · Submit is gone | 680 × 612 |
| [SettingsJunoLocal](boards/SettingsJunoLocal.html), [picture](pictures/SettingsJunoLocal.png) | Juno · local models, found by themselves | 680 × 612 |
| [SettingsJunoLocalSign](boards/SettingsJunoLocalSign.html), [picture](pictures/SettingsJunoLocalSign.png) | Juno · not signed in to Ollama · the button stands in place of the switch | 680 × 612 |
| [SettingsJunoTyped](boards/SettingsJunoTyped.html), [picture](pictures/SettingsJunoTyped.png) | Juno · a key is pasted · Submit appears, nothing is checked yet | 680 × 612 |
| [SettingsLight](boards/SettingsLight.html), [picture](pictures/SettingsLight.png) | General · light | 680 × 612 |
| [SettingsMath](boards/SettingsMath.html), [picture](pictures/SettingsMath.png) | Math | 680 × 612 |
| [SettingsSolid](boards/SettingsSolid.html), [picture](pictures/SettingsSolid.png) | General · Background on Solid · the same color without anything behind it | 680 × 612 |
| [SettingsWin10](boards/SettingsWin10.html), [picture](pictures/SettingsWin10.png) | General on Windows 10 · always solid, so the row Background is missing | 680 × 612 |

## Juno

| Board | Shows | Size |
| --- | --- | --- |
| [EdgeJ10a](boards/EdgeJ10a.html), [picture](pictures/EdgeJ10a.png) | Pointer on the answer · copy, retry and fork appear under it | 500 × 668 |
| [EdgeJ10c](boards/EdgeJ10c.html), [picture](pictures/EdgeJ10c.png) | Pointer on the last question · copy and edit appear under it | 500 × 668 |
| [EdgeJ10d](boards/EdgeJ10d.html), [picture](pictures/EdgeJ10d.png) | Edit pressed · Send replaces the answer and deletes every later turn | 500 × 668 |
| [EdgeJ9c](boards/EdgeJ9c.html), [picture](pictures/EdgeJ9c.png) | Delete pressed · the confirmation prompt | 500 × 668 |
| [FilmChat](boards/FilmChat.html), [pictures](pictures/FilmChat/) | The chat · 20 steps, click through them | 1240 × 824 |
| | 1. Sent, nothing back yet<br>2. The model searches the web by itself<br>3. Stop pressed<br>4. Connection lost partway<br>5. API key rejected<br>6. Open settings clicked<br>7. Every failure and its button<br>8. Scrolled up in a long chat<br>9. A long question<br>10. A second selection in a chat with answers<br>11. Two selections before a question<br>12. Copied<br>13. Pointer on Fork<br>14. Fork clicked<br>15. Both chats in the menu<br>16. Pointer on a saved chat<br>17. Rename pressed<br>18. A formula and a table in an answer<br>19. Code<br>20. The same after a web search | |
| [FilmJuno](boards/FilmJuno.html), [pictures](pictures/FilmJuno/) | Juno on the screen · 15 steps, click through them | 1860 × 1032 |
| | 1. Selection just made, first time only<br>2. Pointer on the selection's ×<br>3. × clicked<br>4. Full-screen mode<br>5. Asking without a selection<br>6. Chat after a capture, dark<br>7. Chat after a capture, light<br>8. Name chats with AI on<br>9. Question sent<br>10. Local model<br>11. Connection lost<br>12. Chats button pressed<br>13. Temporary chat<br>14. Temporary chat in use<br>15. Settings button pressed | |
| [FilmSetup](boards/FilmSetup.html), [pictures](pictures/FilmSetup/) | First use · every step · click through it | 980 × 800 |
| | 1. First use of Juno<br>2. Allowed in System Settings<br>3. Opens again by itself at the next step; a pasted key shows its provider and brings Submit<br>4. A local model instead<br>5. No local model is running<br>6. Only for a model in Ollama<br>7. Last step done<br>8. Later the only key is removed<br>9. No permission is needed, so the list starts with the model<br>10. A local model instead<br>11. Only for a model in Ollama<br>12. macOS has not allowed Screen Recording<br>13. Allowed in System Settings | |
| [JunoBars](boards/JunoBars.html), [picture](pictures/JunoBars.png) | After release 1 · bars **After release 1.** | 500 × 668 |
| [JunoBox](boards/JunoBox.html), [picture](pictures/JunoBox.png) | A selection being drawn · window, pill and app buttons are hidden until the mouse is released | 1440 × 900 |
| [JunoCiteA](boards/JunoCiteA.html), [picture](pictures/JunoCiteA.png) | Citations · pointer on the quiet line: the list shows; it leaves with the pointer | 820 × 668 |
| [JunoDiagram](boards/JunoDiagram.html), [picture](pictures/JunoDiagram.png) | After release 1 · a diagram **After release 1.** | 500 × 668 |
| [JunoDraft](boards/JunoDraft.html), [picture](pictures/JunoDraft.png) | Back in a chat · its unsent question is still there | 500 × 668 |
| [JunoEffortOff](boards/JunoEffortOff.html), [picture](pictures/JunoEffortOff.png) | A model without effort levels · Effort is off | 500 × 668 |
| [JunoForkTemp](boards/JunoForkTemp.html), [picture](pictures/JunoForkTemp.png) | Fork pressed in a temporary chat · the confirmation prompt | 500 × 668 |
| [JunoForkTempDone](boards/JunoForkTempDone.html), [picture](pictures/JunoForkTempDone.png) | Fork pressed · a normal, saved chat | 500 × 668 |
| [JunoGoogle](boards/JunoGoogle.html), [picture](pictures/JunoGoogle.png) | Only with Gemini · Google asks for its search suggestions under the answer | 500 × 668 |
| [JunoInterrupted](boards/JunoInterrupted.html), [picture](pictures/JunoInterrupted.png) | The program was quit during an answer · the chat shows this when Juno opens again | 500 × 668 |
| [JunoKeyGone](boards/JunoKeyGone.html), [picture](pictures/JunoKeyGone.png) | The key of this chat was deleted · the name turns red at once, and Send is off until a model is chosen | 500 × 668 |
| [JunoLocalDown](boards/JunoLocalDown.html), [picture](pictures/JunoLocalDown.png) | Its program was closed · Retry | 500 × 668 |
| [JunoLocalMenu](boards/JunoLocalMenu.html), [picture](pictures/JunoLocalMenu.png) | Clicked · the models found on this computer, no effort | 500 × 668 |
| [JunoLocalOff](boards/JunoLocalOff.html), [picture](pictures/JunoLocalOff.png) | No internet · a local model keeps working, only its web search stops | 500 × 668 |
| [JunoLocalText](boards/JunoLocalText.html), [picture](pictures/JunoLocalText.png) | A model that reads only text · selecting is off | 500 × 668 |
| [JunoLoop](boards/JunoLoop.html), [picture](pictures/JunoLoop.png) | Failures with a fix · the button turns into Retry after it is pressed, and back when it fails again | 1440 × 288 |
| [JunoModeOff](boards/JunoModeOff.html), [picture](pictures/JunoModeOff.png) | The active mode clicked, or a click without dragging · the mode is off; this tip shows once | 500 × 668 |
| [JunoModel](boards/JunoModel.html), [picture](pictures/JunoModel.png) | Model menu · 1. Search and providers first, effort below | 1440 × 900 |
| [JunoModelEffort](boards/JunoModelEffort.html), [picture](pictures/JunoModelEffort.png) | Effort chosen · its levels open the same way | 1440 × 900 |
| [JunoModelGone](boards/JunoModelGone.html), [picture](pictures/JunoModelGone.png) | The provider removed the model · the question fails once, and the button opens the selector | 500 × 668 |
| [JunoModelList](boards/JunoModelList.html), [picture](pictures/JunoModelList.png) | 2. A provider chosen · its models open outward, the first part stays in place | 1440 × 900 |
| [JunoModelSearch](boards/JunoModelSearch.html), [picture](pictures/JunoModelSearch.png) | Typing in the search · every provider at once, its name on the right | 1440 × 900 |
| [JunoModelWin](boards/JunoModelWin.html), [picture](pictures/JunoModelWin.png) | Windows · no room on the right, so the models open to the left | 1536 × 864 |
| [JunoPlot](boards/JunoPlot.html), [picture](pictures/JunoPlot.png) | After release 1 · a plot; the pointer reads a value **After release 1.** | 500 × 668 |
| [JunoPlotBig](boards/JunoPlotBig.html), [picture](pictures/JunoPlotBig.png) | After release 1 · Enlarge pressed · it fills the chat window **After release 1.** | 500 × 668 |
| [JunoPlotFail](boards/JunoPlotFail.html), [picture](pictures/JunoPlotFail.png) | After release 1 · it cannot be drawn · its text stays readable **After release 1.** | 500 × 668 |
| [JunoPlotMath](boards/JunoPlotMath.html), [picture](pictures/JunoPlotMath.png) | After release 1 · functions; one button opens them in Math **After release 1.** | 500 × 668 |
| [JunoPlotWait](boards/JunoPlotWait.html), [picture](pictures/JunoPlotWait.png) | After release 1 · the plot is still arriving; its space is already taken **After release 1.** | 500 × 668 |
| [JunoQueue](boards/JunoQueue.html), [picture](pictures/JunoQueue.png) | 2. Return pressed twice · both questions stand in the chat like sent ones, with Send now and × | 500 × 668 |
| [JunoQueueNow](boards/JunoQueueNow.html), [picture](pictures/JunoQueueNow.png) | 3. Pointer on Send now | 500 × 668 |
| [JunoQueueSent](boards/JunoQueueSent.html), [picture](pictures/JunoQueueSent.png) | 4. Send now pressed · the running answer stops and keeps its text | 500 × 668 |
| [JunoQueueStop](boards/JunoQueueStop.html), [picture](pictures/JunoQueueStop.png) | 5. An answer failed · the queue waits until Retry works or Send now is pressed | 500 × 668 |
| [JunoQueueType](boards/JunoQueueType.html), [picture](pictures/JunoQueueType.png) | Queue · 1. Typing while an answer runs: Send and Stop are both there | 500 × 668 |
| [JunoRetry](boards/JunoRetry.html), [picture](pictures/JunoRetry.png) | Pointer on Retry of an earlier answer | 500 × 668 |
| [JunoRetryDone](boards/JunoRetryDone.html), [picture](pictures/JunoRetryDone.png) | Pressed · that answer and everything after it is deleted | 500 × 668 |

## Math

| Board | Shows | Size |
| --- | --- | --- |
| [EdgeM5](boards/EdgeM5.html), [picture](pictures/EdgeM5.png) | A slow solve · three dots after 100 ms, it gives up after 10 s and solves again when the row is edited | 500 × 572 |
| [FilmColumns](boards/FilmColumns.html), [pictures](pictures/FilmColumns/) | After release 1 · adding and deleting a column as in Desmos · click through it **After release 1.** | 920 × 704 |
| | 1. Empty heading clicked<br>2. Y₂ typed<br>3. Return pressed<br>4. Heading y₂ clicked<br>5. Backspace until it is empty<br>6. Backspace once more | |
| [FilmMath](boards/FilmMath.html), [pictures](pictures/FilmMath/) | Rows, answers and sliders · 26 steps, click through them | 1420 × 952 |
| | 1. First open<br>2. Clicked outside the row<br>3. Typing in a row, dark<br>4. Typing in a row, light<br>5. Copying an answer, dark<br>6. Copying an answer, light<br>7. k has no definition above row 1<br>8. Focus on row 2<br>9. Slider pressed<br>10. Slider end clicked<br>11. Right end typed below the left end<br>12. Field left while red or empty<br>13. No solution, or every value<br>14. No value, very large and very small results<br>15. Inequality answers<br>16. Longer than the row<br>17. Four lines pasted from a website<br>18. Unfinished rows<br>19. An equation with two roots<br>20. 2x typed below<br>21. + 1 typed<br>22. Equation above changed<br>23. sin(10x) = 0<br>24. Graph icon clicked<br>25. Graph open<br>26. Slider held down | |
| [MathAdd](boards/MathAdd.html), [picture](pictures/MathAdd.png) | After release 1 · + opens a menu: a row, a table, and later a note **After release 1.** | 500 × 572 |
| [MathFit](boards/MathFit.html), [picture](pictures/MathFit.png) | After release 1 · Line chosen · a new row with its values; a click copies one **After release 1.** | 902 × 572 |
| [MathFitFew](boards/MathFitFew.html), [picture](pictures/MathFitFew.png) | After release 1 · one point cannot give a line **After release 1.** | 500 × 572 |
| [MathFitMenu](boards/MathFitMenu.html), [picture](pictures/MathFitMenu.png) | After release 1 · Fit a curve pressed · seven kinds **After release 1.** | 902 × 572 |
| [MathList](boards/MathList.html), [picture](pictures/MathList.png) | A typed list answers with a list · one box, a click copies the whole list; a long one scrolls inside its box; row 4 is row 3 scrolled to its end | 500 × 572 |
| [MathTable](boards/MathTable.html), [picture](pictures/MathTable.png) | After release 1 · typing into a table; the empty row and column make it larger **After release 1.** | 500 × 572 |
| [MathTableGraph](boards/MathTableGraph.html), [picture](pictures/MathTableGraph.png) | After release 1 · the points stand in the graph, and one button fits a curve **After release 1.** | 902 × 572 |
| [MathTableMore](boards/MathTableMore.html), [picture](pictures/MathTableMore.png) | After release 1 · a calculated column, and a long table that scrolls inside **After release 1.** | 500 × 572 |
| [MathWide](boards/MathWide.html), [picture](pictures/MathWide.png) | 50 typed for k · only the passed end moves, so that the new value stands in the middle | 500 × 572 |
| [RootsBelow](boards/RootsBelow.html), [picture](pictures/RootsBelow.png) | Rows below · each operation is applied to every root | 500 × 572 |
| [RootsOne](boards/RootsOne.html), [picture](pictures/RootsOne.png) | Several roots · one box each; a click copies only that root | 500 × 572 |

## Graph

| Board | Shows | Size |
| --- | --- | --- |
| [GraphCurves](boards/GraphCurves.html), [picture](pictures/GraphCurves.png) | 1. The graph icon of a row has the color of its curve | 902 × 572 |
| [GraphHide](boards/GraphHide.html), [picture](pictures/GraphHide.png) | 2. Icon clicked · the curve hides, the icon turns gray | 902 × 572 |
| [GraphImplicit](boards/GraphImplicit.html), [picture](pictures/GraphImplicit.png) | 8. Equations that are not y = … | 902 × 572 |
| [GraphMove](boards/GraphMove.html), [picture](pictures/GraphMove.png) | 7. Slider held · the curve follows it | 902 × 572 |
| [GraphPoints](boards/GraphPoints.html), [picture](pictures/GraphPoints.png) | 4. Row in focus · its zeros, turning points and crossings; a click on one copies it | 902 × 572 |
| [GraphRoots](boards/GraphRoots.html), [picture](pictures/GraphRoots.png) | Endless roots · each one is a line; a click on its point copies it | 902 × 572 |
| [GraphShade](boards/GraphShade.html), [picture](pictures/GraphShade.png) | 6. Inequalities · dashed when the edge is not included | 902 × 572 |
| [GraphSolve](boards/GraphSolve.html), [picture](pictures/GraphSolve.png) | 9. Two equations · the answer in the rows is the crossing in the graph | 902 × 572 |
| [GraphTrace](boards/GraphTrace.html), [picture](pictures/GraphTrace.png) | 3. Pointer on a curve · its point and coordinates | 902 × 572 |
| [GraphZoom](boards/GraphZoom.html), [picture](pictures/GraphZoom.png) | 5. Zoomed in · + and −, or scroll at the pointer; drag moves, the house goes back | 902 × 572 |

## File Converter

| Board | Shows | Size |
| --- | --- | --- |
| [ConvFull](boards/ConvFull.html), [picture](pictures/ConvFull.png) | Disk full · the button opens the storage page of the system | 640 × 439 |
| [ConvGone](boards/ConvGone.html), [picture](pictures/ConvGone.png) | Folder not found · the message keeps its place at the bottom, and the files scroll above it | 640 × 439 |
| [ConvLocked](boards/ConvLocked.html), [picture](pictures/ConvLocked.png) | Start without the password · the locked file is skipped | 640 × 439 |
| [ConvMany](boards/ConvMany.html), [picture](pictures/ConvMany.png) | Start pressed · more than 20 files or 500 MB would be made | 640 × 439 |
| [ConvPassword](boards/ConvPassword.html), [picture](pictures/ConvPassword.png) | Wrong password · red, with the reason under the field | 640 × 439 |
| [ConvSame](boards/ConvSame.html), [picture](pictures/ConvSame.png) | Mixed images to PNG, done · sketch.png was already PNG: skipped, and its row is normal again | 640 × 439 |
| [ConvScenarios](boards/ConvScenarios.html), [picture](pictures/ConvScenarios.png) | Input scenarios · the output types each one gets, under the line: More options | 1440 × 1140 |
| [ConvSpace](boards/ConvSpace.html), [picture](pictures/ConvSpace.png) | Start pressed · the estimate does not fit on the disk | 640 × 439 |
| [ConvTexts](boards/ConvTexts.html), [picture](pictures/ConvTexts.png) | Every message in a box or a row | 634 × 640 |
| [FilmConv](boards/FilmConv.html), [pictures](pictures/FilmConv/) | File Converter · 23 steps, click through them | 1140 × 790 |
| | 1. Empty<br>2. A folder held over the window<br>3. Folder dropped<br>4. Nothing that can be converted is held over it<br>5. The same file dropped again<br>6. A file that does not match<br>7. A locked PDF<br>8. Files added<br>9. Type chosen<br>10. Every file is already a PNG<br>11. Converting<br>12. While converting only Stop works<br>13. Twelve files<br>14. Stopped<br>15. Stopped, then another type picked<br>16. A file held over the box while converting<br>17. Dropped<br>18. Done<br>19. Done, light<br>20. The names already exist<br>21. A damaged file<br>22. The same files converted to a second type<br>23. Two files added after Done | |

## Components

| Board | Shows | Size |
| --- | --- | --- |
| [ComponentsDark](boards/ComponentsDark.html), [picture](pictures/ComponentsDark.png) | Components · dark | 1440 × 5890 |
| [ComponentsLight](boards/ComponentsLight.html), [picture](pictures/ComponentsLight.png) | Components · light | 1440 × 5890 |
| [FocusKeys](boards/FocusKeys.html), [picture](pictures/FocusKeys.png) | Keyboard focus · Tab goes in reading order; the ring shows only while the keyboard is used | 800 × 330 |
| [FocusTab](boards/FocusTab.html), [picture](pictures/FocusTab.png) | Tab goes through the options of a setting, and Return chooses one | 832 × 700 |
| [PromptAll](boards/PromptAll.html), [picture](pictures/PromptAll.png) | Confirmation prompt · every place that uses it | 1120 × 400 |

## Tooltips

| Board | Shows | Size |
| --- | --- | --- |
| [FilmTips](boards/FilmTips.html), [pictures](pictures/FilmTips/) | Tooltips in use · click through it | 1240 × 800 |
| | 1. Juno<br>2. Pointer on a file that does not match<br>3. Pointer on a file already in the type<br>4. Pointer on a shortened name | |
| [TipRules](boards/TipRules.html), [picture](pictures/TipRules.png) | The two kinds, where they go, and every text | 1440 × 941 |

## Use-case flows

| Board | Shows | Size |
| --- | --- | --- |
| [FlowConv](boards/FlowConv.html), [pictures](pictures/FlowConv/) | File Converter · four use cases | 1860 × 1032 |
| | 1. iPhone photos are HEIC, Canvas wants JPG; pressed 3<br>2. Dragging the photos in from Finder<br>3. Files added, type menu open, pointer on JPG<br>4. JPG chosen, pointer on Start<br>5. Converting<br>6. Done, pointer on Show in Downloads<br>7. The JPGs uploaded to the assignment<br>8. An MP3 slipped in<br>9. Done<br>10. Chapters added, pointer on M4A<br>11. Converting<br>12. Stopped<br>13. More options open, pointer on GIF<br>14. Done, pointer on Clear all<br>15. Cleared | |
| [FlowJuno](boards/FlowJuno.html), [pictures](pictures/FlowJuno/) | Juno · five use cases | 1860 × 1032 |
| | 1. Reading the page, pointer on the menu bar icon<br>2. Summoned<br>3. Dragging a box over the figure and its caption<br>4. Released<br>5. Question typed<br>6. Sent<br>7. Answer done, follow-up typed<br>8. Model menu<br>9. Box clicked again<br>10. Freeform chosen, drawing around the figure<br>11. The model searched the web by itself<br>12. Screen mode<br>13. The display was selected, asked about and answered on the built-in display<br>14. Ghost pressed<br>15. Auto-upload off<br>16. Uploaded and answered; × ends the temporary chat<br>17. Chats menu<br>18. Settings, scrolled down<br>19. Back in the chat, pointer on close<br>20. No selection<br>21. Answered<br>22. New chat | |
| [FlowMath](boards/FlowMath.html), [pictures](pictures/FlowMath/) | Math · three use cases | 1860 × 1032 |
| | 1. Summoned and pressed 2<br>2. Typing<br>3. Equation finished<br>4. Pointer on the second root<br>5. Clicked<br>6. Pasted into the answer box at full precision<br>7. a/b pressed<br>8. Pointer on close<br>9. Opened again<br>10. Settings › Math<br>11. Range formula typed before a is defined<br>12. Suggestion pressed<br>13. The right end clicked and changed to 90<br>14. Slider at 40<br>15. Dragging to 45<br>16. Trajectory typed, list scrolled, graph open<br>17. Balance after 10 years<br>18. Solving for the doubling time<br>19. A system across two rows<br>20. Pointer on a row's delete<br>21. Row deleted, pointer on Undo<br>22. Clear all | |

## Movements

| Board | Shows | Size |
| --- | --- | --- |
| [AnimAll](boards/AnimAll.html), [picture](pictures/AnimAll.png) | The whole program · click anything | 1440 × 900 |
| [AnimConv](boards/AnimConv.html), [picture](pictures/AnimConv.png) | File Converter · click a movement to play it | 1350 × 782 |
| [AnimJuno](boards/AnimJuno.html), [picture](pictures/AnimJuno.png) | Juno · click a movement to play it | 1350 × 1030 |
| [AnimLoading](boards/AnimLoading.html), [picture](pictures/AnimLoading.png) | Loading · only the three dots are used | 1320 × 868 |
| [AnimMaster](boards/AnimMaster.html), [picture](pictures/AnimMaster.png) | Program · click a movement to play it | 1350 × 782 |
| [AnimMath](boards/AnimMath.html), [picture](pictures/AnimMath.png) | Math · click a movement to play it | 1350 × 782 |
| [AnimSettings](boards/AnimSettings.html), [picture](pictures/AnimSettings.png) | Settings · click a movement to play it | 1350 × 782 |

## Themes and fonts

| Board | Shows | Size |
| --- | --- | --- |
| [FilmThemes](boards/FilmThemes.html), [pictures](pictures/FilmThemes/) | Themes and accent colors · click through it | 920 × 704 |
| | 1. Orange, dark<br>2. Blue, dark<br>3. Violet, dark<br>4. Rose, dark<br>5. Orange, light<br>6. Blue, light<br>7. Violet, light<br>8. Rose, light | |
| [FontsMath](boards/FontsMath.html), [picture](pictures/FontsMath.png) | Math font · the choices | 1440 × 754 |
| [FontsUI](boards/FontsUI.html), [picture](pictures/FontsUI.png) | Interface font · the choices | 1440 × 744 |

## Library (later)

| Board | Shows | Size |
| --- | --- | --- |
| [LibActivity](boards/LibActivity.html), [picture](pictures/LibActivity.png) | The tab of an app · what it did in the last seven days **After release 1.** | 680 × 620 |
| [LibAdded](boards/LibAdded.html), [picture](pictures/LibAdded.png) | 2. It stands in the list like the others, and only outside apps have × **After release 1.** | 680 × 620 |
| [LibApp](boards/LibApp.html), [picture](pictures/LibApp.png) | 3. The app is open in the same window **After release 1.** | 440 × 404 |
| [LibAsk](boards/LibAsk.html), [picture](pictures/LibAsk.png) | 1. An app by another developer is added · the prompt names its access **After release 1.** | 680 × 612 |
| [LibAskMore](boards/LibAskMore.html), [picture](pictures/LibAskMore.png) | An app that needs more · the prompt names everything it does by itself **After release 1.** | 680 × 612 |
| [LibBackground](boards/LibBackground.html), [picture](pictures/LibBackground.png) | The program is closed · the time beside the icon, a notification with buttons, and a small window that stays **After release 1.** | 1120 × 520 |
| [LibCalendar](boards/LibCalendar.html), [picture](pictures/LibCalendar.png) | A calendar · before signing in, and after it **After release 1.** | 840 × 432 |
| [LibCards](boards/LibCards.html), [picture](pictures/LibCards.png) | A study app · formulas come from the shared parts **After release 1.** | 440 × 492 |
| [LibMic](boards/LibMic.html), [picture](pictures/LibMic.png) | An app records · the red point is drawn by the program **After release 1.** | 440 × 376 |
| [LibParts](boards/LibParts.html), [picture](pictures/LibParts.png) | Further shared parts · every app uses the same ones **After release 1.** | 1104 × 508 |
| [LibSettings](boards/LibSettings.html), [picture](pictures/LibSettings.png) | 4. Its tab · its own settings, then access and version **After release 1.** | 680 × 620 |
| [LibSettingsMore](boards/LibSettingsMore.html), [picture](pictures/LibSettingsMore.png) | Its tab · each access can be turned off, also what assistants may do **After release 1.** | 680 × 620 |
| [LibStopped](boards/LibStopped.html), [picture](pictures/LibStopped.png) | The app failed · the program and the other apps keep running **After release 1.** | 440 × 404 |
| [LibStore](boards/LibStore.html), [picture](pictures/LibStore.png) | Later · the marketplace, a first idea **After release 1.** | 680 × 612 |
| [LibTimer](boards/LibTimer.html), [picture](pictures/LibTimer.png) | A timer is running · the ring and the large number are new shared parts **After release 1.** | 400 × 481 |
| [LibTools](boards/LibTools.html), [picture](pictures/LibTools.png) | Juno uses the calendar app · a change always asks first **After release 1.** | 500 × 676 |
| [LibUpdate](boards/LibUpdate.html), [picture](pictures/LibUpdate.png) | An update wants more access · nothing changes until Allow **After release 1.** | 680 × 620 |
