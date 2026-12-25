# Decisions from the design review

## Waiting for Jeffrey

| No. | Question | Recommendation | Where it stands | Status |
| --- | --- | --- | --- | --- |
| W10 | Signing for macOS and Windows | Jeffrey decides this once the first version exists. macOS needs the Apple Developer Program for 99 USD a year. Windows needs SignPath, which is free but accepts only a project that is already published, or a certificate for 150 to 300 USD a year. Building does not wait for it. | Basics, B1 | Open |

### Decided on December 24, 2026

| No. | Subject | Rule | Where it stands | Status |
| --- | --- | --- | --- | --- |
| W1 | Versions of Windows | Windows 11, and Windows 10 in its last version with [a background that is always solid](../../design/pictures/SettingsWin10.png) | A100, Test plan | Approved |
| W2 | Other systems | macOS 14 and later on both kinds of chips. Windows on ARM is tested, but not adapted. | A99, A100 | Approved |
| W3 | Tables and regressions in Math | [Designed](../../design/pictures/MathFit.png) and planned now, built after release 1 | Tables and plots | Approved |
| W4 | Search suggestions of Google under an answer of Gemini | [One row](../../design/pictures/JunoGoogle.png), close to the sources, with the same space before the next question as everywhere | JR65, JR68 | Approved |
| W5 | Plots and diagrams in the answers of Juno | [Designed](../../design/pictures/JunoPlot.png) and planned now, built after release 1 | Tables and plots | Approved |
| W6 | Hidden details in photos, videos and songs | Only date, exposure, camera model, colors, and title, artist, album, cover and chapters of music are kept. Place, names, serial numbers and the small preview are removed. | File Converter, CR38 | Approved |
| W7 | DOCX and PPTX to PDF | Not a part of the program. It waits for the marketplace and comes as an app there. | File Converter, Library plan | Approved |
| W8 | License | MIT, for the program and the library | Basics | Approved |
| W9 | How a table begins in Math | [The button + opens a menu](../../design/pictures/MathAdd.png), because plain notes as in Desmos follow later and need a place there | Tables and plots | Approved |
| W11 | The sentence “Your API key is securely stored on your computer” on Windows | It stays the same on both systems. If another program of the same user reads the key, the user is responsible for that program. | Basics, API keys | Approved |
| W12 | Columns of a table in Math | They are added and deleted in the heading, exactly as in Desmos. | Tables and plots, MT23 and MT24 | Approved |
| W13 | The repository | The program gets a new repository and is written completely new. No code, chats or keys of the old Juno are taken over. | Basics, The parts of the program | Approved |
| W14 | The graph after closing | Closing and opening the window brings the graph back as it was. After a new start of the program it is closed, so that the start stays fast. Hidden curves stay hidden. | Graph plan, GR14 | Approved |
| W15 | Answers of Gemini with a Google search after two years | Juno deletes such an answer without a message. Settings also get a red button that deletes all stored data. | JR70, A103 to A105 | Approved |
| W16 | How long old systems are supported | macOS 14 until the end of 2027 and Windows 10 until October 2028. After that, an old computer keeps its last working version. | A99, A100, Basics (B14, B15) | Approved |
| W17 | Maintenance after release 1 | Jeffrey starts one maintenance round a month with the prepared prompt. | Basics, B12, and the end of the tab Prompts | Approved |
| W18 | Look of the button Delete all | [A red outline](../../design/pictures/SettingsGeneralEnd.png) with red text. Only the button in its prompt is filled in red. | Master app, A103 | Approved |
| W19 | Copying the designs | Claude Code copies every board exactly. Only Jeffrey can accept a difference. | SR13, Test plan, the rules for every round | Approved |

The other questions about the library stand at the end of the tab Library plan. They do not hold up release 1.

## Approved by Claude for Jeffrey

On December 24, 2026, Jeffrey asked Claude to approve the clear points and to leave the hard ones. These points were approved that way. Any of them can be taken back.

| Tab | Points | In short |
| --- | --- | --- |
| Master app, icon and opening | A2 to A6, A8, A10, A11 | No icon in the Dock. A second click closes. The program opens on the display with the pointer, also over full screen, within 100 ms. |
| Master app, buttons and position | A20, A25, A31 to A37 | The strip for more than three apps is not built yet. The window cannot be dragged, and it follows a display that is unplugged. |
| Master app, keys and quitting | ⌘ , and ⌘ Q, A49, A50 | Quit ends everything within two seconds. |
| Master app, right-click panel | A53 to A55, A58 | It is solid over the open program, and a click outside closes only the panel. |
| Master app, first launch and settings | A65, A76 to A78, A104, A105 | The switches of the system for transparency and less motion are followed. Delete all empties everything except converted files (A104, A105). |
| Master app, updates and interface | A80, A81, A84 to A87, A90, “Update failed” | Updates wait until nothing runs, and the program then opens again by itself. |
| Master app, failures and limits | A92 to A94, A97, A98, A101, A102 | It starts again after a crash. A crash is noted only on the computer. English only. |
| Math | MR4 to MR15, MR28 to MR35, MR40 | At most 200 rows, typing as in Desmos, 15 digits when copying, “Too large” beyond 10 to the power of 10,000 |
| Juno | JR11, JR19, JR22, JR28 to JR33, JR39, JR49, JR52, JR56, “Answer failed” | At most ten selections in one question. Three answers can run at once. Storing at the provider is off, and pictures in answers are never loaded. |
| Juno, fixed instructions | The whole text | The old text was for students only. The new one helps everybody and gives the answer first. |
| File Converter | CR2, CR3, CR7, CR8, CR19, CR20, CR24, CR29, CR33, the tables “Quality” and “Speed” | At most 500 files. JPG has quality 90, and PDF pages have 200 dots per inch. |
| Shared parts | Four more curve colors, the contrast rule, the delay of labels | Teal, gold, brown and sky for curves 5 to 8 |
| Basics | Keychain and the encryption of Windows for keys, two pages, normal files, the contacts, B8 to B11 and B13 to B17 | The sentence under the key field therefore stays as it is. Parts made by others have exact versions, one place in the code and an own copy. |
| Speed plan | T1 to T22 | Each one must prove its gain, or it is removed again. |
| Graph plan | All limits and targets | They are measured in round 7. |
| Test plan and prompts | All rules, twelve rounds, the ninth in three parts | No prompt is sent before Jeffrey has approved the whole plan. |

An independent review of every board found 37 points without a rule. A second review, with the master app first, added S5 to S17, J24 to J26, M7, M8 and C5. All of these rules are approved and part of the plan.

## Master app

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| S1 | Esc | Two presses close everything. The first closes [whatever is open inside the window](../../design/pictures/EdgeS7.png), and the second closes the program. With nothing open, one press is enough. | Approved |
| S2 | Clearing the history | The choices are [“After a set time”](../../design/pictures/SettingsMath.png), [“When computer turns off”](../../design/pictures/SettingsHistTime.png) and [“Never”](../../design/pictures/SettingsHistNever.png). The default is seven days after the last change (MR39). The second choice covers a restart, a shutdown and a system update. An update of the program alone clears nothing. | Approved |
| S3 | A hidden tray icon | The first tip points at the icon, or at the arrow that hides it. [Its place is read from the system](../../design/pictures/EdgeS1b.png), so it is right on every screen size. | Approved |
| S4 | Keys that another app uses | [“Already used”](../../design/pictures/EdgeS2c.png) shows for two seconds, and then [the old keys return](../../design/pictures/EdgeS2d.png). | Approved |
| S5 | The icon is not visible | The program opens where the icon would be: top right on macOS, bottom right on Windows, 16 pixels from the edge. The first tip [stands in the bar itself](../../design/pictures/EdgeS1w.png), so it covers no button. | Approved |
| S6 | The program is open beside other windows | The program stays above other windows, except [windows opened by its own links](../../design/pictures/EdgeS9.png). While it is open, it never changes the display. The keys 1 to 3 and Esc work only while it has the focus. With the focus on another window, Option Shift S gives the focus back instead of closing the program. | Approved |
| S7 | Who gets the keyboard | Opening gives the keyboard to the program. A click on another window gives it back, and the number badges disappear. Closing returns to the window that was in use before. | Approved |
| S8 | Quit or Restart while work runs | Quit and Restart end the program at once, and no prompt appears. A running answer stops, and its text so far is kept. When Juno opens again, the chat shows [“Response interrupted” with Retry](../../design/pictures/JunoInterrupted.png), which asks the same question again. A conversion pauses, and it continues only after a click on Resume. The × button only closes the window, so an answer and a conversion continue. | Approved |
| S9 | Another program already uses Option Shift S | This is checked at every start, and most of all when [App name] starts for the first time. The keys then do not open it, so the first tip [names only the icon](../../design/pictures/EdgeS1b.png). Settings show the keys in red with “Already used” until the user sets others. New keys need Option, Command or Control on macOS, or Alt or Ctrl on Windows, and one more key. | Approved |
| S10 | Updates | [Every state](../../design/pictures/EdgeS8.png) stands in one row in settings. A new version is downloaded in the background, and it installs only after a click on Restart. The right-click panel then says “Restart to update”. | Approved |
| S11 | Esc while selecting | Esc cancels only the selection that is being drawn. Everything returns to how it was before the selection began, including the window, the chat and earlier selections. A mode that is only switched on does not count as open, so Esc then closes the program. | Approved |
| S12 | What the program does while it is closed | The closed program stays in memory, because loading its window again would delay every opening. It does no work, except finishing an answer or a conversion that was already running. On Windows, its window is then [suspended](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync), which lowers its memory use. The first round measures its memory on the slow computers. It holds only pictures then, so the measured value cannot be the limit for the finished program. Jeffrey sets that limit in megabytes after the first round (A95). | Approved |
| S13 | Opening at login | Only the icon appears. The window opens by itself only once, after the installation. | Approved |
| S14 | Leaving settings | Done and the pressed settings button both return to the app. A click on an app button closes settings and opens that app. | Approved |
| S15 | An app crashes | This is rare. It happens only through a bug, or when the system ends a window because the memory is full. No message appears. The app starts again by itself and shows the saved work. A message such as [“Currency stopped”](../../design/pictures/LibStopped.png) is kept only for apps by other developers, which come later. | Approved |
| S16 | Using only the keyboard | A ring shows which button Return would press. It appears [when the user presses Tab](../../design/boards/AnimMaster.html), and the next mouse click hides it. Tab goes through every button in reading order, and Shift Tab goes back. In a setting with options, [Tab goes through each option](../../design/pictures/FocusTab.png), and Return chooses the one with the ring. The arrow keys are not used. One board shows [the ring in every place](../../design/pictures/FocusKeys.png). | Approved |
| S17 | More than four apps | The row opens with the active app in view, and [both ends have the same spacing](../../design/boards/AnimMaster.html). The keys 1 to 9 always work, also for apps out of view. Release 1 has only three apps. | Approved |

## Juno

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| J1 | Turning a mode off | A click without dragging, or a click on the active mode, turns it off. The tip [“Click a mode to select again”](../../design/pictures/JunoModeOff.png) shows the first time only. | Approved |
| J2 | Unsent questions | Each chat keeps [one unsent draft](../../design/pictures/JunoDraft.png). Only its text is stored, and a temporary chat keeps none. | Approved |
| J3 | The window covers the page | The window, the selection buttons and the app buttons [all hide](../../design/pictures/JunoBox.png) from the press of the mouse until its release. | Approved |
| J4 | The program in a picture | The program is never in a picture, and every mode works on every display. | Approved |
| J5 | Selection too large | The message [“Selection too large, select a smaller area”](../../design/pictures/FilmChat/) stays. The failed picture is left out of later requests, so the chat goes on. | Approved |
| J6 | Which model Retry uses | Retry uses the model that the message box shows. | Approved |
| J7 | Failures that the user can fix | Open settings and Add credit [turn into Retry](../../design/pictures/JunoLoop.png) once they are pressed. If the question fails again, the first button returns. | Approved |
| J8 | Retry on an earlier answer | [Every answer has Retry](../../design/pictures/JunoRetry.png), and it [deletes that answer and everything after it](../../design/pictures/JunoRetryDone.png). | Approved |
| J9 | An edited question | Sending [an edited question](../../design/pictures/EdgeJ10d.png) deletes everything after it. | Approved |
| J10 | Room for the buttons | A row under every question and answer [always stays free](../../design/pictures/EdgeJ10c.png), so nothing moves when the buttons appear. | Approved |
| J11 | Confirmation prompt | [One prompt](../../design/pictures/PromptAll.png) is used in all six places. It asks before deleting [a key](../../design/pictures/SettingsJunoKeyDelete.png) or [a chat](../../design/pictures/EdgeJ9c.png), and it replaces Undo. Before a fork, it says [that the copy is saved](../../design/pictures/JunoForkTemp.png). | Approved |
| J12 | The key in use is deleted | Settings and the message box read the same list inside the program, so the change shows at once and needs no internet. The model selector reads [“Select model” in red](../../design/pictures/JunoKeyGone.png), and Send is off. No question goes through until the user picks a model. An answer that is already running finishes. | Approved |
| J13 | Chats during setup | The chats button stays in the top bar of [the setup list](../../design/pictures/FilmSetup/). | Approved |
| J14 | The sentence about safe storage | It stands under [the key field](../../design/pictures/SettingsJuno.png) at all times. [“API key rejected”](../../design/pictures/SettingsJunoKeyRefused.png) appears above it. | Approved |
| J15 | Checking a key | [Submit appears](../../design/pictures/SettingsJunoTyped.png) with the first character. The key is checked only after Submit, and Submit leaves once the key is saved. If the key fits several providers, [only the probable ones are listed](../../design/pictures/SettingsJunoKeyAsk.png). [Other](../../design/pictures/SettingsJunoKeyOther.png) opens a list of the rest. | Approved |
| J16 | Models that read only text | The selection modes are off, and a chat with a picture shows [“This model cannot see images”](../../design/pictures/JunoLocalText.png) with Open settings. | Approved |
| J17 | Name of a local model | The message box shows its name, and [the selector](../../design/pictures/JunoLocalMenu.png) lists the models found on the computer. | Approved |
| J18 | No internet, or the local program is closed | A local model [works without internet](../../design/pictures/JunoLocalOff.png). If its own program is closed, [“Local model not running”](../../design/pictures/JunoLocalDown.png) shows with Retry. | Approved |
| J19 | Models without effort levels, keys without access | [Effort is off](../../design/pictures/JunoEffortOff.png) for a model without levels. If a key has no access to the default model, Auto uses the next weaker one. It never uses a stronger one by itself, because that costs more. If no weaker model is available, the selector reads “Select model”. | Approved |
| J20 | Fork in a temporary chat | [The prompt asks first](../../design/pictures/JunoForkTemp.png), and then the copy opens as [a normal, saved chat](../../design/pictures/JunoForkTempDone.png). | Approved |
| J21 | Typing while an answer runs | Return adds the question to the chat, where it [looks like a sent message](../../design/pictures/JunoQueue.png). It is answered by itself when the running answer ends. [Send now](../../design/pictures/JunoQueueNow.png) stops that answer, keeps its text and asks at once. | Approved |
| J22 | List of sources | [The list](../../design/pictures/JunoCiteA.png) shows while the pointer is on it or on its line, and leaves with the pointer. | Approved |
| J23 | Name of the setting | The setting is called [“Auto-upload selection”](../../design/pictures/SettingsJunoEnd.png) and has a switch. | Approved |
| J24 | A key is submitted without internet | “Connection lost” stands under the field. The key stays in the field, and Submit stays active, so a good key never looks rejected. | Approved |
| J25 | A model is no longer available | The list of a provider is read at most once a day, and only when Juno is used. If a provider answers that a model is gone, its list is read once more. The model then leaves the selector, and the message offers [“Select model”](../../design/pictures/JunoModelGone.png). Once a model is picked, the button turns into Retry. | Approved |
| J26 | Typing right after opening | Selections come first, so typed characters do not go into the message box. Typing starts after a click on the message box. Until then, the keys 1 to 3 switch the apps. | Approved |

## Math

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| M1 | Equations with several or endless roots | [Each root has its own box](../../design/pictures/RootsOne.png), and a click copies one. The row shows at most three, and Math calculates up to 100. [A row below uses every root](../../design/pictures/RootsBelow.png). Endless roots are calculated, and [the graph shows them](../../design/pictures/GraphRoots.png). | Approved |
| M2 | The graph | The graph is part of the first version and is built directly after Math. Its limits for speed and size are in the tab “Graph plan”. | Approved |
| M3 | Which roots come first | Roots go from small to large. | Approved |
| M4 | Took too long | Solving stops after ten seconds, and [no Retry](../../design/pictures/EdgeM5.png) follows. The row solves again when it is edited. | Approved |
| M5 | A value past the end of its slider | The value never changes. Only the end that was passed moves, so that [the new value stands in the middle](../../design/pictures/MathWide.png). With k = 50, the slider runs from −10 to 110. | Approved |
| M6 | Copying a fraction | The form on the screen is copied, so 13/12 is copied as 13/12. | Approved |
| M7 | Place of the graph icon | Every row that can be drawn has the icon [beside ×](../../design/pictures/RootsOne.png). With the graph closed, a click opens it. With the graph open, a click hides or shows the curve. | Approved |
| M8 | Long lists | If the user types a list, the answer is also [a list in one box](../../design/pictures/MathList.png). A click copies the whole list with its brackets. A list that is too long scrolls sideways inside its box. Roots are not a typed list, so they keep one box each and the limit of three. | Approved |

## File Converter

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| C1 | Very many or very large results | [The prompt asks](../../design/pictures/ConvMany.png) before more than 20 files or more than 500 MB are made. Several results from one file go into a folder with its name. | Approved |
| C2 | Not enough space, or the folder is gone | A quick estimate runs before Start, and [the prompt asks](../../design/pictures/ConvSpace.png) if the result does not fit. When saving fails, a message with its own button says [“Disk full”](../../design/pictures/ConvFull.png) or [“Folder not found”](../../design/pictures/ConvGone.png). | Approved |
| C3 | Locked PDF | A wrong password turns the field red, and [“Wrong password” stands under it](../../design/pictures/ConvPassword.png). Start [skips files that are still locked](../../design/pictures/ConvLocked.png). | Approved |
| C4 | Skipped files after converting | [Their rows return to normal](../../design/pictures/ConvSame.png), because the next type may fit them. | Approved |
| C5 | The folder is missing or the disk is full | A message with its own button keeps its place at the bottom of the box. The files scroll above it and never overlap it. For [a full disk](../../design/pictures/ConvFull.png), the button opens the storage page in the settings of the computer. Resume continues once there is space. For [a missing folder](../../design/pictures/ConvGone.png), the user chooses another one, and the conversion then resumes by itself. | Approved |
