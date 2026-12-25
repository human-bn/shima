# Master app

This tab states everything that the master app does in release 1. Every requirement has a number, and the tests and prompts will refer to it.

“Approved” means that Jeffrey has decided the rule, or that Claude approved it at his request. The tab Open decisions lists the second kind. “Proposed” fills a gap and may not be built before he approves it. If a design and this tab disagree, Claude Code stops at that point and reports it.

## The icon

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A1 | The program has one icon, in the menu bar on macOS and in the tray on Windows. | The icon is found by its name on both systems. | Approved |
| A2 | It has no icon in the Dock and no button in the taskbar. | Both are read while the program is open. | Approved |
| A3 | The icon is orange only while the program is open. Otherwise it has the color of the other icons in the bar. | Pictures of the bar are compared in light and dark. | Approved |
| A4 | A click on the icon opens the program. A second click closes it. | Ten clicks give five openings and five closings. | Approved |
| A5 | A right click, or Control and a click on macOS, opens the right-click panel. | Both ways are tried with the program open and closed. | Approved |
| A6 | The program runs only once. Starting it again opens the one that is running. | The program is started twice, and one process is left. | Approved |

## Opening

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A7 | Option Shift S on macOS and Alt Shift S on Windows open the program over any other window. | The keys are pressed in five other programs. | Approved |
| A8 | It also opens over a program in full screen, and it stays visible when the user changes the desktop. | A video in full screen and a second desktop are used. | Approved |
| A9 | It opens on the display in use. | Two displays are used, with the keys and with the icon. | Approved |
| A10 | The display in use is the one with the pointer. After a click on the icon, it is the display with that icon. | The pointer stands on each display once. | Approved |
| A11 | The app buttons and the window are visible within 100 ms of the key press. | 95 of 100 openings must pass on each slow computer, and 999 of 1,000 on a usual computer. | Approved |
| A12 | The buttons fan out from the first button in 160 ms. The window needs no wait for this movement. | The movement is recorded and compared with the board. | Approved |
| A13 | The first app in the order of the settings opens. | Each app is placed first once. | Approved |
| A14 | The keyboard belongs to the program as soon as it opens. | A key pressed right after the shortcut reaches the program. | Approved |
| A15 | Juno opens with a new, empty chat. Math opens with its saved rows, and File Converter with its saved files. | Each app is closed with content and opened again. | Approved |
| A16 | If an answer was running when the program closed or quit, Juno opens with that chat. In every other case it opens with a new, empty chat. | The program is closed and quit during an answer. | Approved |

Designs: [each app opening first, steps 2 to 6](../../design/pictures/FilmMaster/) (A13 to A15), [the movement, “Fan out from the first button”](../../design/boards/AnimMaster.html) (A12), [a chat that was interrupted](../../design/pictures/JunoInterrupted.png) (A16).

## App buttons and switching

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A17 | The row shows Juno, Math and File Converter in the order of the settings. A thin line, Settings and × follow. | The row is compared with the board. | Approved |
| A18 | The app in use has a ring in the accent color. The settings button is filled with a light color while settings are open. | Every state is compared with the board. | Approved |
| A19 | A click on another button changes the app in the same place. The window changes its size in 160 ms. | All six changes between the three apps are recorded. | Approved |
| A20 | The new app is visible within 100 ms of the click or key. | The same numbers as in A11 must pass. | Approved |
| A21 | The keys 1 to 3 change the app while the program has the keyboard and no text field is in use. | The keys are pressed with and without a text field in use. | Approved |
| A22 | Small numbers stand on the buttons right after opening. They leave with the first click or key. | The numbers are checked before and after each action. | Approved |
| A23 | An app that takes typing at once never shows the numbers. In release 1 this is Math. | Math is opened first and by changing to it. | Approved |
| A24 | Rows, chats, an answer and a conversion continue unchanged while another app is shown. | The app is changed during an answer and during a conversion. | Approved |
| A25 | The strip that scrolls for more than three apps is designed but not built in release 1. | None, because release 1 has three apps. | Approved |

Designs: [the row with its ring and numbers, steps 2 to 6; the settings button, step 10](../../design/pictures/FilmMaster/) (A17, A18, A22), [changing the app, “Juno, Math, File Converter, Juno”](../../design/boards/AnimMaster.html) (A19), [the ring of the keyboard](../../design/pictures/FocusKeys.png) (S16).

## Sizes and positions

All sizes are in the units of the system, so they grow with its scaling.

| Part | Size | Distance |
| --- | --- | --- |
| App button | 40 × 40, round | 8 between two buttons |
| Line before Settings | 1 × 20 | 12 on each side |
| Number on a button | 15 × 15 | On the lower right edge of the button |
| Selection buttons of Juno | 44 high, as wide as the row of buttons | 12 to the row and 12 to the chat |
| Juno | 420 × 480 | 12 to the part before it |
| Math | 420 × 440, or 822 × 440 with the graph | 12 to the row of buttons |
| File Converter | 560 × 307 | 12 to the row of buttons |
| Settings | 600 × 480 | 12 to the row of buttons |
| Right-click panel | 320 wide, as high as its content | 6 below the menu bar, 12 above the taskbar |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A26 | On macOS the row stands 12 below the menu bar, centered under the icon. The window stands below it. | Every app is compared with its board. | Approved |
| A27 | On Windows the row stands 12 above the taskbar, centered above the icon. The window stands above it. | Every app is compared with its board. | Approved |
| A28 | The left edge of the window is the left edge of the row. If the window would leave the display, it moves left. | The icon is placed at five positions in the bar. | Approved |
| A29 | Everything stays at least 16 from the left and right edges of the display. | The same five positions are used. | Approved |
| A30 | If the icon is not visible, the program opens at the top right on macOS and at the bottom right on Windows. | The icon is hidden on both systems. | Approved |
| A31 | On a low display, Juno, Math and Settings get shorter and stay 16 from the edge. Juno and Settings keep at least 320, and Math keeps at least 240. | A display of 1366 × 768 at 125 and at 150 percent is used. | Approved |
| A32 | On a narrow display, the graph gets narrower, and the rows keep their width of 380. | A display of 1366 × 768 at 175 percent is used, which is 780 wide. | Approved |
| A33 | If its display is unplugged, the program moves to the one that is left and keeps its content. | A display is unplugged during an answer and during a conversion. | Approved |
| A34 | If the taskbar stands at another edge, the program uses the corner that is closest to the icon. | Every position that Windows offers is used. | Approved |
| A35 | The program cannot be moved by dragging. Only the graph can be made wider. | The window is dragged at each part. | Approved |
| A36 | A click between the visible parts reaches the window behind. | A button behind each gap is pressed. | Approved |
| A37 | Text and icons are sharp at a scaling of 100, 125, 150 and 200 percent. | Pictures at each scaling are compared. | Approved |

Designs: [macOS, steps 2 to 6 (A26); Windows, steps 8 to 10 (A27); two displays, step 21 (A33); small displays, steps 22 and 23 (A31, A32)](../../design/pictures/FilmMaster/).

## Focus and keys

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A38 | The program stays above other windows. If one of its links opens a window, the program goes behind it. As soon as another window is used, the program stands above all again. | A source of an answer is opened, and then another program. | Approved |
| A39 | While it is open, the program never changes the display by itself. A33 is the only exception. | The pointer and the focus move to the other display. | Approved |
| A40 | A click on another window gives that window the keyboard. The program stays open, and its numbers leave. | Text is typed into the other window. | Approved |
| A41 | Closing gives the keyboard back to the window that had it before. | Text is typed right after closing, without a click. | Approved |
| A42 | The program is never part of a picture that Juno takes. | A selection covers the whole program in each mode. | Approved |

The keys below work only while the program has the keyboard, except the first one.

| Keys on macOS | Keys on Windows | What they do | Status |
| --- | --- | --- | --- |
| Option Shift S | Alt Shift S | They open the closed program. They close it while it has the keyboard, and otherwise they give it the keyboard. | Approved |
| 1 to 3 | 1 to 3 | They change the app, as A21 says. | Approved |
| Esc | Esc | The first press closes whatever is open inside the window. The second closes the program. | Approved |
| Tab, Shift Tab | Tab, Shift Tab | The ring moves to the next or the last button, or option of a setting. The next click hides it. | Approved |
| Return | Enter | The button or option with the ring is pressed. | Approved |
| ⌘ , | Ctrl , | Settings open. | Approved |
| ⌘ Z, ⇧⌘ Z | Ctrl Z, Ctrl Shift Z and Ctrl Y | Undo and Redo in Math, and in every text field. | Approved |
| ⌘ C, ⌘ V, ⌘ X, ⌘ A | Ctrl C, Ctrl V, Ctrl X, Ctrl A | The usual meaning in every text. | Approved |
| ⌘ Q | None | The program quits. | Approved |

The arrow keys do not move the ring. Open inside the window are a menu, a prompt, settings and a selection that is being drawn. Esc in a prompt means Cancel.

Designs: [what each press of Esc closes](../../design/pictures/EdgeS7.png) (S1), [the ring in every place](../../design/pictures/FocusKeys.png) and [on the options of a setting](../../design/pictures/FocusTab.png) (S16), [a browser window in front](../../design/pictures/EdgeS9.png) (A38).

## Closing, quitting and restarting

| What the user does | Window | Answer that is running | Conversion that is running | Temporary chat |
| --- | --- | --- | --- | --- |
| Presses ×, Esc or the shortcut | Closes | Continues and is saved | Continues | Ends |
| Changes the app | Shows the other app | Continues and is saved | Continues | Stays |
| Chooses Quit | Closes, and the program ends | Stops, and its text is kept | Pauses | Ends |
| Chooses Restart for an update | Closes, and the program starts again | Stops, and its text is kept | Pauses | Ends |
| Turns the computer off | As with Quit | As with Quit | As with Quit | Ends |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A43 | Closing, quitting and restarting ask nothing. | Each one is done in every state of every app. | Approved |
| A44 | A click outside the program does not close it. | Ten other windows are clicked. | Approved |
| A45 | Esc while an area is being drawn cancels only this drawing. Everything returns to the state before it. | Esc is pressed during a first and a second selection. | Approved |
| A46 | A chat whose answer was stopped by Quit shows “Response interrupted” in red, with Retry. | The program is quit during an answer and opened again. | Approved |
| A47 | A conversion that was paused by Quit never continues by itself. After a click on Resume, the interrupted file starts from its beginning. | The program is quit during the third of five files. | Approved |
| A48 | Finished files stay in the list and are not made again. | The same five files are used. | Approved |
| A49 | Quit ends every part of the program within two seconds. | All processes are counted after two seconds. | Approved |
| A50 | The next opening never shows the old picture for a moment. | The first frame of 100 openings is recorded. | Approved |

Designs: [an interrupted answer](../../design/pictures/JunoInterrupted.png).

## The right-click panel

From top to bottom, the panel holds these parts:

1. The logo, the name, the keys of the shortcut and the button Open.
2. One row for each app, in the order of the settings, with up to three details under it.
3. “Settings…” with its keys.
4. “Check for updates…” with the number of the version, or “Restart to update” with the new number.
5. “Quit” with its keys.

| Detail | What it shows | Its button | A click on the detail |
| --- | --- | --- | --- |
| Answer that is running | Name of the chat and three dots | Stop | Opens that chat |
| Finished answer | Green check, name of the chat, “Answered” | None | Opens that chat |
| Last answer of Math | The value on the row of the app | Copy | Opens Math at that row |
| Conversion that is running | “2 of 5 to PNG”, the percentage and a bar | Stop | Opens File Converter |
| Finished conversion | Green check and “4 files to PNG” | Show in Downloads | Opens File Converter |
| Failed file | Red sign, the name of the file and the reason | None | Opens File Converter at that file |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A51 | The panel opens without opening the program. | The panel is opened with the program closed. | Approved |
| A52 | With the program open, the panel appears in front of it, and the program stays open. | The panel is opened over each app and over settings. | Approved |
| A53 | Over the open program, the panel is solid, so nothing shines through its text. | The board is compared on both systems. | Approved |
| A54 | Esc or a click outside closes only the panel. | Both are done with the program open and closed. | Approved |
| A55 | Open closes the panel and opens the program. If the program is open, it gets the keyboard. | Open is pressed in both states. | Approved |
| A56 | Each app shows at most three details, the newest first. Finished and failed ones leave when that app is opened. Running work and the last answer of Math stay. | Five conversions are finished with the program closed. | Approved |
| A57 | The panel changes while it is open, for example the percentage. | A conversion runs while the panel is open. | Approved |
| A58 | Stop and Copy leave the panel open. Every other click closes it. | Each row and button is pressed. | Approved |

“Check for updates…” opens the program with the update row of settings and starts the check.

Designs: [while work runs, step 15; the chat that a click opens, step 16; after the work, step 17; with nothing running, step 18; what an app can show, step 19](../../design/pictures/FilmMaster/) (A56 to A58), over the open program on [macOS](../../design/pictures/TrayOpen.png) and [Windows](../../design/pictures/TrayOpenWin.png) (A52, A53).

## The first launch

| When | Text of the tip |
| --- | --- |
| macOS | Click here or press Option Shift S to open |
| Windows, the icon is visible | Click here or press Alt Shift S to open |
| Windows, the icon is hidden behind the arrow | The icon is in here. Alt Shift S also opens it |
| The keys belong to another program | Click here to open |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A59 | At its very first start, the program shows its window, with Juno. On Windows the installer starts it. On macOS the user starts it once from the folder Applications. | A fresh installation is started on both systems. | Approved |
| A60 | The tip stands in the bar itself, left of the icon or of the arrow. It covers no part of the program. | Eight screen sizes are compared with the board. | Approved |
| A61 | The next click or key closes the tip, and it never returns. | The program is started five times. | Approved |
| A62 | On macOS, Juno shows the steps Allow Screen Recording, Restart and Connect a model. If macOS shows no question after the first click, its settings open on the page for screen recording. | Every step is done, and then the first one is skipped. | Approved |
| A63 | On Windows, Juno starts with the step Connect a model. | Every step is done. | Approved |
| A64 | After the restart in the list, the program opens by itself at the next step. | The permission is given, and Restart is pressed. | Approved |
| A65 | Math and File Converter work during the setup, without a key and without a permission. | Both are used before the first step is done. | Approved |

If macOS has no room for the icon, the tip says “Press Option Shift S to open”. If these keys are taken too, starting the program again opens it (A6).

Designs: [the tip on eight screens](../../design/pictures/EdgeS1b.png) and [with a hidden icon on Windows](../../design/pictures/EdgeS1w.png) (A60), [the setup on macOS, steps 1 to 8, and on Windows, steps 9 to 11](../../design/pictures/FilmSetup/) (A62 to A64).

## Settings and the General tab

| Setting | Control | Values | First value |
| --- | --- | --- | --- |
| Theme | Buttons | System, Light, Dark | System |
| Background | Buttons | Glass, Solid | Glass |
| Accent color | Four circles | Orange, Blue, Violet, Rose | Orange |
| Animation speed | Slider with four steps | Slow, Medium, Fast, Instant | Fast |
| Font | List | System, Geist, Inter, IBM Plex Sans, Figtree, Manrope | System |
| Apps | Rows that can be dragged | Order of the three apps | Juno, Math, File Converter |
| App shortcut | Keys that are pressed | At least one of Option, Command, Control, Alt or Ctrl, and one more key | Option Shift S, Alt Shift S |
| Open at login | Switch | On, off | On |
| Version | Button | See “Updates” | Check for updates |
| Stored data | Red button | See A103 to A105 | Delete all |

All first values are approved.

| Animation speed | Small changes | Medium changes | Large changes |
| --- | --- | --- | --- |
| Slow | 160 ms | 240 ms | 320 ms |
| Medium | 120 ms | 180 ms | 240 ms |
| Fast | 80 ms | 120 ms | 160 ms |
| Instant | 0 ms | 0 ms | 0 ms |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A66 | Settings take the place of the app in the window. They open on the tab of the app in use. | Settings are opened from each app. | Approved |
| A67 | Done or the settings button returns to the app. An app button closes settings and opens that app. | Each way is tried from each tab. | Approved |
| A68 | Every change applies at once to all parts of the program, including the app buttons. No button saves. | Each value is chosen, and every app is compared. | Approved |
| A69 | No setting has a description. | The texts are compared with the board. | Approved |
| A70 | The tabs stay in place while the page scrolls. | Each tab is scrolled to its end. | Approved |
| A71 | Dragging an app changes the order of the buttons, the number keys and the app that opens first. | Every order is set once. | Approved |
| A72 | After a click on the keys, the field says “Press the new keys”. Esc keeps the old ones. | New keys, Esc and keys without a modifier are pressed. | Approved |
| A73 | If the system reports that the new keys are taken, or if they belong to the system itself, “Already used” stands beside them in red for two seconds. Then the old keys return. | The keys of a second test program are chosen. | Approved |
| A74 | If the keys are taken at any start of the program, they stay red in settings until the user sets others. | A test program takes the keys before the installation. | Approved |
| A75 | Background changes every surface that is glass on the boards: the buttons, the windows and the panel. | Both values are compared with their boards. | Approved |
| A76 | On macOS, the system draws the glass. On Windows, the first round tests whether the system can blur these shapes. | The result is reported with pictures and frame times. | Approved |
| A77 | If transparency is turned off in the system, the background is solid, whatever the setting says. | The switch of each system is changed. | Approved |
| A78 | If the system asks for less motion, nothing moves, and parts only fade. | The switch of each system is changed. | Approved |
| A103 | The last row of General is “Stored data” with the button Delete all, which has a red outline and red text. It opens a prompt, and only the red button in that prompt deletes. | Cancel, Esc and a click outside are tried. Nothing may be deleted. | Approved |
| A104 | It deletes all chats with their selections, the rows of Math, the list of files, all API keys, all settings, every second copy (A93) and the notes about crashes. Converted files and originals are never touched. | The folder of the program, the Keychain and the storage of Windows are searched afterwards for test data of every kind. | Approved |
| A105 | Running answers and conversions stop first. Afterwards the window stays open on General with the first values, and every app is empty. The tip of the first launch does not return. A deletion that was interrupted is finished at the next start. | It is pressed during an answer and a conversion, and the program is stopped by force in the middle. | Approved |

Designs of the tab General: [its top](../../design/pictures/SettingsGeneral.png) (A66 to A69), [its end](../../design/pictures/SettingsGeneralEnd.png) (A70, A71), [the open list of fonts](../../design/pictures/SettingsFont.png), [the interface in each font](../../design/pictures/FontsUI.png), [light](../../design/pictures/SettingsLight.png), [every accent color](../../design/pictures/FilmThemes/) and [Background on Solid](../../design/pictures/SettingsSolid.png) (A68, A75).

Designs of the row Stored data: [the red button at the end of General](../../design/pictures/SettingsGeneralEnd.png) (A103) and [its prompt](../../design/pictures/SettingsDeleteAll.png) (A103 to A105).

Designs of the shortcut, in their order: [the pointer on the keys](../../design/pictures/EdgeS2a.png), [waiting for new keys](../../design/pictures/EdgeS2b.png) (A72), [keys that are taken](../../design/pictures/EdgeS2c.png), [the old keys are back](../../design/pictures/EdgeS2d.png) (A73).

Designs of the background on Windows: [glass](../../design/pictures/WinGlassA.png) and [solid](../../design/pictures/WinGlassB.png) (A75, A76). [Every movement in settings](../../design/boards/AnimSettings.html) can be played. The other tabs of settings stand in the tabs of their apps.

## Updates

| State | Text in the row | At the right |
| --- | --- | --- |
| Nothing was checked yet | Version 1.0.0 | Check for updates |
| Checking | Version 1.0.0 | Three dots |
| No newer version, for three seconds | Version 1.0.0 | Up to date |
| No internet | Version 1.0.0 | “Connection lost” in red, and Retry |
| Damaged download or wrong signature | Version 1.0.0 | “Update failed” in red, and Retry |
| Downloading | Version 1.0.0 | Downloading 40% |
| Ready | Version 1.1.0 is ready | Restart |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A79 | The program looks for a new version once a day and downloads it in the background. | A test server offers a new version. | Approved |
| A80 | Both wait until the program is closed and nothing runs. A click on Check for updates starts them at once. | The connections are recorded during an answer and a conversion. | Approved |
| A81 | A failed check without a click shows nothing and is repeated on the next day. | The internet is turned off for a day. | Approved |
| A82 | Only a newer version with a valid signature is installed. Any other one is deleted. | An update with a wrong signature and an older version are offered. | Approved |
| A83 | Nothing is installed without a click on Restart or on “Restart to update”. | The program is quit and started while an update is ready. | Approved |
| A84 | After the restart, the program opens by itself in the app that was in use. All settings, chats, rows, files and keys are still there. | An update is installed over full test data. | Approved |
| A85 | An update never asks for the screen recording permission again. | Two signed versions are installed after each other on macOS. | Approved |

Design: [every state](../../design/pictures/EdgeS8.png). The state “Update failed” is new.

## The app interface

Juno, Math and File Converter use only this interface to reach the master app and the system. It is the core part that outside developers use later, so its code may carry comments.

| What an app states | Meaning | Juno | Math | File Converter |
| --- | --- | --- | --- | --- |
| Name and icon | For the button, the settings and the panel | Juno | Math | File Converter |
| Size | Width and height, and a second size if it has one | 420 × 480 | 420 × 440 and 822 × 440 | 560 × 307 |
| Takes typing at once | A23 | No | Yes | No |
| Extra buttons | A row between the app buttons and the window | Box, Freeform, Screen | None | None |
| Settings | Its tab, built only from the shared parts | Yes | Yes | Yes |
| Tooltips | Kind, text and side of each one | Yes | Yes | Yes |
| Details for the panel | At most three | Answers | Last answer | Conversions and failed files |
| Access | What it may ask the system part for | See the tab Basics | See the tab Basics | See the tab Basics |

| Moment | What the app is told | What it must do |
| --- | --- | --- |
| Load | Its saved data and the settings | Draw its first picture hidden |
| Show | The size that is free on the display | Show its content within 100 ms |
| Hide | Nothing more | Stop every movement |
| Reset | The program is closed | Return to its starting state |
| Quit | The program ends | Hand over unsaved data within one second |
| Restart after a crash | Its saved data | Show the saved work without a message |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A86 | An app reaches the system only through this interface. Every other request is refused. | A test app asks for each kind of access that it did not state. | Approved |
| A87 | One app cannot read the data of another app. | The test app asks for the chats of Juno. | Approved |
| A88 | An app uses only the shared parts, colors, sizes, icons and the shared waiting dots. | A check rejects every other value in the code. | Approved |
| A89 | Developers decide whether their app has tooltips and which details it shows in the panel. | The test app uses none, and then all of them. | Approved |
| A90 | A fourth app can be added without changing the code of the master app. | The test app is added in the test round. | Approved |

In release 1, the three apps share one web page. A86 and A87 therefore protect only against mistakes in the code. Real separation comes with the library.

Designs: [what an app can show in the panel, step 19](../../design/pictures/FilmMaster/) (A89), [every shared part](../../design/pictures/ComponentsDark.png) (A88), [the tooltips](../../design/pictures/TipRules.png) (A89).

## Failures

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| A91 | If the web page crashes, it starts again by itself, and every app shows its saved work. No message appears. | The page is stopped by force in every state of every app. | Approved |
| A92 | If the whole program crashes, the system starts it again as an icon in the bar. After three crashes in a minute it stays closed, and on Windows also after a crash in its first minute. | The program is made to crash once and then three times. | Approved |
| A93 | The program keeps the last good copy of each saved file and uses it if the newest one cannot be read. | Each file is damaged on purpose. | Approved |
| A94 | A crash is written into a file on the computer. That file holds no questions, rows, file names or keys, and it is never sent. | The file is read after each forced crash. | Approved |

## Limits

| No. | Subject | Limit | Status |
| --- | --- | --- | --- |
| A95 | Memory while closed | A number in megabytes for the finished program. Jeffrey sets it after the measurements of round 1. After release 1, no version may need 10 percent more than the last. | Approved |
| A96 | Work while closed | None, except a running answer, a running conversion and the update of A79 | Approved |
| A97 | Movement | In the recorded scenes, at most 1 of 100 frames is late on a slow computer, and at most 1 of 1,000 on a usual computer | Approved |
| A98 | Internet | Only the contacts in the table of the tab Basics | Approved |

Every limit is measured on the three slow computers of the tab Test plan, and on the usual ones. A usual computer has at least four fast cores and 16 GB of memory, and almost nothing may fail there. A round fails if a limit is broken.

## Supported systems

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| A99 | macOS | Version 14 and later, on Apple chips and on Intel. Version 14 is supported until the end of 2027 (W16). | Approved |
| A100 | Windows | Windows 11, and Windows 10 in its last version (22H2) until October 2028 (W16), on Intel and AMD processors. On Windows 10 the background is always solid, and the row Background is not shown. Windows on ARM runs the same version and is tested, but not adapted. | Approved |
| A101 | Language | English only. Every text stands in one file, so that other languages can follow. | Approved |
| A102 | Screen readers | Every button and field has a name that VoiceOver and Narrator can read. | Approved |
