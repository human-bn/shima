# Prompts for Claude Code

This tab holds one prompt for each round. Jeffrey approved the whole plan on December 24, 2026. Each prompt is short, because the details stand in the other tabs and may exist only once.

## Before the first round

1. All tabs of this plan are saved as Markdown in the folder docs/plan of the repository.
2. All boards of the canvas are saved in the folder design, each as its original file with every exact value, and with a picture. A film has one picture for each step. The tab Designs says what each board shows and which rules belong to it.
3. The rules below are saved as CLAUDE.md, so that Claude Code reads them at the start of every session.
4. Jeffrey has decided the open points in the tab Open decisions. Only one is left: W10, the signatures for macOS and Windows, is decided after round 12. The name, the addresses for updates and the key for signing updates may stay placeholders until round 3.

Before each later round, both folders are replaced by the newest version. The prompt names every change of the plan since the round before.

Claude prepares these two folders and CLAUDE.md as one folder. Jeffrey only copies it into the empty repository.

## What Jeffrey provides, and when

| When | What |
| --- | --- |
| Before round 1 | A new, empty repository on GitHub. A Mac on which Claude Code works, and GitHub Actions or a Windows computer for the builds for Windows. |
| During round 1 | The computers of the tab Test plan, and up to three displays. A virtual machine may stand in for a missing computer, but its times do not count. He starts the test file on each computer and allows screen recording by hand. |
| After round 1 | The limit for the memory (A95), and a decision on every risk that does not hold |
| Before round 3 | The final name, or at least the final identifier of the program. A later change loses the screen recording permission, the stored keys and the saved data. Also two addresses for updates (B15), one of them on a domain of his own, and a safe copy of the key that signs updates. Without this key, no installed program can be updated. |
| Before round 9a | A Claude key with credit |
| Before round 9b | Keys for ChatGPT, Gemini and Mistral, a free Gemini key, and the approval of the costs of the tests JR16 and JR30 |
| Before round 10 | A computer with Ollama and LM Studio and a model that reads pictures, and an account at Ollama |
| Before round 11 | Original files from a phone, a camera, an action camera and a drone (CR38) |
| After round 11 | The final limits for the times of File Converter |
| Before round 12 | Every real computer of the tab Test plan |
| Before publishing | The signatures (W10), the check of the law in California, the logo, the website and the contact address |

## The rules for every round

```text
CLAUDE.md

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
```

## Round 1: base and measurements

```text
Goal: prove the risky parts before anything is built on them. Nothing in this round is final interface.

Read: Plan, Basics, Master app, Speed plan, Test plan, Juno (JR2, JR6, JR14, JR17), Math (MR11) and File Converter (CR24 and "Speed").
Boards: FilmMaster steps 2 and 8, WinGlassA, WinGlassB.

Build:
1. The project with Tauri 2, in the repository that already holds docs/plan, design and CLAUDE.md. It has Rust, TypeScript and React, the checks and the test entrance, and builds for macOS and Windows after every change. It holds the MIT license file and a list with the license of every library. It follows B8, B9, B11, B14 and B17 from the first day, stays on Tauri 2 and uses none of its unfinished features.
   It holds its own copy of MathQuill from Desmos (B10). Report its license and its exact version.
2. A transparent window that is built hidden, shown by the shortcut, and hidden again. It holds the pictures of FilmMaster steps 2 and 8, no real interface.
3. The selection layer as Basics describes it: one page for the display in use, and one more for each further display while a mode is on.
4. On Windows, the installer brings WebView2 if it is missing. Its reputation check and its crash reports are off.

Measure on every computer of the test plan:
- the time from the key to the first visible picture, with the window asleep and awake (A11, T1, T3)
- the memory and the processor while closed, with one, two and three displays (A95, A96)
- glass on macOS, and on Windows 11 with an own drawing layer for single shapes, each with frame times (A76, T4)
- clicks through the gaps of the window (A36)
- a picture of the screen without the own windows, and its time (JR14, JR17)
- opening over a program in full screen, and the keyboard before and after it (A8, A14, A41)
- the order of the windows after a link opens a browser (A38)
- the shortcut on macOS 14, 15.0, 15.1 and the newest version, and which taken keys the system reports (A73)
- one HEVC video converted in a closed process with the video encoder of the system, on both systems (CR24, T17)
- one WEBM video of a minute on the slowest computer (File Converter, Speed)
- typing 20 characters a second into MathQuill in this window (MR11)

Report: the numbers, pictures of both kinds of glass, and for each risk one sentence that says whether the plan holds. Propose a limit in megabytes for the memory of the finished program (A95). If something does not hold, show the best alternatives with their numbers, and change nothing in the plan.

Changes of the plan since the last version: none.
```

## Round 2: master app, part 1

```text
Goal: the program opens, switches, closes and stands in the right place. The three apps are empty windows of the right size.

Read: Master app, Shared parts, Speed plan T1 to T6, T21 and T22, Logic diagrams 1, 2 and 9, Test plan.
Boards: FilmMaster steps 2 to 6, 8, 9, 21 and 22, AnimMaster, AnimLoading, EdgeS7, FocusKeys, ComponentsDark, ComponentsLight.

Build: A1 to A50 except A5, A16, A32, A35, A38, A42 and A45 to A48, then A97, and SR1 to SR13 except SR3, SR8, SR9 and the texts that belong to single apps.
The apps stand in a fixed order until round 3 builds the settings, so the test entrance changes the order for A13 and A21. The settings button opens an empty window of the right size.
For A24 and the table under "Closing, quitting and restarting", the empty apps run a test job of 30 seconds in place of an answer and a conversion.
A15 is tested again in the round of each app, with its real content.

Tests: one for each requirement, and the speed tests for opening and switching. On FilmMaster and EdgeS7, compare only the app buttons, the outline of the window and its position, because the apps are still empty.

Changes of the plan since the last version: none.
```

## Round 3: master app, part 2

```text
Goal: settings, the right-click panel, the first launch, updates, saved data, the app interface and both versions of Windows.

Read: Master app, Basics, Shared parts, Logic diagram 8, Library plan (only "What release 1 already prepares").
Boards: FilmMaster steps 1, 10 and 15 to 20, FilmSetup steps 1, 2 and 9, SettingsGeneral, SettingsGeneralEnd, SettingsDeleteAll, SettingsFont, SettingsLight, SettingsSolid, SettingsWin10, WinGlassA, WinGlassB, FilmThemes, FontsUI, FocusTab, EdgeS1b, EdgeS1w, EdgeS2a to EdgeS2d, EdgeS8, TrayOpen, TrayOpenWin, PromptAll, TipRules, AnimMaster, AnimSettings.

Build: A5, A51 to A94, A98 to A105, SR8, SR9, B15, B16, installers, and signed updates from a test server.
The panel shows test details of the empty apps. In the first launch, the tip and the restart are real, and the step "Connect a model" stays empty until round 10. The tabs Juno, Math and File Converter in settings follow in the rounds of these apps. Delete all is tested here with test data and again in rounds 6, 9c and 11 with the real data of each app. On FilmMaster step 10, compare only the frame and the place.

Tests: one for each requirement, a test app that asks for everything that it did not state, a forced crash in each state, and an update over full test data. Windows 10 runs all of them too. On macOS, store a test key in the Keychain before an update and read it after it. Report whether macOS asks for a password (Basics, API keys).

Changes of the plan since the last version: none.
```

## Round 4: test round of the master app

```text
Goal: prove that the master app is finished. Build nothing new.

Read: Test plan, completely.

Do: run every test on every computer of the test plan, the eight hours of endurance, every situation from "Situations that are always tried" that concerns the master app, and the attacks on updates and on the interface. Measure A95 and A96 again, and do the short list by hand with the real installer.
Repair what fails, and run everything again from the beginning after the last repair.

The apps begin only after Jeffrey has agreed to this report.

Changes of the plan since the last version: none.
```

## Round 5: the engine of Math

```text
Goal: an engine in Rust that is never wrong. It has no interface in this round, only a test program.

Read: Math, Graph plan ("How a curve is drawn"), Speed plan T14 and T15, Logic diagram 6, Open decisions M1 to M8.

Build: MR12 to MR17, MR21 to MR34, and the table "How Math solves".
Before you begin, compare the libraries for exact numbers: their license, their developers, their speed, and the oldest processor on which they run. Libraries that need GMP are not possible, because the build for Windows does not support them. Propose one, and wait until Jeffrey agrees.
The engine can be stopped within 5 ms at any point. It works in its own thread and never blocks a caller.

Tests: 5,000 equations with known answers, made by you from solutions and not from the engine, compared with two other math programs. Every kind of input that is random or broken for one hour without a crash. The times of MR30 on the slow computers.

A single wrong answer fails the round. An answer in words, such as "Roots in graph", is not wrong if the documents allow it there. List how often each word appears.

Changes of the plan since the last version: none.
```

## Round 6: Math

```text
Goal: Math is complete except the graph. The graph icon and the button at the edge are there and do nothing.

Read: Math, Shared parts, Logic diagram 6.
Boards: FilmMath steps 1 to 23, FilmMaster steps 11 and 13, FlowMath except step 16, AnimMath, RootsOne, RootsBelow, MathList, MathWide, EdgeM5, SettingsMath, SettingsHistTime, SettingsHistNever, FontsMath.

Build: MR1 to MR11, MR18 to MR20, MR35 to MR43, and everything visible of MR12, MR17, MR21 to MR27 and MR31 to MR34. Round 5 built only the engine of those rules. In the right-click panel, the last answer replaces its test detail (Master app, The right-click panel).
For typing, use the own copy of MathQuill from round 1, behind an own interface (B9, B10).

Tests: one for each requirement, every screen, and the steps of FlowMath with the keyboard and the mouse.

Changes of the plan since the last version: none.
```

## Round 7: the graph

```text
Goal: the graph as in the Graph plan. It must not make anything else slower.

Read: Graph plan, completely, MR17, MR25, A28, A32 and A35, Shared parts (Colors), and Open decisions M7 and W14.
Boards: GraphCurves, GraphHide, GraphTrace, GraphPoints, GraphZoom, GraphShade, GraphMove, GraphImplicit, GraphSolve, GraphRoots, FilmMaster steps 12, 14 and 23, FilmMath steps 24 to 26, FlowMath step 16.

Build: GR1 to GR14, SR3, A32 and A35, in the order of the Graph plan. After each step, measure the limits of "Staying small and fast" before the next one begins.

Tests: one for each requirement, the difficult curves, the comparison of every point with the engine, and the start of the program with and without the graph.

Changes of the plan since the last version: none.
```

## Round 8: selecting with Juno

```text
Goal: Box, Freeform and Screen on every display, and the picture in the chat. No request to a provider is sent in this round.

Read: Juno (Selecting, The picture, JR66), Speed plan T8 and T9, Logic diagram 4, Open decisions J1 to J5.
Boards: JunoBox, JunoModeOff, FilmJuno steps 1 to 4, FilmChat steps 10 and 11, FilmTips step 1, FilmSetup steps 12 and 13, FlowJuno steps 1 to 4, 9, 10, 12 and 15, AnimJuno (only selecting), SettingsJunoEnd (only "After selection is made").

Build: JR1 to JR19, JR66, A42 and A45, and the two settings "Auto-upload selection" and "Keep selection mode". The window of Juno has its top bar, the pictures and the message box. Send does nothing yet. Until round 10, the list "Set up Juno" appears only through the test entrance, so that the chat can be used.

Tests: one for each requirement on both systems, with two displays of different scaling, with other programs in full screen, and with a video call that shares the screen. The test of JR16 follows in round 9b, because it needs a provider.

Changes of the plan since the last version: none.
```

## Round 9: the chat of Juno

This round has three parts, because it is the largest one. Each part is one prompt with its own report.

### Round 9a: asking and answering with Claude

```text
Goal: one question and its answer with one provider, against a test server and with a real key.

Read: Juno (Asking, The request to each provider, The answer, JR68), Basics (What leaves the computer), Speed plan T7 to T13, Logic diagram 3, Open decisions J6 to J10 and J22.
Read the current documentation of Claude. Report every difference from the plan before you begin. The plan expects KaTeX for formulas and marked for text (Basics, What the program depends on). Show first that both can draw an unfinished answer without jumps (JR38).
Boards: FilmJuno steps 5 to 7, FilmChat steps 1 to 3, 8, 9, 12, 18 and 19, FlowJuno steps 5 to 7, 11, 13, 20 and 21, AnimJuno, EdgeJ10a, EdgeJ10c, JunoCiteA, EdgeS9, JunoRetry, JunoRetryDone.

Build: JR20 to JR22, Stop from JR23 without the queue, JR27 to JR43, JR49, JR68, B13, A38, "Connection lost" with Retry from JR46, and the fixed instructions word for word. The key comes from a test file outside the repository until round 9b builds its settings. In the right-click panel, the running and the finished answer replace their test details.

Tests: one for each requirement against the test server, and the attacks on answers.

Changes of the plan since the last version: none.
```

### Round 9b: all providers, keys, models and failures

```text
Goal: ChatGPT, Gemini and Mistral work like Claude, and every failure shows its message and its button.

Read: Juno (The request to each provider, Failures, Models and keys, JR65, JR70), Basics (API keys, B4), Logic diagram 5, Open decisions J7, J11, J12, J14, J15, J19, J23 to J25 and W15.
Read the current documentation of the other three providers, and the terms of Google for its search suggestions. For Gemini, first prove the three points under "The request to each provider", and use generateContent if one fails. Report every difference from the plan before you begin.
Boards: FilmChat steps 4 to 7, FilmJuno step 11, FlowJuno steps 8 and 18, JunoLoop, JunoModel, JunoModelList, JunoModelEffort, JunoModelSearch, JunoModelWin, JunoModelGone, JunoKeyGone, JunoEffortOff, JunoGoogle, and all boards that begin with SettingsJuno except SettingsJunoLocal, SettingsJunoAddr and SettingsJunoLocalSign.

Build: JR26, JR46 to JR48, JR57 to JR62, JR65, JR69 and JR70, and JR27 to JR34 for the other three providers.

Tests: one for each requirement, every row of the table of failures for every provider, and one short question to each real provider after Jeffrey has agreed. Then the tests of JR16 with 20 pictures and of JR30 with real answers, after Jeffrey has approved their cost.

Changes of the plan since the last version: none.
```

### Round 9c: chats

```text
Goal: the queue, editing, Fork, saved chats and temporary chats.

Read: Juno (Asking, Chats), Logic diagrams 3 and 9, Open decisions J2, J8 to J11, J20, J21 and J26.
Boards: JunoQueueType, JunoQueue, JunoQueueNow, JunoQueueSent, JunoQueueStop, JunoDraft, JunoInterrupted, EdgeJ10d, EdgeJ9c, JunoForkTemp, JunoForkTempDone, FilmChat steps 13 to 17, FilmJuno steps 8, 9 and 12 to 15, FlowJuno steps 14, 16, 17, 19 and 22, AnimJuno.

Build: JR23 to JR25, JR44, JR45, JR50 to JR56, A16 and A46. Test JR58 again with saved chats.

Tests: one for each requirement, a forced stop in every state of an answer, and a search of the disk after a temporary chat.

Changes of the plan since the last version: none.
```

## Round 10: local models and the setup

```text
Goal: Juno works without a provider, and the first launch is complete.

Read: Juno (Models and keys, JR67), Master app (The first launch), Open decisions J13 and J16 to J18.
Boards: FilmSetup, FilmJuno step 10, FilmChat step 20, JunoLocalMenu, JunoLocalText, JunoLocalOff, JunoLocalDown, SettingsJunoLocal, SettingsJunoAddr, SettingsJunoLocalSign, EdgeS1b, EdgeS1w.

Build: JR63, JR64, JR67, A59 to A65 with the real steps, and the web search through Ollama.

Tests: a fresh installation on every system, both local programs in every state, and a computer that has WebView2 but no internet.

Changes of the plan since the last version: none.
```

## Round 11: File Converter

```text
Goal: every conversion of the table, without internet.

Read: File Converter, Speed plan T16 to T20, Logic diagram 7, Open decisions C1 to C5, W6 and B6.
Boards: FilmConv, FlowConv, AnimConv, FilmTips steps 2 to 4, ConvScenarios, ConvTexts, ConvMany, ConvSpace, ConvPassword, ConvLocked, ConvSame, ConvFull, ConvGone, SettingsConverter.

Build: CR1 to CR38, A47 and A48. In the right-click panel, the three details of File Converter replace their test details.
Before you begin, list every library with its license and its size. FFmpeg must be the LGPL version without parts under the GPL. PDFium, FFmpeg and libheif are own copies in separate files (B10), for both kinds of chips on macOS (B17).

Tests: 200 files of all types from different devices and programs, 50 damaged or hostile ones, every pair of the table, and the times under "Speed". These times are only reported, because Jeffrey sets the limits after this round. Each result is opened with a program that did not make it. Each result is searched for the known hidden details (CR38).

Changes of the plan since the last version: none.
```

## Round 12: release 1

```text
Goal: the finished release 1, which Jeffrey can then sign and publish. Build nothing new.

Read: every tab except the Library plan and Tables and plots.
Boards: AnimAll, for trying out all movements together.

Do: run the complete test plan on every real computer that it names, all use cases of FlowJuno, FlowMath and FlowConv, the eight hours of endurance, a fresh installation, and an update from the version of round 11. Do the short list by hand with the real installer. It has no signature of a known publisher yet, because Jeffrey decides about that after this round (W10).
Compare every requirement with the program once more, one by one, and list the result for each number: A, JR, MR, GR, CR, SR and B.

Report: the complete list, all numbers, everything that was not tested, and your recommendation whether the version may be published. Jeffrey decides.

Changes of the plan since the last version: none.
```

## Maintenance after release 1, once a month

Jeffrey starts this round once a month (W17). It also runs at once if a serious security hole becomes known.

```text
Goal: the program stays safe and keeps working. Nothing new is added.

Read: Basics (What the program depends on), Test plan.

Do:
1. List every part with its version in the program and its newest version, every known security hole, and every announced end of an interface, a model or a system.
2. Ask one short question to each real provider and compare the answer with the tests.
3. Propose which parts change. Wait until Jeffrey agrees.
4. Change them, and run every test. A part that makes the program slower or breaks a test stays on its old version, unless it closes a security hole. In that case, repair the program.
5. Install the update over the last published version with full test data.

Report: what changed, what stayed old and why, every failure, and what ends within the next six months.
```

What counts as passed stands in the tab Test plan.
