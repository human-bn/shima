# Designs

This tab lists every board of the [design canvas](https://claude.ai/artifact/6422ryassUbZBNPVpK4CSm). It says what each one shows, which rules it belongs to, and in which round it is built. A board without a row here would be a mistake.

## How to read the boards

- **A board** shows one state of one window. Everything on it counts: position, size, color and words.
- **A film** (Film… and Flow…) holds many states. Its list on the left names the steps, and a click opens one. The numbers below are those steps, counted from the top. The white circle in a film shows where to click, and it is not a part of the program.
- **A movement** (Anim…) can be played. It decides how long something moves and in which way.
- Most boards are dark with orange as the accent. The light theme follows from the table of colors in Shared parts, and FilmThemes and ComponentsLight show it. The gray background, the web pages and the papers behind the windows only show where a window stands. They are never built.
- If a board and a rule disagree, Claude Code stops at that point and reports it. In every other case it copies the board exactly (SR13).

## Master app

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [FilmMaster](../../design/pictures/FilmMaster/), step 1 | The first launch with the tip and the setup of Juno | A59 to A62 | 3 |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 2 to 6 | Each app opening first, in dark and light. Round 1 uses the pictures of steps 2 and 8. | A13, A17 to A23, A26 | 2 |
| [FilmMaster](../../design/pictures/FilmMaster/), step 7 | Six apps in the strip that scrolls. It is not built in release 1. | A25, S17 | Later |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 8 and 9 | Windows: app buttons at the bottom, the window above them | A27, A29 | 2 |
| [FilmMaster](../../design/pictures/FilmMaster/), step 10 | Windows: settings in the same place | A27, A66 | 3 |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 11 and 13 | Math over a web page on both systems | A26, A27 | 6 |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 12 and 14 | The same with the graph open | A28, GR1, GR11 | 7 |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 15 to 18 | The right-click panel while work runs, after it, and empty on Windows | A51, A56 to A58 | 3 |
| [FilmMaster](../../design/pictures/FilmMaster/), step 19 | The parts from which an app builds its details in the panel | A89 | 3 |
| [FilmMaster](../../design/pictures/FilmMaster/), step 20 | An update is ready and installs on Restart | A83 | 3 |
| [FilmMaster](../../design/pictures/FilmMaster/), steps 21 and 22 | Two displays, and a small display | A9, A31, A33 | 2 |
| [FilmMaster](../../design/pictures/FilmMaster/), step 23 | The open graph on a small display | A32, GR11 | 7 |
| [EdgeS1b](../../design/pictures/EdgeS1b.png) | The tip of the first launch on eight screens. Round 10 tests it again. | A60, A61 | 3 |
| [EdgeS1w](../../design/pictures/EdgeS1w.png) | The same tip when Windows hides the icon. Round 10 tests it again. | A30, A60 | 3 |
| [EdgeS7](../../design/pictures/EdgeS7.png) | What each press of Esc closes | S1, logic diagram 2 | 2 |
| [EdgeS8](../../design/pictures/EdgeS8.png) | Every state of an update in settings | A79 to A85, S10 | 3 |
| [EdgeS9](../../design/pictures/EdgeS9.png) | A browser window that a link of the program opened stands in front | A38, S6 | 9 |
| [TrayOpen](../../design/pictures/TrayOpen.png) | The right-click panel in front of the open program, macOS | A52, A53, B5 | 3 |
| [TrayOpenWin](../../design/pictures/TrayOpenWin.png) | The same on Windows | A52, A53, B5 | 3 |
| [WinGlassA](../../design/pictures/WinGlassA.png) | The background Glass on Windows 11 | A75, A76, B2 | 1, 3 |
| [WinGlassB](../../design/pictures/WinGlassB.png) | The background Solid, which Windows 10 always has | A75, A100, B2 | 1, 3 |
| [AnimMaster](../../design/boards/AnimMaster.html) | Opening, changing the app, closing, the ring of the keyboard, the panel. “More than four apps” is not built. | A12, A19, S16, SR7 | 2, 3 |
| [AnimLoading](../../design/boards/AnimLoading.html) | Several loading movements. Only the three dots are used. | SR7 | 2 |
| [AnimAll](../../design/boards/AnimAll.html) | The whole program at once, for trying it out | SR7 | 12 |

## Shared parts

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [ComponentsDark](../../design/pictures/ComponentsDark.png) | Every button, field, list and switch in every state, dark | SR2, SR5, SR6, SR11 | 2 |
| [ComponentsLight](../../design/pictures/ComponentsLight.png) | The same, light | SR2, SR5, SR6, SR11 | 2 |
| [FilmThemes](../../design/pictures/FilmThemes/) | Steps 1 to 4 dark and 5 to 8 light, each with the four accent colors. The other curves never repeat the accent. | A68, SR1, SR3 | 3 |
| [FocusKeys](../../design/pictures/FocusKeys.png) | The ring that shows the button for Return | S16, SR6 | 2 |
| [FocusTab](../../design/pictures/FocusTab.png) | Tab inside the options of a setting | S16 | 3 |
| [PromptAll](../../design/pictures/PromptAll.png) | The one confirmation prompt in all six places | J11, SR8 | 3 |
| [TipRules](../../design/pictures/TipRules.png) | The two kinds of tooltips and every text | SR9 | 3 |
| [FilmTips](../../design/pictures/FilmTips/), step 1 | The tip after the first selection | JR8, SR9 | 8 |
| [FilmTips](../../design/pictures/FilmTips/), steps 2 to 4 | Labels on files that are skipped or have a long name | CR6, CR12, SR9 | 11 |
| [FontsUI](../../design/pictures/FontsUI.png) | The interface in each font of the setting | A68, SR4 | 3 |
| [FontsMath](../../design/pictures/FontsMath.png) | The rows in each of the six math fonts | MR42, SR4 | 6 |

## Settings

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [SettingsGeneral](../../design/pictures/SettingsGeneral.png) | The tab General from its top | A66 to A69 | 3 |
| [SettingsGeneralEnd](../../design/pictures/SettingsGeneralEnd.png) | The same tab at its end, with the red button Delete all (A103) | A70, A71 | 3 |
| [SettingsDeleteAll](../../design/pictures/SettingsDeleteAll.png) | The prompt after a click on Delete all. | A103 to A105, SR8 | 3 |
| [SettingsLight](../../design/pictures/SettingsLight.png) | The tab General in light | A68 | 3 |
| [SettingsSolid](../../design/pictures/SettingsSolid.png) | Background on Solid | A75, B2 | 3 |
| [SettingsWin10](../../design/pictures/SettingsWin10.png) | The tab General on Windows 10, without the row Background | A100, B2 | 3 |
| [SettingsFont](../../design/pictures/SettingsFont.png) | The list of fonts is open | A68 | 3 |
| [EdgeS2a](../../design/pictures/EdgeS2a.png) | The pointer stands on the shortcut | A72 | 3 |
| [EdgeS2b](../../design/pictures/EdgeS2b.png) | The field waits for new keys | A72 | 3 |
| [EdgeS2c](../../design/pictures/EdgeS2c.png) | Another program already uses the keys | A73, A74, S4 | 3 |
| [EdgeS2d](../../design/pictures/EdgeS2d.png) | Two seconds later, the old keys are back | A73, S4 | 3 |
| [SettingsJuno](../../design/pictures/SettingsJuno.png) | Juno without a key | J14 | 9 |
| [SettingsJunoTyped](../../design/pictures/SettingsJunoTyped.png) | A key is typed, and Submit appears | J15 | 9 |
| [SettingsJunoKeyCheck](../../design/pictures/SettingsJunoKeyCheck.png) | The key is being checked | JR61 | 9 |
| [SettingsJunoKeyRefused](../../design/pictures/SettingsJunoKeyRefused.png) | The provider refused the key | J14, J15 | 9 |
| [SettingsJunoKeyOffline](../../design/pictures/SettingsJunoKeyOffline.png) | No internet while a key is checked. The key stays in the field. | J24 | 9 |
| [SettingsJunoKeyAsk](../../design/pictures/SettingsJunoKeyAsk.png) | The key fits several providers | JR60 | 9 |
| [SettingsJunoKeyOther](../../design/pictures/SettingsJunoKeyOther.png) | Other is pressed, and all providers are listed | JR60 | 9 |
| [SettingsJunoKeyOtherPick](../../design/pictures/SettingsJunoKeyOtherPick.png) | One of them is chosen and checked | JR60, JR61 | 9 |
| [SettingsJunoKeys](../../design/pictures/SettingsJunoKeys.png) | Three saved keys | JR59 | 9 |
| [SettingsJunoKeyFree](../../design/pictures/SettingsJunoKeyFree.png) | The sentence under a Gemini key | B4 | 9 |
| [SettingsJunoKeyFreeM](../../design/pictures/SettingsJunoKeyFreeM.png) | The sentence under a Mistral key | B4 | 9 |
| [SettingsJunoKeyDelete](../../design/pictures/SettingsJunoKeyDelete.png) | The prompt before a key is deleted | J11, J12 | 9 |
| [SettingsJunoEnd](../../design/pictures/SettingsJunoEnd.png) | The end of the tab, with the settings for selections | JR9, JR10, J23 | 8 |
| [SettingsJunoLocal](../../design/pictures/SettingsJunoLocal.png) | Local models that were found | JR63 | 10 |
| [SettingsJunoAddr](../../design/pictures/SettingsJunoAddr.png) | The address of another computer is typed | JR63 | 10 |
| [SettingsJunoLocalSign](../../design/pictures/SettingsJunoLocalSign.png) | Web search of a local model needs an account of Ollama | JR67 | 10 |
| [SettingsMath](../../design/pictures/SettingsMath.png) | The tab Math, cleared after a set time | MR39, MR41, MR42 | 6 |
| [SettingsHistTime](../../design/pictures/SettingsHistTime.png) | Cleared when the computer turns off | MR39, MR40, S2 | 6 |
| [SettingsHistNever](../../design/pictures/SettingsHistNever.png) | Never cleared | MR39, S2 | 6 |
| [SettingsConverter](../../design/pictures/SettingsConverter.png) | The tab File Converter | CR14, CR26, CR37 | 11 |
| [AnimSettings](../../design/boards/AnimSettings.html) | Every movement in settings | A66 to A70 | 3 |

## Juno

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [JunoBox](../../design/pictures/JunoBox.png) | A box is being drawn, and the program is hidden | JR3, JR6 | 8 |
| [JunoModeOff](../../design/pictures/JunoModeOff.png) | The mode is off, with the tip that shows once | JR7, JR8, J1 | 8 |
| [FilmJuno](../../design/pictures/FilmJuno/), steps 1 to 4 | After a selection, removing it, and the mode Screen on two displays | JR5, JR8, JR11, JR12 | 8 |
| [FilmJuno](../../design/pictures/FilmJuno/), steps 5 to 9, and 11 | Asking, answers in dark and light, names, New chat, no internet | JR20 to JR26, JR50, JR51 | 9 |
| [FilmJuno](../../design/pictures/FilmJuno/), step 10 | A local model, whose name stands in the message box | JR63, J17 | 10 |
| [FilmJuno](../../design/pictures/FilmJuno/), steps 12 to 15 | The menu of chats, temporary chats, settings | JR50, JR52, JR55, A66 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 1 to 3 | Waiting, searching, stopped | JR23, JR35 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 4 to 7 | Failures. Step 7 lists every message with its button. | JR46 to JR49 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 8 and 9 | A long chat and a long question | JR21, JR37 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 10 and 11 | Several selections | JR11 | 8 |
| [FilmChat](../../design/pictures/FilmChat/), steps 12 to 15 | Copy and Fork | JR41, JR42, JR45 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 16 and 17 | The two buttons of a saved chat, and renaming it | JR53 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), steps 18 and 19 | A formula, a table and code | JR38, JR42 | 9 |
| [FilmChat](../../design/pictures/FilmChat/), step 20 | A local model after a web search | JR40, JR67 | 10 |
| [JunoQueueType](../../design/pictures/JunoQueueType.png) | Typing while an answer runs | JR23, J21 | 9 |
| [JunoQueue](../../design/pictures/JunoQueue.png) | Two questions wait | JR23, J21 | 9 |
| [JunoQueueNow](../../design/pictures/JunoQueueNow.png) | The pointer stands on Send now | JR24 | 9 |
| [JunoQueueSent](../../design/pictures/JunoQueueSent.png) | After Send now: the old answer keeps its text | JR24 | 9 |
| [JunoQueueStop](../../design/pictures/JunoQueueStop.png) | An answer failed, and the queue waits | JR24 | 9 |
| [JunoLoop](../../design/pictures/JunoLoop.png) | A button that turns into Retry | JR47, J7 | 9 |
| [JunoKeyGone](../../design/pictures/JunoKeyGone.png) | The key of this chat was deleted | J12 | 9 |
| [JunoModelGone](../../design/pictures/JunoModelGone.png) | The provider removed the model | JR62, J25 | 9 |
| [JunoInterrupted](../../design/pictures/JunoInterrupted.png) | The program was quit during an answer | A16, A46, S8 | 9 |
| [JunoDraft](../../design/pictures/JunoDraft.png) | An unsent question is still there | JR25, J2 | 9 |
| [JunoRetry](../../design/pictures/JunoRetry.png) | The pointer stands on Retry of an earlier answer | JR43, J8 | 9 |
| [JunoRetryDone](../../design/pictures/JunoRetryDone.png) | After Retry: everything below is deleted | JR43, J8 | 9 |
| [EdgeJ10a](../../design/pictures/EdgeJ10a.png) | The buttons under an answer | JR41, J10 | 9 |
| [EdgeJ10c](../../design/pictures/EdgeJ10c.png) | The buttons under a question | JR41, J10 | 9 |
| [EdgeJ10d](../../design/pictures/EdgeJ10d.png) | A question is being edited | JR44, J9 | 9 |
| [JunoForkTemp](../../design/pictures/JunoForkTemp.png) | The prompt before a temporary chat is copied | JR45, J20 | 9 |
| [JunoForkTempDone](../../design/pictures/JunoForkTempDone.png) | The copy is a normal, saved chat | JR45, J20 | 9 |
| [EdgeJ9c](../../design/pictures/EdgeJ9c.png) | The prompt before a chat is deleted | JR53, J11 | 9 |
| [JunoCiteA](../../design/pictures/JunoCiteA.png) | The list of sources is open | JR40, J22 | 9 |
| [JunoGoogle](../../design/pictures/JunoGoogle.png) | The search suggestions of Google, close to the sources | JR65, JR68, W4 | 9 |
| [JunoModel](../../design/pictures/JunoModel.png) | The model selector is open | JR57 | 9 |
| [JunoModelList](../../design/pictures/JunoModelList.png) | The models of one provider | JR57 | 9 |
| [JunoModelEffort](../../design/pictures/JunoModelEffort.png) | The levels of effort | JR57, JR58 | 9 |
| [JunoModelSearch](../../design/pictures/JunoModelSearch.png) | Searching in all providers | JR57 | 9 |
| [JunoModelWin](../../design/pictures/JunoModelWin.png) | On Windows, the models open to the left | JR57 | 9 |
| [JunoLocalMenu](../../design/pictures/JunoLocalMenu.png) | The selector with local models | JR63, J17 | 10 |
| [JunoLocalText](../../design/pictures/JunoLocalText.png) | A model that reads only text | JR64, J16 | 10 |
| [JunoLocalOff](../../design/pictures/JunoLocalOff.png) | A local model without internet | JR26, J18 | 10 |
| [JunoLocalDown](../../design/pictures/JunoLocalDown.png) | The program of the local model is closed | J18 | 10 |
| [JunoEffortOff](../../design/pictures/JunoEffortOff.png) | A model without levels of effort | JR58, J19 | 9 |
| [FilmSetup](../../design/pictures/FilmSetup/), steps 1 to 8 | The first use on macOS | A62, A64, J13 | 3, 10 |
| [FilmSetup](../../design/pictures/FilmSetup/), steps 9 to 11 | The first use on Windows | A63 | 10 |
| [FilmSetup](../../design/pictures/FilmSetup/), steps 12 and 13 | The permission for the screen is missing | JR1, JR66, A64 | 8 |
| [AnimJuno](../../design/boards/AnimJuno.html) | Selecting, answering, menus | JR6, JR36, JR41 | 8, 9 |
| [FlowJuno](../../design/pictures/FlowJuno/), steps 1 to 9 | A figure in OpenStax, selected and asked about | JR1 to JR8, JR20 to JR24 | 8, 9 |
| [FlowJuno](../../design/pictures/FlowJuno/), steps 10 to 13 | Freeform in Wikipedia, and a whole display with a lecture | JR4, JR5, JR40 | 8, 9 |
| [FlowJuno](../../design/pictures/FlowJuno/), steps 14 to 19 | A temporary chat, and a selection that is adjusted before Upload | JR10, JR50, JR55 | 8, 9 |
| [FlowJuno](../../design/pictures/FlowJuno/), steps 20 to 22 | A question without a selection | JR20, JR22 | 9 |

## Math

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [FilmMath](../../design/pictures/FilmMath/), steps 1 to 4 | The first row, and typing in dark and light | MR1 to MR4 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), steps 5 and 6 | Copying an answer | MR35 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), steps 7 to 12 | An undefined letter, and sliders | MR17 to MR19 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), steps 13 to 17 | Special answers, long rows, pasted lines | MR7, MR12, MR32, MR33 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), step 18 | Unfinished rows | MR37 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), steps 19 to 23 | Several roots, and the rows below them | MR24 to MR26 | 6 |
| [FilmMath](../../design/pictures/FilmMath/), step 24 | The graph icon is clicked, and the graph shows the roots | GR9, M7 | 7 |
| [FilmMath](../../design/pictures/FilmMath/), steps 25 and 26 | The open graph, and a slider that is held | MR19, GR1, GR6 | 7 |
| [RootsOne](../../design/pictures/RootsOne.png) | One box for each root | MR25, M1, M7 | 6 |
| [RootsBelow](../../design/pictures/RootsBelow.png) | Rows that use several roots | MR26 | 6 |
| [MathList](../../design/pictures/MathList.png) | Lists, also a long one | MR36, M8 | 6 |
| [MathWide](../../design/pictures/MathWide.png) | A value beyond the end of its slider | MR20, M5 | 6 |
| [EdgeM5](../../design/pictures/EdgeM5.png) | A slow equation, from the dots to the end | MR27, M4 | 6 |
| [AnimMath](../../design/boards/AnimMath.html) | Rows that appear, move and leave | MR4, MR6 | 6 |
| [FlowMath](../../design/pictures/FlowMath/), steps 1 to 9 | An exercise of Khan Academy | MR3, MR25, MR34, MR35 | 6 |
| [FlowMath](../../design/pictures/FlowMath/), steps 10 to 16 | The range of a throw, with a slider. Only step 16 shows the graph. | MR17 to MR20, MR41 | 6, 7 |
| [FlowMath](../../design/pictures/FlowMath/), steps 17 to 22 | Interest, a system, deleting and Undo | MR8, MR9, MR22 | 6 |

## Graph

All of these boards belong to round 7. The rules GR1 to GR14 stand in the tab Graph plan.

| Board | What it shows | Rules |
| --- | --- | --- |
| [GraphCurves](../../design/pictures/GraphCurves.png) | Three curves in the colors of their rows | GR1, SR3 |
| [GraphHide](../../design/pictures/GraphHide.png) | A curve is hidden with its icon | GR1, M7 |
| [GraphTrace](../../design/pictures/GraphTrace.png) | Reading a value on a curve | GR2 |
| [GraphPoints](../../design/pictures/GraphPoints.png) | Zeros, turning point and crossings of the row in use | GR3 |
| [GraphZoom](../../design/pictures/GraphZoom.png) | Zoomed in with the three buttons | GR4 |
| [GraphShade](../../design/pictures/GraphShade.png) | Inequalities | GR5 |
| [GraphMove](../../design/pictures/GraphMove.png) | The curve follows the slider in the row above it | GR6, MR17 |
| [GraphImplicit](../../design/pictures/GraphImplicit.png) | A circle and an upright line | GR7 |
| [GraphSolve](../../design/pictures/GraphSolve.png) | A system and its crossing | GR8, MR22 |
| [GraphRoots](../../design/pictures/GraphRoots.png) | Endless roots as lines | GR9, M1 |

## File Converter

| Board | What it shows | Rules | Round |
| --- | --- | --- | --- |
| [FilmConv](../../design/pictures/FilmConv/), steps 1 to 7 | Adding files, folders, wrong files and a locked PDF | CR1 to CR9 | 11 |
| [FilmConv](../../design/pictures/FilmConv/), steps 8 to 10 | Choosing a type | CR11 to CR13 | 11 |
| [FilmConv](../../design/pictures/FilmConv/), steps 11 to 17 | Converting, stopping, dropping more files | CR16 to CR22 | 11 |
| [FilmConv](../../design/pictures/FilmConv/), steps 18 to 23 | Results, names that exist, a damaged file, a second type | CR25 to CR31, CR35 | 11 |
| [ConvScenarios](../../design/pictures/ConvScenarios.png) | The menu of types for nine sets of files | CR11 | 11 |
| [ConvTexts](../../design/pictures/ConvTexts.png) | Every message in the box and in a row of the results | CR2, CR3, CR25, SR10 | 11 |
| [ConvMany](../../design/pictures/ConvMany.png) | The prompt before many or large results | CR15, C1 | 11 |
| [ConvSpace](../../design/pictures/ConvSpace.png) | The prompt before a disk that is too small | CR15, C2 | 11 |
| [ConvFull](../../design/pictures/ConvFull.png) | The disk is full during the work | CR32, C5 | 11 |
| [ConvGone](../../design/pictures/ConvGone.png) | The folder is gone | CR32, C5 | 11 |
| [ConvPassword](../../design/pictures/ConvPassword.png) | A wrong password | CR9, C3 | 11 |
| [ConvLocked](../../design/pictures/ConvLocked.png) | A locked file is skipped, and the results say why | CR9, C3 | 11 |
| [ConvSame](../../design/pictures/ConvSame.png) | Skipped files are normal again | CR12, CR31, C4 | 11 |
| [AnimConv](../../design/boards/AnimConv.html) | Dropping, converting, finishing | CR16 to CR18 | 11 |
| [FlowConv](../../design/pictures/FlowConv/), steps 1 to 7 | Photos of an iPhone for Canvas | CR1, CR11, CR26, CR30 | 11 |
| [FlowConv](../../design/pictures/FlowConv/), steps 8 and 9 | A song slipped in between pictures | CR6, CR31 | 11 |
| [FlowConv](../../design/pictures/FlowConv/), steps 10 to 12 | An audio book, stopped and resumed | CR16, CR20 | 11 |
| [FlowConv](../../design/pictures/FlowConv/), steps 13 to 15 | A film as a GIF, then Clear all (CR36) | CR11, CR31 | 11 |

## After release 1

None of these boards may be built in release 1. The tabs Tables and plots and Library plan explain them.

| Board | What it shows | Rules |
| --- | --- | --- |
| [MathAdd](../../design/pictures/MathAdd.png) | The menu under +: a row, a table, and later a note | W9 |
| [MathTable](../../design/pictures/MathTable.png) | Typing into a table | MT1 to MT5 |
| [FilmColumns](../../design/pictures/FilmColumns/) | Adding and deleting a column, in six steps | MT23, MT24 |
| [MathTableMore](../../design/pictures/MathTableMore.png) | A calculated column and a long table | MT6, MT7 |
| [MathTableGraph](../../design/pictures/MathTableGraph.png) | Points in the graph | MT11 to MT13 |
| [MathFitMenu](../../design/pictures/MathFitMenu.png) | Seven kinds of curves | MT14 |
| [MathFit](../../design/pictures/MathFit.png) | A line through the points | MT15 to MT20 |
| [MathFitFew](../../design/pictures/MathFitFew.png) | Too few points | MT21, MT22 |
| [JunoPlot](../../design/pictures/JunoPlot.png) | A plot in an answer | JP1, JP4, JP5 |
| [JunoPlotMath](../../design/pictures/JunoPlotMath.png) | Functions, and the button to Math | JP7, JP10 |
| [JunoBars](../../design/pictures/JunoBars.png) | Bars | JP1 |
| [JunoDiagram](../../design/pictures/JunoDiagram.png) | Steps with arrows | JP1, JP9 |
| [JunoPlotWait](../../design/pictures/JunoPlotWait.png) | A plot that still arrives | JP3 |
| [JunoPlotFail](../../design/pictures/JunoPlotFail.png) | A picture that cannot be drawn | JP2, JP8 |
| [JunoPlotBig](../../design/pictures/JunoPlotBig.png) | A plot that fills the chat window | JP6 |
| [LibAsk](../../design/pictures/LibAsk.png), [LibAskMore](../../design/pictures/LibAskMore.png) | The prompt before an app is added, short and long | Access groups |
| [LibAdded](../../design/pictures/LibAdded.png) | The app stands in the list of settings | Marketplace |
| [LibApp](../../design/pictures/LibApp.png) | An app by another developer is open | L1 |
| [LibStopped](../../design/pictures/LibStopped.png) | An app failed | L107 |
| [LibSettings](../../design/pictures/LibSettings.png), [LibSettingsMore](../../design/pictures/LibSettingsMore.png) | The tab of an app, short and long | L108, access groups |
| [LibActivity](../../design/pictures/LibActivity.png) | What an app did | L86 |
| [LibUpdate](../../design/pictures/LibUpdate.png) | An update wants more access | Versions |
| [LibTimer](../../design/pictures/LibTimer.png) | A timer with the ring | L2, L13 |
| [LibBackground](../../design/pictures/LibBackground.png) | The program is closed, and an app still works | L7, L10, L11 |
| [LibCalendar](../../design/pictures/LibCalendar.png) | A calendar before and after signing in | L2, L32, L33 |
| [LibTools](../../design/pictures/LibTools.png) | Juno asks before it uses an app | L52 |
| [LibParts](../../design/pictures/LibParts.png) | Further shared parts | L2, L72 |
| [LibCards](../../design/pictures/LibCards.png) | A study app with formulas | L71 |
| [LibMic](../../design/pictures/LibMic.png) | An app that records | L19, L93 |
| [LibStore](../../design/pictures/LibStore.png) | A first idea of the marketplace | Marketplace |
