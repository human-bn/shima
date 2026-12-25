# [App name]: central plan

Dec 22, 2026 · @Jeffrey

## Project overview

[App name] is one small program that puts several tools one key press away. It lives in the menu bar on macOS and in the tray on Windows. Pressing Option Shift S on macOS, or Alt Shift S on Windows, opens it over whatever the user is doing. The user can change these keys.

It is made for undergraduates first. It is not advertised to people under 18, and it does not ask users for their age.

The first version holds three apps, and each one does a single job quickly:

- **Juno** answers questions about anything on the screen. The user selects an area and asks, and a model of their choice answers.
- **Math** solves and calculates while the user types, in rows, as Desmos does. A graph beside the rows draws them.
- **File Converter** turns files into another type and saves them straight to a folder.

This plan is the source for every design and every round of building. All designs are on the [design canvas](https://claude.ai/artifact/6422ryassUbZBNPVpK4CSm), and each section below links to the exact boards it describes.

### What release 1 includes

Release 1 is the first version. It runs on macOS 14 and later, Windows 11, and Windows 10 in its last version. It is public, free and open source, with no paid plans and no unlocks. The code leaves room for paid extras later, but nothing about them is built now.

Release 1 is finished before any larger part begins. The master app has the most weight in it, because every app depends on it. Juno, Math and File Converter follow closely behind.

Some features of today’s Juno are not part of it. These are accounts, hosted answers, payments, chats stored online and one-click questions such as Explain and Hint.

These parts follow after release 1:

- **Tables and plots.** Math gets [tables](../../design/pictures/MathTable.png) and [regressions](../../design/pictures/MathFit.png), and the answers of Juno get [plots](../../design/pictures/JunoPlot.png) and [diagrams](../../design/pictures/JunoDiagram.png). The tab Tables and plots plans them.
- **DOCX and PPTX to PDF.** They need about 75 MB to download, so they wait for the marketplace and become an app there. The tab File Converter lists what each part adds.
- **The open-source library and the marketplace.** They let other people write their own apps for [App name]. Release 1 contains only the shared app interface that Juno, Math and File Converter use. Isolation, access and signatures are built before the first outside app can be added.
- **More model providers.** Grok and DeepSeek are left out of this version by decision.

### Branding

The name and the logo are not chosen yet, so placeholders stand in for them everywhere. They are kept in one file in the code, so that one change renames the whole program.

| Item | Placeholder | Where it appears |
| --- | --- | --- |
| Name | [App name] | Installer, settings, update messages, right-click panel, permission text on macOS |
| Logo | [Logo] | Menu bar and tray icon, installer, right-click panel |
| Website and contact | [Website], [Contact] | About text, update page, support link |

The orange square with a dot on the boards is only a stand-in for [Logo].

## Priorities

Three priorities decide every choice in this plan, in this order. When two of them conflict, the higher one wins.

1. **Speed.** The program opens, switches and answers without a wait that the user can feel. An action shows its first change at once, even when the full result takes longer. Slow work never blocks typing, scrolling or closing.
2. **Safety and functionality.** Every control does what it says, on every supported screen. Nothing the user owns is lost, replaced or sent anywhere without their action. API keys stay in the system part of the program, and no page of the program can read them.
3. **Design.** The three apps look and move like one product. Sizes, colors and wording come from one shared set, and no screen carries text that it does not need.

Two rules follow from this order:

- An animation is shortened or removed if it delays the user. It is never the reason that something opens late.
- A correct answer comes before a fast one in Math. This is the one approved exception to speed first, because a wrong result has no use.

## Objectives

The first version is finished when every objective below passes its check on both systems. Each objective serves one priority. All of them are approved.

### Speed

| Objective | Target and check | Status |
| --- | --- | --- |
| The program opens at once. | The app buttons and the window are visible within 100 ms of the key press. A test measures this on both systems. | Approved |
| Movement is short and does not bounce. | Small changes take 80 ms, medium ones 120 ms and large ones 160 ms at the default speed. | Approved |
| Math keeps up with typing. | Plain arithmetic is ready within 16 ms and stands in the next picture of the display. Solving aims for 100 ms, shows dots after that, and gives up after 10 seconds. | Approved |
| Answers from Juno read smoothly. | Words appear one by one at an even pace, however unevenly the provider sends them. | Approved |
| Animations keep the full frame rate of the display. | In the recorded scenes, at most 1 of 100 frames is late on a slow computer, and at most 1 of 1,000 on a usual one. | Approved |

Most users have slow computers, so every speed target is measured on slow ones. On a usual computer, almost nothing may fail. Three are used. One is an older PC with Windows 10 and 4 GB of memory. The second is a Windows PC that only just meets the [requirements of Windows 11](https://learn.microsoft.com/windows/whats-new/windows-11-requirements), with two cores at 1 GHz and 4 GB of memory. The third is a MacBook Air from 2018, which is among the oldest Macs that [run macOS 14](https://9to5mac.com/2023/06/05/which-macs-support-macos-14/).

### Safety and functionality

| Objective | Target and check | Status |
| --- | --- | --- |
| API keys stay on the computer. | Only the system part of the program holds a key, and it sends the key only to its own provider. | Approved |
| Files are never replaced. | An output whose name already exists gets a number, and the original file is never changed. | Approved |
| Files are never uploaded. | File Converter does all of its work on the computer and passes its tests without internet. | Approved |
| Work is not lost. | Rows in Math and files in File Converter are still there after closing, until the history setting clears them. | Approved |
| Failures are clear and can be fixed. | Every failure shows one short sentence, and a button if the user can fix the cause. | Approved |

### Design

| Objective | Target and check | Status |
| --- | --- | --- |
| No interface is cut off, missing or overlapping. | Automated checks compare every screen with its board at several sizes and on two displays. | Approved |
| All apps share one look. | Every color, size and icon comes from the shared set, and a check rejects any other value. | Approved |
| Settings explain themselves. | No setting has a description unless you approve that description first. | Approved |

## The master app

The master app is the part that every app shares: the icon, the row of app buttons, the window, settings and closing. It decides which app is open and where it appears. The apps only fill the window.

### Opening

The user presses the keys or clicks the icon, and the program opens on the display in use. The app buttons fan out from the first one in 160 ms, and the first app opens under them. The user chooses which app comes first by dragging the apps into order in settings. Small numbers on the buttons show which key opens each app.

![The program just opened on macOS: app buttons with numbers, the selection modes and an empty Juno chat](pictures/program-opened.png)

Designs (A7 to A16): [each app opening first, steps 2 to 6](../../design/pictures/FilmMaster/), [the opening movement, “Fan out from the first button”](../../design/boards/AnimMaster.html).

### Opening for the first time

The program shows itself at its first start, and one tip shows where the icon is. The tip stands in the menu bar or taskbar itself, left of the icon, so it never covers the program. If Windows hides the icon, the tip points at the arrow that holds it. Juno then shows a short list of steps in place of the chat. On macOS the steps are screen recording, one restart and connecting a model. Windows needs no permission, so its list starts with the model.

Designs (A59 to A65): [the first launch, step 1](../../design/pictures/FilmMaster/), [the tip on eight screens](../../design/pictures/EdgeS1b.png), [the tip when Windows hides the icon](../../design/pictures/EdgeS1w.png), [the setup, steps 1 to 8 on macOS and 9 to 11 on Windows](../../design/pictures/FilmSetup/).

### Switching between apps

A click on another app button changes the app in the same place. The keys 1 to 3 do the same while no text field is in use, and small numbers show them right after opening. Math takes typing at once, so it never shows the numbers. Rows in Math and running conversions stay as they are while another app is open. With more than three apps, the buttons move into a strip that scrolls.

Designs (A17 to A25): [another app, step 6, and six apps for later, step 7](../../design/pictures/FilmMaster/), [the switching movement, “Juno, Math, File Converter, Juno”](../../design/boards/AnimMaster.html).

### Closing

The × button at the end of the row closes the whole program at once and asks nothing. Esc needs at most two presses: the first closes whatever is open inside the window, and the second closes the program. Work in Math and File Converter is already saved, and a conversion that is running continues. A temporary chat in Juno ends when the program closes.

Quit in the right-click panel ends the program at once. A conversion pauses, and it continues only after a click on Resume. An answer that was running keeps its text, and the chat later shows [“Response interrupted” with Retry](../../design/pictures/JunoInterrupted.png).

Designs (A43 to A50, S1): [what each press of Esc closes](../../design/pictures/EdgeS7.png).

### Position on macOS, Windows and several displays

On macOS the buttons sit under the icon, with the window below them. On Windows the buttons stay at the bottom beside the taskbar, with the window above them. In Juno, the selection buttons are above the chat window on both systems.

If a display is unplugged, the program moves to the one that is left. On a small screen the chat gets shorter and stays 16 pixels from the edge.

The program stays above other windows, except [windows opened by its own links](../../design/pictures/EdgeS9.png). While it is open, it never changes the display. The keys 1 to 3 and Esc work only while it has the focus.

![The program on Windows: selection modes above the chat, app buttons beside the taskbar](pictures/program-windows.png)

Designs (A26 to A37): [Windows, steps 8 to 10; two displays, step 21; small displays, steps 22 and 23](../../design/pictures/FilmMaster/).

### The right-click panel

A right click on the icon shows what every app is doing, without opening the program. If the program is open, [the panel appears in front of it](../../design/pictures/TrayOpen.png), and the program stays open. It lists up to three details for each app, such as an answer in progress or a finished conversion. A click on a detail opens exactly that in its app. Developers decide what their own app shows there.

![The right-click panel with a running answer, a result from Math and a running conversion](pictures/right-click-panel.png)

Designs (A51 to A58): [the panel while work runs, after it, and with nothing running, steps 15, 17 and 18](../../design/pictures/FilmMaster/), [over the open program on macOS](../../design/pictures/TrayOpen.png) and [on Windows](../../design/pictures/TrayOpenWin.png).

## Juno

Juno answers questions about what is on the screen. It opens as a new, empty chat that is ready for a selection. A question can also be asked without one.

### Selecting

The user drags on the screen, and that area becomes a picture in the chat. There are three ways to select:

- **Box** takes a rectangle.
- **Freeform** follows a line drawn by hand, and nothing outside the line is shown or sent.
- **Screen** takes a whole display with one click.

While an area is being drawn, the screen dims, and the window and all buttons of the program are hidden. They return when the mouse is released. The page behind then works normally again, until the user clicks a mode for another selection. A setting keeps the mode on instead.

A click without dragging, or a click on the active mode, turns the mode off. Several selections can go into one question, and each can be removed until the question is sent.

![A box is being drawn around a chart, the rest of the screen is dimmed, and the program is hidden](pictures/juno-box.png)

Designs (JR1 to JR19): [drawing a box](../../design/pictures/JunoBox.png), [drawing freely, step 10, and choosing a display, step 12](../../design/pictures/FlowJuno/), [the mode turned off](../../design/pictures/JunoModeOff.png), [after a selection, steps 1 to 4](../../design/pictures/FilmJuno/), [two selections, steps 10 and 11](../../design/pictures/FilmChat/), [selecting in motion](../../design/boards/AnimJuno.html).

### Asking and answering

The answer appears word by word under the question. Three dots show that Juno is waiting. A globe joins them while the model searches the web, and the model decides by itself when to search. Stop ends an answer and keeps the text so far. Retry deletes an answer and everything after it, and then asks the model shown in the message box.

Under an answer the user can copy it, retry it, or fork the chat into a copy. Under a question the user can copy or edit it, and sending the edit deletes everything after it. A row for these buttons is always free, so nothing moves when they appear. Sources stay behind one quiet line, and their list shows while the pointer is on it.

![A chat with a selected chart, a question, its answer and a follow-up in the message box](pictures/juno-chat.png)

Designs (JR20 to JR45): [waiting, searching and stopping, steps 1 to 3](../../design/pictures/FilmChat/), [a formula, a table and code, steps 18 and 19](../../design/pictures/FilmChat/), [buttons under an answer](../../design/pictures/EdgeJ10a.png) and [under a question](../../design/pictures/EdgeJ10c.png), [editing a question](../../design/pictures/EdgeJ10d.png), [the pointer on Retry of an earlier answer](../../design/pictures/JunoRetry.png) and [after it](../../design/pictures/JunoRetryDone.png), [the list of sources](../../design/pictures/JunoCiteA.png), [the search suggestions of Google](../../design/pictures/JunoGoogle.png).

### Asking while an answer runs

The user can keep typing while an answer runs, and Return adds the question to the chat like a sent message. It is answered by itself when the running answer ends. Send now stops that answer, keeps its text and asks at once. If an answer fails, the waiting questions stay where they are.

![Left: two questions wait in the chat as sent messages. Right: the confirmation prompt before a temporary chat becomes a normal, saved one.](pictures/juno-queue-and-prompt.png)

The left picture shows two waiting questions. The right picture shows [the confirmation prompt](../../design/pictures/PromptAll.png), here before a temporary chat becomes a normal one.

Designs (JR23, JR24), in their order: [typing](../../design/pictures/JunoQueueType.png), [two waiting questions](../../design/pictures/JunoQueue.png), [the pointer on Send now](../../design/pictures/JunoQueueNow.png), [after Send now](../../design/pictures/JunoQueueSent.png), [after a failure](../../design/pictures/JunoQueueStop.png).

### Chats

Chats are saved on the computer until the user deletes them. Only answers with a Google search expire after two years (JR70). The menu lists them with a search field, and each chat can be renamed or deleted. A prompt asks before a chat is deleted. Each chat also keeps the text of one unsent question. A temporary chat is never saved, unless the user forks it and confirms.

Designs (JR25, JR45, JR50 to JR55): [the chats menu, step 12, and a temporary chat, steps 13 and 14](../../design/pictures/FilmJuno/), [renaming a chat, steps 16 and 17](../../design/pictures/FilmChat/), [deleting a chat](../../design/pictures/EdgeJ9c.png), [an unsent question](../../design/pictures/JunoDraft.png), [the prompt before a temporary chat is forked](../../design/pictures/JunoForkTemp.png) and [the copy](../../design/pictures/JunoForkTempDone.png).

### Models

The user brings an API key for Claude, ChatGPT, Gemini or Mistral, or uses a model on the computer. A key is checked once, after Submit, and its provider is found from the key. If several providers are possible, only the probable ones are listed, followed by Other. Local models from Ollama and LM Studio are found by themselves, and the message box shows the name of the one in use.

Auto always uses the default model of the chosen provider. The strong model runs only when the user picks it, so costs stay predictable.

| Provider | Default (Auto) | Strong |
| --- | --- | --- |
| Claude | Sonnet 5.6 | Opus 5.6 |
| ChatGPT | GPT-6.2 Sol | GPT-6.3 Astra |
| Gemini | Gemini 3.8 Flash | Gemini 4 Argon |
| Mistral | Mistral 5 Flash | Mistral Large 4 |

The model selector opens with a search field, the providers and the effort. Choosing a provider opens its models beside the list. Effort can also be set in settings, and both places show the same value.

![The model selector with Claude chosen and its models open beside the list](pictures/juno-models.png)

Designs (JR57 to JR64): [providers first](../../design/pictures/JunoModel.png), [the models of a provider](../../design/pictures/JunoModelList.png), [effort](../../design/pictures/JunoModelEffort.png) and [a model without it](../../design/pictures/JunoEffortOff.png), [search](../../design/pictures/JunoModelSearch.png), [Windows](../../design/pictures/JunoModelWin.png), [local models](../../design/pictures/JunoLocalMenu.png), [one that reads only text](../../design/pictures/JunoLocalText.png).

### Keeping the models up to date

New models must reach users without a new version of the program. The approved way is light and needs no file and no server of its own:

- **The full list comes from the provider.** Juno asks each provider for its models with the user’s own key, at most once a day. A new model therefore appears by itself.
- **The choices come from short rules inside the program.** No provider says in its list which model is the default or the strongest. The program therefore names two lines for each provider, such as Sonnet and Opus. Auto and the strong choice use the newest model of their line.

Only Claude [states the line of each model](https://platform.claude.com/docs/en/api/models/list). For ChatGPT, Gemini and Mistral the program reads it from the name of the model. If a line ends, Auto keeps its last model. If that model is gone too, the user picks one in the selector until the next update.

The model selector needs no checks in the background. Settings and the message box read the same list inside the program, so a deleted key changes the selector at once. It then reads [“Select model” in red](../../design/pictures/JunoKeyGone.png), and no question goes through. If a provider answers that a model is gone, its list is read once more, and the message [offers “Select model”](../../design/pictures/JunoModelGone.png). This rule is approved.

### When something fails

A failure appears in the chat as one short sentence with the button that fixes it. There are only four such buttons: Retry, Select model, Open settings and Add credit. The other three turn into Retry once they are used, and they return if the question fails again. The text that already arrived stays. Without a connection, the message box is off until it returns. If only the key or the model is gone, just Send is off until a model is chosen.

Designs (JR46 to JR49): [a lost connection, step 4; a refused key, steps 5 and 6; the messages with their buttons, step 7](../../design/pictures/FilmChat/), [the button that turns into Retry](../../design/pictures/JunoLoop.png), [a model that is gone](../../design/pictures/JunoModelGone.png), [a deleted key](../../design/pictures/JunoKeyGone.png), [a local program that is closed](../../design/pictures/JunoLocalDown.png), [screen recording not allowed, steps 12 and 13](../../design/pictures/FilmSetup/).

## Math

Math gives an answer while the user types. Each row holds one expression or equation, and its answer stands at the right. It works without internet, and it uses its own engine rather than the one from Desmos.

### Rows and definitions

The rows read like code, from top to bottom. A letter means whatever the closest row above it says, and a later row can define it again. A letter with no definition above it shows Undefined, and the focused row offers a slider for it. Pressing the offer adds a row that sets the letter to 1. A slider runs from −10 to 10 until the user types other ends. If a typed value passes one end, only that end moves, so that the value stands in the middle.

![Two Math windows: rows with answers, and a letter with no definition above it](pictures/math-rows.png)

The left picture shows rows with their answers. The right picture shows k as Undefined in row 1, because its definitions stand below.

Designs (MR1 to MR20): [typing, steps 1 to 4; undefined letters and sliders, steps 7 to 12](../../design/pictures/FilmMath/), [a value past the end](../../design/pictures/MathWide.png), [an exercise with a slider, steps 10 to 16](../../design/pictures/FlowMath/).

### What it solves

Math solves equations with one unknown, inequalities, and systems spread over several rows. It also covers functions, lists and calculus. The answer to a system appears in the row that completes it, and the rows below can use it. Answers are decimals with six digits, and a button shows a fraction where a good one exists.

Designs (MR21 to MR34): [no solution, step 13; large and small results, step 14; inequalities, step 15](../../design/pictures/FilmMath/), [a system over two rows, step 19](../../design/pictures/FlowMath/).

### Equations with several roots

[Each root has its own box](../../design/pictures/RootsOne.png). The letter and the equals sign are plain text in front of the boxes, and a click on a box copies only that root. The roots go from small to large. At most three boxes show, and “…” stands for the others, which the graph shows. A single answer looks the same, so a box always holds exactly what a click copies.

![Left: one box for each root. Middle: rows below that use both roots. Right: the endless roots of sin(10x) = 0 in the graph.](pictures/math-roots.png)

A row below applies its operation [to every root](../../design/pictures/RootsBelow.png) and has the same boxes. With −3 and 3 above it, 2x + 1 gives −5 and 7. If a root does not fit the operation, “undefined” stands in its place. If every root gives the same value, it is shown once.

An equation such as sin(10x) = 0 has endless roots. Its row says “Endless roots”, and a click on its graph icon [opens the graph](../../design/pictures/GraphRoots.png). The first view is chosen so that about seven roots are visible. Each root is a line, and a click on its point copies it. A row below cannot use endless roots and says “Undefined”.

Whether roots are endless is calculated and not set by a number:

1. **Powers of x.** Such an equation has at most as many roots as its highest power, so it never has endless roots.
2. **x only inside sin, cos or tan.** If every inner part has the form ax + b and all values of a fit each other as fractions, the equation repeats. Then one repetition is solved. One root in it proves endless roots, and none proves that there are none. In cos(x) + cos(√2x) = 2 they do not fit, so this rule is not used.
3. **A mixture.** In sin(x) = x/10, one side outgrows the other, so all roots lie in a limited stretch. In x sin(x) = 1, the sine keeps crossing, which proves endless roots.
4. **No proof.** No program can decide this for every equation. If the search ends without a proof, the row says “Roots in graph”, and the graph shows the roots of its visible part. The clock never decides this, so every computer gives the same answer.

**The maximum.** The row shows three roots. Math itself calculates up to 100 roots of one equation, rows below use all of them, and the graph shows all of them. If an equation has more than 100, the row says “Roots in graph”.

The search costs very little. In a prototype, one repetition took 5 millionths of a second, and the 63 roots of sin(10x) = 0 between −10 and 10 took 0.16 thousandths. The slow computers are measured in round 5.

### Copying

A click on a box copies its value with full precision, not just the digits shown. A fraction is copied as a fraction. With several roots, only the clicked one is copied. The box turns green for one second.

If the user types a list, the answer is also [a list in one box](../../design/pictures/MathList.png). A click copies the whole list, and a long list scrolls inside its box.

Designs (MR35, MR36): [copying an answer, steps 5 and 6](../../design/pictures/FilmMath/), [copying a single root, steps 4 to 6](../../design/pictures/FlowMath/), [lists](../../design/pictures/MathList.png).

### The graph

The graph is part of the first version. A button at the right edge opens it beside the rows, and the rows keep their width. The graph icon beside × has the color of the curve of its row, and a click on it hides the curve. What the graph draws and the limits that keep it small and fast are in the tab Graph plan.

![Left: two curves with the points of the row in use, and the pointer on a crossing. Right: two shaded inequalities.](pictures/graph.png)

Designs (tab Graph plan): [curves](../../design/pictures/GraphCurves.png), [a hidden curve](../../design/pictures/GraphHide.png), [reading a value](../../design/pictures/GraphTrace.png), [points](../../design/pictures/GraphPoints.png), [inequalities](../../design/pictures/GraphShade.png), [the graph over a web page, steps 12 and 14](../../design/pictures/FilmMaster/).

### Unfinished and impossible input

A row shows a problem one second after the last key, in one or two words such as Incomplete, Undefined or Too large. A solve that needs longer than 100 ms shows three dots. After ten seconds it stops with “Took too long”, and the row solves again when it is edited.

Designs (MR27, MR37): [unfinished rows, step 18](../../design/pictures/FilmMath/), [a slow solve](../../design/pictures/EdgeM5.png).

## File Converter

File Converter takes files on the left and gives converted files on the right. The user adds files, picks a type and presses Start. Each finished file goes straight into the chosen folder, which is Downloads at first.

### Adding files and picking a type

Files are added by a click or by dropping them, and a dropped folder adds every file inside it. The type menu shows only types that fit the added files. Less common types are behind “More options”.

A file that does not fit the others is off, and so is a file that already has the chosen type. Start skips both, and pointing at the file says why, for example “Filetype incompatible, will be skipped”. After converting, their rows are normal again.

Designs (CR1 to CR14): [adding files, steps 1 to 7; choosing a type, steps 8 to 10](../../design/pictures/FilmConv/), [a file that does not fit, step 2](../../design/pictures/FilmTips/), [the types for nine sets of files](../../design/pictures/ConvScenarios.png).

### Converting, stopping and resuming

The arrow in the middle fills with the accent color as the files finish. Start turns into Stop in the same place, and Stop turns into Resume, which continues from the same point. Dropping more files while converting stops the work, adds the files, and waits for Resume. Converting continues while the program is closed.

![File Converter while a type is chosen, and while it converts](pictures/converter-types.png)

The left picture shows the type menu. The right picture shows a conversion that is half done.

Designs (CR16 to CR24): [converting and stopping, steps 11 to 15; dropping more files, steps 16 and 17](../../design/pictures/FilmConv/), [every movement](../../design/boards/AnimConv.html).

### Results

The finished files are listed with a button that opens the folder. The type menu stays, so the same files can be converted again, and the newest results are on top. An existing file is never replaced, because the new one gets a number. A damaged file turns red with its reason, and the other files still finish.

![File Converter when it is done, and a file that will be skipped](pictures/converter-done.png)

The left picture shows finished files. The right picture shows the label on a file that will be skipped.

Designs (CR9, CR25 to CR31): [finished, step 18; names that exist, step 20; a damaged file, step 21; a second type, step 22](../../design/pictures/FilmConv/), [skipped files after the work](../../design/pictures/ConvSame.png), [a locked PDF](../../design/pictures/ConvLocked.png), [a wrong password](../../design/pictures/ConvPassword.png).

### Large results and missing space

Before converting, the program estimates how many files it will make and how much space they need. The confirmation prompt asks first if the result has more than 20 files or 500 MB, or does not fit on the disk. If saving fails later, a message stands at the bottom of the box, below the files. Its button opens the storage page of the computer, or lets the user choose another folder.

Designs (CR15, CR32): [many files](../../design/pictures/ConvMany.png), [not enough space](../../design/pictures/ConvSpace.png), [disk full](../../design/pictures/ConvFull.png), [folder not found](../../design/pictures/ConvGone.png).

## Settings and design rules

All settings are in one window with four tabs at the left: General, Juno, Math and File Converter. It opens on the tab of the app in use, and the tabs stay in place while the page beside them scrolls. Every change applies at once.

Each setting is one line. Two or three fixed choices are buttons, and four or more open a list. A setting that depends on another one sits in a darker box under it.

| Tab | What it holds | Designs |
| --- | --- | --- |
| General | theme, glass or solid background, accent color, animation speed, font, order of the apps, app shortcut, opening at login, updates, deleting all stored data with a prompt | [top](../../design/pictures/SettingsGeneral.png), [end](../../design/pictures/SettingsGeneralEnd.png), [font list](../../design/pictures/SettingsFont.png) |
| Juno | API keys or a local model, web search, chat names by AI, effort, upload after selecting, keeping the selection mode | [no key](../../design/pictures/SettingsJuno.png), [key pasted](../../design/pictures/SettingsJunoTyped.png), [rejected](../../design/pictures/SettingsJunoKeyRefused.png), [saved keys](../../design/pictures/SettingsJunoKeys.png), [deleting a key](../../design/pictures/SettingsJunoKeyDelete.png), [local model](../../design/pictures/SettingsJunoLocal.png), [end](../../design/pictures/SettingsJunoEnd.png) |
| Math | Radians or degrees, math font, when the history is cleared | [Math](../../design/pictures/SettingsMath.png) with seven days as the default, [clearing when the computer turns off](../../design/pictures/SettingsHistTime.png), [never clearing](../../design/pictures/SettingsHistNever.png) |
| File Converter | Starting as soon as a type is picked, the folder, when the history is cleared | [Converter](../../design/pictures/SettingsConverter.png) |

![Left: the General tab. Right: the Juno tab with saved API keys in a darker box.](pictures/settings.png)

The left picture shows the General tab. The right picture shows the Juno tab, with the saved keys in the darker box.

### Shared design rules

Every screen is built from the same parts, which are shown on the [components board](../../design/pictures/ComponentsDark.png). A part is changed there first, and every app follows.

- **Color.** Each color has one meaning. The accent marks what is selected or typed in, green means done or copied, and red means failed, invalid, delete or stop.
- **Text.** Text has four sizes: 12, 13, 14 and, for math, 21. Medium weight is only for titles, setting names and main buttons.
- **Space.** Distances are 4, 8, 12, 16 or 24. No part is larger than the space inside its container.
- **Movement.** Nothing bounces. The user can choose Slow, Medium, Fast or Instant, and Fast is the default.
- **Tooltips.** A label beside the pointer names a button without text, except the few that the tab Shared parts lists. Only two tips appear by themselves, and each does so once.
- **Confirmation.** One prompt asks before something is deleted for good, and before something very large starts. It looks the same everywhere, and nothing else asks.

Designs (tab Shared parts): [components in dark](../../design/pictures/ComponentsDark.png) and [in light](../../design/pictures/ComponentsLight.png), [every accent color](../../design/pictures/FilmThemes/), [the tooltips](../../design/pictures/TipRules.png), [the whole program, clickable](../../design/boards/AnimAll.html).

## Technical direction

[App name] is written completely new, in a new repository. It has this base: Tauri 2 with a system part in Rust, and windows in TypeScript and React.

Every app reaches the system through one shared interface (how the parts fit together):

```mermaid
flowchart TB
  M[Master app: icon, app buttons, window, settings, closing]
  J[Juno: selecting, chats, models] --> I
  A[Math: rows, answers, graph] --> I
  F[File Converter: files, types, results] --> I
  L[Apps by others: later, with the library] -.-> I
  M --> I[App interface: name, icon, window size, typing on open, settings tab, tooltips, right-click details]
  I --> S["System part in Rust: opening keys, icon, windows, screen capture, files on disk, updates. The only place that holds API keys"]
  S --> P["AI providers: questions, with the user's key"]
  S --> O[Local models: questions, on this computer]
  S --> D[Folders: converted files, saved work]
```

The apps never talk to the system directly. They use one app interface, and that is what keeps them safe, equal and easy to replace. The later library opens the same interface to other developers.

The tab Basics shows how the program works inside: its parts, opening, saved data, every contact with the internet, and the steps of each app. The tab Speed plan lists what makes these steps faster.

### Privacy and safety

- **Keys.** The system part stores each API key and adds it to requests. The windows know only that a key exists and its last four characters.
- **Selections.** Only the selected area is sent, together with the chat, and only to the chosen provider. The title of the page or window stays on the computer.
- **Permissions.** macOS asks for screen recording, and only Juno needs it. Since macOS 15, it asks again from time to time. Math and File Converter work without it.
- **Files.** Every file is converted on the computer, and none is ever uploaded.
- **Updates.** The program installs only updates that carry a valid signature.

### What an app must declare

Each app states its name, icon and window size, and whether it takes typing as soon as it opens. It also states its settings, its tooltips, and up to three details for the right-click panel. The tab Master app lists every part of this interface. Outside apps and the marketplace come later, and the ideas for them are kept in the tab Library plan.

## How the work is done

The program is built in rounds, and each round builds one part that can be tried on its own. Claude Code reads this plan and the newest designs before it writes anything.

A round ends only with a report and an approval (one round of building):

```mermaid
flowchart TB
  A[Read the plan and the designs] --> B[Build and test] --> C{Tests pass?}
  C -- no --> E[Change the code] --> B
  C -- yes --> R[Report with every failure] --> J[Jeffrey approves] --> N[The next round starts]
```

### Rules for every round

1. **Approval comes first.** Every part of the plan is approved before it is final, and open points are asked rather than guessed.
2. **Failures are not excused.** When a test fails, the code changes to match the test. A test changes only if the test itself is wrong. Every failure is reported at the end of the round.
3. **Code carries no comments.** The only exception is a core part that an outside developer could not follow without one.
4. **Designs are read again.** Any round that touches a screen starts from the current boards. Changes to this plan are listed in the prompt for the round, and they stay rare.
5. **Writing stays complete and on topic.** This holds for plans, prompts and reports.
6. **Settings have no descriptions.** An unclear setting is a design problem, and any description needs approval first. Two sentences are approved: the one under the key field, and [the one under a Gemini or Mistral key](../../design/pictures/SettingsJunoKeyFree.png).
7. **Open design choices are drawn.** Each option gets a test design, so that they can be compared.
8. **Designs are copied exactly.** Every board is made for this program and is final. Claude Code takes each value from the file of the board and improves nothing by itself. Only Jeffrey can accept a difference (SR13).

### Order of building

1. **Base and measurements.** The risky parts are proved first: opening within 100 ms, sleeping, glass and the picture of the screen.
2. **Master app, part 1.** The app buttons, the window, opening, switching, closing and the position on every display. The three apps are still empty.
3. **Master app, part 2.** Settings, the right-click panel, the first launch, the app interface, installers and signed updates.
4. **Master app, test round.** The apps begin only after this round has passed.
5. **The engine of Math.** It has no interface yet, and not one wrong answer is allowed.
6. **Math.**
7. **The graph.**
8. **Selecting with Juno.**
9. **The chat of Juno** with all four providers.
10. **Local models and the setup of Juno.**
11. **File Converter.**
12. **Release 1 as a whole**, on both systems.

The tab Prompts holds the text for each round.

## What is still open

This plan covers the larger parts. The points below are not finished.

- **One decision.** The signatures for macOS and Windows (W10) wait for the first version. This stands at the top of the tab Open decisions. Below it is a list of everything that Claude approved for Jeffrey.
- **Numbers that only a measurement can prove.** Round 1 measures the opening, the memory and the glass on Windows. Round 7 measures the graph, and round 11 the conversions.
- **The law about age.** From January 1, 2027, [a law in California](https://ageverificationlaws.com/us/california/) applies. It expects developers to ask the system or the app store for the age range of a user. Whether it covers a program from its own website must be checked before the first public version.
- **Branding.** The name, the logo, the website and the contact address replace the placeholders once they are chosen.

### The other tabs

If two tabs disagree, the more detailed one counts, and Claude Code reports the difference.

| Tab | What it holds |
| --- | --- |
| Basics | How the program works inside, what is saved, every contact with the internet, every part made by others and its risk (B1 to B17) |
| Master app | Requirements A1 to A105, the General tab of settings, updates, the app interface |
| Math | Requirements MR1 to MR43, the grammar and the solving methods |
| Juno | Requirements JR1 to JR70, the requests, the fixed instructions, every failure |
| File Converter | Requirements CR1 to CR38, the types, the quality, the limits for speed |
| Shared parts | Requirements SR1 to SR13: every color, size, movement, prompt, tooltip and rule for texts |
| Designs | Every board of the canvas with its state, its rules and its round |
| Logic diagrams | Nine flows from the first event to the last |
| Test plan | The kinds of tests, the computers, the limits, the attacks, the report |
| Prompts | The rules for Claude Code and one prompt for each of twelve rounds |
| Open decisions | What waits for a decision, and every rule that was decided |
| Speed plan | Techniques T1 to T22 with their effect on performance and privacy |
| Graph plan | Requirements GR1 to GR14: what the graph draws, how it is used, and its limits |
| Tables and plots | After release 1: tables and regressions in Math, plots and diagrams in Juno |
| Library plan | After release 1: features L1 to L115 for apps by other developers |
