# Seven repairs after the first use

Jeffrey used the program for the first time on December 31, 2026, and found six faults. A seventh repair followed on the same evening. All are repaired on the branch `round-11-first-use`, which is not merged.

## The seven points

| No. | Cause | Now |
| --- | --- | --- |
| 1 | The page and the part that macOS draws decided by different rules whether the row is pale. The part of macOS heard of a change only after a changed setting, and drew it only at the next opening. Nobody looked whether the permission arrived meanwhile. | One rule counts for both. Every news for the page also reaches the part of macOS, which draws at once. While the permission is missing and the program is open, it looks twice a second. |
| 2 | The program stands above all windows, also above the questions of macOS. | It looks for the window in which macOS asks, and steps right behind it. This counts for the recording of the screen, the folders of files and results, the local network, and the Keychain. If the question leads to System Settings, it stays behind them until they are closed or another program is used. |
| 3 | The boards move the hint by five points when the cursor comes. | Hint, cursor and text begin at the same place. Without the cursor, the pictures of the hint and of the same typed words are equal in every pixel. |
| 4 | The lists opened only with a click. | They open after 80 ms on their row. They stay open while the pointer moves toward them, also over other rows. |
| 5 | The glass was 86 percent opaque. | You first wanted 60 percent and then accepted 68 percent in both themes, after the numbers below. No other color was changed. |
| 6 | The hint beside the pointer only knew the ends of the display. | It changes its side before it touches the window. Between the window and the end of the display it slides, and without any room it does not show. |
| 7 | “Click to select this display” followed the large sizes of the board, and it stood in the middle of the largest free space. | It has your sizes and stands exactly in the middle of the display. It moves only if it would come closer than 12 to a part of Shima. |

![The old and the new state of points 1, 3 and 6](first-use-1.png)

![The old and the new glass](first-use-2.png)

![The old and the new sign of a display](first-use-3.png)

## The contrast of the glass

I measured the colors on the finished display, over pure white and pure black. macOS darkens white behind its dark glass to 166 of 255, so the real values are better than calculated ones.

In the light theme, every text stays within the limits, and also in the dark theme over black. **In the dark theme over pure white, these fall below them:**

| Text | Where | Limit | 86 percent | 60 percent | Fits from |
| --- | --- | --- | --- | --- | --- |
| Hint in the message box | On a box or field | 3.2 | 5.0 | 3.1 | 62 percent |
| Other secondary text | On a button, box or field | 3.3 | 5.0 | 3.1 | 64 percent |
| Secondary text | On a row under the pointer | 3.3 | 4.6 | 2.9 | 68 percent |
| Secondary text | On a chosen row | 3.3 | 3.9 | 2.6 | 76 percent |
| Normal text | On a chosen row, such as “Box” | 4.5 | 6.3 | 4.2 | 66 percent |
| Red text | On the row in use in Math | 2.3 | 3.6 | 2.2 | 62 percent |
| Red text | On a box, such as “Select model” | 2.3 | 3.3 | 2.0 | 67 percent |
| Red text | On a row under the pointer | 2.3 | 3.0 | 1.9 | 72 percent |
| Red text | On a chosen row | 2.3 | 2.6 | 1.7 | 80 percent |

On the bare glass, normal text has 6.2, secondary text 3.8, green 3.6 and red 2.5. All of them are within the limits. **With 68 percent,** measured again on the finished display, only three cases stay below: secondary text on a chosen row with 2.9, and red text on a row under the pointer with 2.2 and on a chosen row with 1.9. You have accepted them. The check now makes sure that they do not get worse. Every other text is within its limit in both themes, over white and over black.

## Tests

Each fault got its test first, and all of them failed with the old program.

| Kind | Result |
| --- | --- |
| New window tests | 13 of 13 |
| All window tests, release version | 274 of 274 at the first attempt. One more exists only for Windows. |
| Rust tests of the program | 149 of 149 |
| Page tests | 110 of 110 with 68 percent |
| Closed program | 0.01 percent of a core during ten minutes, and no growing memory |
| macOS and Windows | The code is checked for both without a warning |
| GitHub | Not yet |

## Mistakes of mine

- **My test background covered the screen of Jeffrey for about 12 seconds** while Jeffrey was working, because one command ran without the check for an unused Mac.
- **The first pictures of the glass were useless,** because they did not contain the blur of macOS. I measured again on the finished display.
- **My test of the hint did not really place the cursor** at first, and a picture showed it.
- **A test wrote an entry into the Keychain.** I removed it, and the test now only reads.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| Text can be read on every background (SR2) | It calculates with pure white and black behind the glass, and only for the bare glass | It uses what macOS leaves of both, as measured, and also checks boxes, chosen rows, and green and red text | The old one did not know the real glass, and it left out most places |
| Every color is the one in the table of the plan (SR1) | The glass is 86 percent opaque | It is 68 percent opaque | Your new value replaces the one in Shared parts |
| One click takes the display under the pointer (JR5) | The sign stands in the middle of the largest free space | It stands in the middle of the display and gives way only to Shima, with your sizes | Your new values replace your answer to round 8 |
| The free part of a display (JR5) | It checks the rule of round 8 | Removed, with a new test for your rule at four places of Shima | The rule no longer exists |
| The permission in tests | It is given at the start and never changes | A test can give it or take it while the program is open | No test had ever shown this moment |

## Decisions of mine

- **A click on a row whose list the resting pointer has just opened** keeps the list open. The next click closes it. Otherwise the first click would close what the user wants to see.
- **Show in Downloads** still opens the Finder behind the program. You named only questions and settings of macOS.
- **The sign of a display** has room at a side if it fits between the distance of 12 to Shima and the accent border of the display. If it moves below Shima, it stays in the middle across.
- **The hint in the message box** follows your rule and no longer the boards.

## Trying the questions of macOS

I cannot see the real questions, and my tests only play them. Nobody but you can try these steps. Quit Shima before each reset. The commands belong into the Terminal and change only Shima.

**Recording the screen (points 1 and 2)**

1. `tccutil reset ScreenCapture io.github.human-bn.shima`
2. Open the new Shima and click “Open System Settings” in Juno. The question of macOS must stand in front of Shima.
3. Click “Open System Settings” in the question. System Settings must stand in front of Shima.
4. Turn Shima on. If macOS offers to quit and reopen it, choose “Later” first. The row of modes should recover within half a second. macOS may hold the permission back until a restart. In that case the button “Restart” in Juno is right.
5. Close System Settings or use another program. Shima must stand above all again.

**Downloads**

1. `tccutil reset SystemPolicyDownloadsFolder io.github.human-bn.shima`
2. Convert any picture with Downloads as the folder. The question must stand in front of Shima, and the work goes on after your answer.

**Local network**

macOS has no command for resetting this for one program. The question comes only at the first attempt. Choose “Local model”, then “Other address”, and type an address of your own network that is not this Mac, such as `http://192.168.1.250:11434`. Nobody has to answer there.

**Keychain**

1. Open the app Keychain Access, search for `io.github.human-bn.shima`, and open the entry of a key.
2. Under Access Control, remove Shima from the list, and save.
3. Ask a question with this provider. The question of macOS must stand in front of Shima. “Always Allow” restores the old state.

## Not tested

- **The real questions of macOS,** as described above.
- **The local network:** I tested only for which addresses the program expects a question, and not a window.
- **Whether macOS gives the permission to a running program.** My test gives it by an order of its own.
- **Windows:** The code is checked without a warning. The glass and the row of modes are drawn differently there.
