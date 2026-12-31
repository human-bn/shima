# Round 8: selecting on the screen

Box, Freeform and Screen work on this Mac, and the picture stands in the chat 46 ms after the release. Part A, the repairs of the closed program, is part of this report as well. No request to a provider is sent in this round.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent. A second display is not measured. Windows is only built: there, no mode can be turned on yet.

## Built

**Part A:** the final identifier, the new rule for the fraction button, the closed program that starts its hidden page anew, and the clean-up after sleeping.

**Round 8:** JR1 to JR15, JR17 to JR19, JR66, A42, A45, and the settings "Auto-upload selection" and "Keep selection mode". The picture is saved as WebP without any loss (JR16), and its test with 20 pictures follows in round 9b.

**Changed on your order:** "Open at login" is off until the user turns it on.

## Part A: the closed program

- **228 MB after sleeping:** Before the program cleans up, it waits for a last picture of its window. WebKit never finishes this picture while the display sleeps, so the clean-up never began. The program now waits at most one second, and it cleans up again when the display wakes.
- **Slow growth:** If the closed program still holds too much after a minute of rest, it loads its hidden page anew, at most once after each use. The rows, the chosen app and the place of the list are handed over. An opening in the middle of it took 19 to 47 ms.
- **The program's own part:** It grew from 35 to 43 MB, but it loses nothing. The memory in use rose from 6.0 to 9.2 MB, and the rest is free space between small pieces that macOS does not take back.

- **Large blocks of memory:** macOS 26 keeps every large block that a program has freed, and asking for its return has no effect. The program now takes blocks of 1 MB and more directly from the system, so they go back at once. This helps pictures as well as long calculations.

**The proof:** After 604 random actions without any rest, the closed program held 122 MB. After a minute of rest it held 94 MB, and the next opening took 53 ms. My first three tries showed no renewal, because my test had left invented work running, and the program never renews a page while work runs.

## Tests

| Kind | Result |
| --- | --- |
| Unit tests and checks of the project | 68 of 70 pass here. The other two need a network that does not break off, and they pass on GitHub. |
| Rust tests | 114 of 114 |
| Window tests on this Mac | 171 of 176 pass, and one more exists only for Windows. Five need the keys Option Shift S, which your open Shima holds (see Failures). |
| Tests of selecting | 17 of 17, with one for each requirement of this round |
| GitHub | See Failures. |

## Numbers

The numbers are in [round-8.json](round-8.json).

| Subject | Round 7 | Round 8 | Limit |
| --- | --- | --- | --- |
| From the release to the picture in the chat, 100 times | Not built | Median 51 ms, 95 of 100 within 71 ms, slowest 97 ms | 200 ms |
| Opening, page asleep, 100 times | 95 of 100 within 43 ms, slowest 48 ms | 95 of 100 within 46 ms, slowest 49 ms | 100 ms |
| Opening, page awake, 100 times | 95 of 100 within 46 ms, slowest 52 ms | 95 of 100 within 47 ms, slowest 62 ms | 100 ms |
| Changing the app | Median 50 ms, slowest 67 ms, measured again beside round 8 | Median 52 ms, slowest 65 ms | 100 ms |
| Memory while closed, never used | 83 MB | 85 MB | 120 MB |
| Memory 30 seconds after using Math | 90 MB with an empty sheet, 106 with 200 rows | 92 MB with an empty sheet, 108 with 200 rows | 120 MB |
| Memory after heavy use and a minute of rest | 124 to 128 MB | 94 MB | 120 MB |
| Memory while closed, after 100 large pictures | Not built | 106 MB | 120 MB |
| Memory while open, with ten large pictures | Not built | 202 MB | None |
| Processor while closed, ten minutes | 0.016 percent | 0.022 percent | 0.1 percent |
| Processor while closed, ten seconds, only as a number | 0.001 to 0.02 percent | 0.000 to 0.018 percent | None |
| **A typed sign, one row** | 999 of 1,000 within 8 ms | **993 and 998 of 1,000 within 8 ms. This fails.** | 999 of 1,000 within 8 ms |
| **A typed sign, 150 to 198 rows** | 998 of 1,000 within 8 ms | **991 and 998 of 1,000 within 8 ms. This fails.** | 999 of 1,000 within 8 ms |
| Size of the program | 10.0 MB | 10.4 MB | None |

## The screens beside their boards

![A mode is on, drawing a box, and a free line](round-8-boards-1.png)

![The chat after a selection, without Auto-upload, and a whole display](round-8-boards-2.png)

The pictures show the real windows over the empty page of the board. I also laid each of them over its board. The area, the darkness, the free line, the handles, the bar and all texts lie on the same place, with at most half a point of difference. The dashes of a box follow the same rule as on the board.

I compared the chat, the row of modes, the tip and the two messages about the permission by numbers with JunoModeOff, FilmJuno 1 and 4, FilmSetup 7, 12 and 13, FlowJuno 20 and FilmChat 11. Nothing is off by a whole pixel.

## Failures

**Open: a typed sign.** In two runs, 991 to 998 of 1,000 signs were finished within 8 ms, and the limit is 999. The slowest one needed 12 ms, and no sign missed a refresh of the display. Inside of the page, 999 of 1,000 are in time, so the late ones come from the way between the key and the page. The calmer the Mac was, the more signs were late, which points to a processor that slows down when nothing happens. I have not proved this.

**Open: five tests beside your own Shima.** They need the keys Option Shift S, which your open program holds: A59, A73, A74, A92 and the first test of the start. On GitHub, no other Shima is running, and they pass there.

**GitHub.** I read every run until each failure had a reason.

- **Windows:** The right-click panel did not close in one of seven rounds. The page tells that it rests, and the program hid its window a moment later without looking whether the panel had opened in between. This is a fault of the program. It now looks at the last moment. I found it in the code and could not repeat it here. The next run of Windows passed also without this repair, so it only happens now and then.
- **macOS, pictures:** On the virtual Macs, some window lies above the background of the tests from time to time. The guard of your screen then refuses the picture, and the test fails. The program itself is not at fault. The refusal now tells the size of that window, without its name, so that the next run shows what it is.
- **Intel Mac, disk image:** Twice, macOS did not eject the finished disk image in time, and the build stopped. The program was not at fault. I suspect the search of macOS, which reads every new disk, and it is now off on the build computers.
- **Open, Intel Mac, once:** Stop during the median of 9,999 numbers needed 5.5 ms, and the limit is 5 ms (MR28). Here it needs 0.2 ms, and 0.5 ms with a program for Intel. I do not know the reason yet. The runs on GitHub now always print these times.

All other failures are repaired. The real window showed the first five, and no other test could see them.

1. **The chat broke after every selection.** The page took a message of the program for a new picture and tried to show a card without content.
2. **The crosshair never appeared.** macOS ignores the pointer of a program that is not the active one. The program now asks for it, without any permission.
3. **After a quick reopening, the crosshair became an arrow again.** macOS reported late that the pointer had left the old layer.
4. **After a new opening, Box stayed off** if the last chat had held selections.
5. **With "Keep selection mode", the mode stayed on after the tenth selection.**
6. **Every selection left up to 60 MB behind.** After 100 pictures of nearly the whole display, the closed program held 2,041 MB. My scaling kept a large in-between picture, macOS kept a copy of every picture that was drawn, freed blocks did not go back, and the closed program kept the pictures of the last chat. All four are repaired, and now it is 106 MB.
7. A press on the screen did not count as a click, so the small numbers on the app buttons stayed (A22), and an open panel would have stayed too.
8. The row of modes and its tip stood one pixel too far left, and the button under "Allow Screen Recording to select" five pixels too low.
9. A whole display had the title of a window. It is now "Display 1", as on the board.
10. The tip “Click a mode to select again” had the same name in the code as the tip of the first start, so three older tests found two tips.
11. A long title was cut off hard instead of ending with “…”, the text of the two tips stood one pixel too low, and the dashes of a box ran in another rhythm than on the board.
12. In the first version of part A, the closed program loaded its page again and again if the limit stayed exceeded.

**Faults of my tests:** My cover lay above the program, so macOS stopped its movements and gave the pointer to the cover. My key Esc went around the part that listens for it. One checked point lay on the edge of two colors. Two programs ran at once, which the guard of your screen refused.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| The closed program (A96) | Ten seconds are the limit | Ten minutes are the limit, and ten seconds are only a number | Your answer 7 |
| The tip at the first start | Waits 300 ms | Waits until the tip rests | Your answer 7 |
| An app gets only what it stated (A86) | "capture" was the example of a request that is not built | "send-request" is the example, and "capture" is tested with a right and a wrong mode | This round builds "capture" |
| Every change applies at once and is saved (A68) | The first press turns "Open at login" off | The first press turns it on, the second off | Your order: off by default |
| Every change is saved, in the program part (A68) | Saves "Open at login" as off | Saves it as on | Off is now the first value, so saving it would prove nothing |
| The program starts, loads its page and quits (A96, A104) | The whole test may last 5 seconds | It may last 60 seconds | It waits up to 20 seconds inside for a slow computer, so its own limit ended it too early |
| The speed changes every movement | Drags the thumb of the slider at once | Drags it after it rests | The way of the pointer counts from the thumb, and on a slow Mac the thumb was still moving |

## Decisions of mine

- **The selection layer is drawn by macOS itself**, not by a second page. A second page would need about 30 MB all the time.
- **The picture is saved as WebP without any loss.** It is therefore larger than a lossy one, and round 9b can compare both.
- **Freeform darkens the screen from the press on**, as JR6 says. AnimJuno darkens it only after the release.
- **Without Auto-upload,** a free line can be moved and stretched like a box. A press outside of a waiting area does nothing. If there is no room below the area, the bar stands above it. The mode Screen goes into the chat at once, because there is nothing to change.
- **The tenth selection turns the mode off,** and the three buttons rest until one selection is removed.
- **Closing the program forgets its selections,** because Juno always opens with an empty chat.
- **The crosshair uses a function that Apple does not document.** Screenshot programs use it as well. The program looks it up while it runs, so without it only the crosshair would be missing.
- **Two new packages:** `objc2-screen-capture-kit` 0.3.2 for ScreenCaptureKit, from the same family as the ones in use, and `image-webp` 0.2.4 for WebP. Both have allowed licenses.

## Not tested

- **Scrolling with a real hand (JR13):** The layer steps aside for every turn of the wheel, and the tests prove this. Only a real wheel and a real trackpad can show whether macOS then hands the movement to the page.
- **A second display,** with another scaling, and changing it during a selection.
- **A real protected film (JR19):** A black area was used instead.
- **The real question of macOS for screen recording,** and taking the permission away while a mode is on. Tests play both.
- **A real closed lid:** The tests play a sleeping display.
- **Windows:** The program is only built there.
- **The slow computers** of the test plan.

## Questions

1. **The sign of a whole display:** On a single display, the program covers the right part of “Click to select this display” (see the last picture). The boards show this sign only on another display. Shall it stand in the middle of the free space instead? I recommend that.
2. **A row with only x + y:** MR17 says that a row with x or y gets a graph icon. A row x + y without “=” gets none, because it is no curve. Shall it stay so? I recommend that.
3. **The plan and the boards for “Open at login”:** Master-app, SettingsGeneralEnd, EdgeS2a and EdgeS2d still show it on. Please change them in the next folder.

## Rights on this Mac

Round 8 needed no new right. Nothing asked for Accessibility or for administrator rights, and no test program has either of them.

- **Screen recording:** macOS counts my tests as a part of the program in which Claude Code runs, and that program has this right already. When you no longer need it, you can remove it in the System Settings under Privacy & Security.
- **Shima itself** will ask you for this right when you use Juno for the first time. It is a new program for macOS because of its new identifier.

**Your screen stayed private.** Every picture was taken only while my own background lay on every display above all other windows, and the program checks this before and after each picture. In every doubtful case no picture was taken. One early test read the title of a window of yours, “Claude Code”, because the title was taken from below my cover. The tests can no longer do that. While I looked for the reason of a refused picture, my test also listed the names of the programs whose windows were open, without titles or content.

## To try

1. Open Juno, move the pointer over a page and look at the crosshair.
2. Draw a box, also from the lower right to the upper left.
3. Click Freeform and draw around a figure.
4. Click Screen and then the page.
5. Scroll a long page while Box is on, once with the wheel and once with two fingers.
6. Press Esc in the middle of a drawing.
7. Turn off “Auto-upload selection” in the settings of Juno, draw a box, pull its corners and press Upload.
8. Turn on “Keep selection mode” and make three selections. Remove them with ×.
9. Type 0.3333 and 1/3 in Math and press the button for the fraction.
10. Close the lid for two minutes, open it, and look at the memory of Shima in the Activity Monitor.
