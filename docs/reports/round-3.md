# Round 3: master app, part 2

The settings, the right-click panel, the first launch, the app interface, the return after a crash and the updates work on this Mac. **Before anyone else gets the program, three things of yours are missing:** the final identifier, two addresses for updates, and the key that signs updates. The program has placeholders for them. A later change of the identifier loses the saved data, the stored keys and the permission for screen recording.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent. GitHub builds every state and runs the tests on a Mac with Intel, on a Mac with an Apple chip and on Windows.

## Built

| Subject | Requirements |
| --- | --- |
| Right-click panel | A5, A51 to A58 |
| First launch and the setup of Juno | A59 to A65 |
| Settings | A66 to A75, A77, A78, A103 to A105, SR8 |
| Settings of Math | MR39 to MR42 |
| Updates | A79 to A84, B15 |
| App interface | A86 to A90 |
| Failures | A91 to A94, B16 |
| System, texts and labels | A98, A99, A101, A102, SR9, SR12 |
| Installers | A disk image for macOS, and an installer for Windows |

Each of these has at least one test with its number.

**Not proved in the form of the plan:**

- **A76 and A100:** The glass on Windows is not built. Until then, Windows always shows the solid look without the row Background.
- **A85:** Whether an update keeps the permission for screen recording needs two versions with a real certificate (W10).
- **A62:** The tests answer the question for screen recording themselves. On a real Mac, only you can press Allow.
- **Open at login:** It is tested on the computers of GitHub, so that nothing changes on this Mac.

## Tests

| Kind | Result |
| --- | --- |
| Unit tests and checks of the project | 55 of 56 pass here. The last one and the check for new package versions ask the server of npm, the connection broke off, and they pass on GitHub. |
| Rust tests | 77 of 77 |
| System tests on this Mac | 144 of 144, run with the version that also contains the graph. One more exists only for Windows. |
| GitHub | Everything passes on both Macs and on Windows for commit 9223d08. In later runs, single tests failed. They stand below as open. |

**An update without a certificate:** After an update, macOS asks for the password of the user before the program can read a stored API key. This happens because the test versions have no certificate. With a real one, macOS knows that both versions come from the same developer. This is one more reason to decide W10 before Juno stores real keys.

## Numbers

The numbers are in [round-3.json](round-3.json). I measured them before the repairs 23 to 26. The report of round 7 has the numbers of the version after them, and there the memory after use is lower.

| Subject | Round 2 or 6 | Round 3 | Limit |
| --- | --- | --- | --- |
| Opening, page asleep, 100 times | Median 35.5 ms, 95 of 100 within 47.1 ms | Median 36.6 ms, 95 of 100 within 52.5 ms, slowest 55.1 ms | 100 ms |
| Opening, page awake, 100 times | Median 35.8 ms, 95 of 100 within 47.3 ms | Median 37.6 ms, 95 of 100 within 52.6 ms, slowest 57.1 ms | 100 ms |
| Changing the app, 100 times | Median 35.5 ms, 95 of 100 within 63.7 ms | Median 37.8 ms, 95 of 100 within 64.5 ms, slowest 65.4 ms, 0 of 309 frames late | 100 ms |
| Keyboard back in the other program, 20 times | Median 13 ms, slowest 26 ms | Median 15 ms, slowest 33 ms | 100 ms |
| A typed sign, 1 to 48 rows, real keys | Not measured this way | 999 of 1,000 within 8 ms | 999 of 1,000 within 8 ms |
| **A typed sign, 150 to 198 rows, real keys** | Not measured this way | **993 of 1,000 within 8 ms, slowest 15 ms. This fails by 6 signs.** | 999 of 1,000 within 8 ms |
| Memory while closed, Math never used | 73 MB | 77 MB after ten minutes | 120 MB |
| Memory 30 seconds after using Math | 82, 88, 121 and 113 MB | 82 MB with an empty sheet, 87 with 5 rows, 120 with 20 rows of large fractions, 99 with 200 rows | 120 MB |
| Processor while closed, ten minutes | 0.022 percent | 0.015 percent | 0.1 percent |

95 of 100 openings are 5 ms slower than in round 6. The settings, the panel and the setup of Juno are new parts of the page and of the glass, and they were added in this round.

## The screens beside their boards

In the same browser engine, the general settings, the solid look and the prompt differ from their boards by at most 8 pixels. The tab of Math differs only in the letters of the font name. The pictures below show the real window over the same background. Near the right edge of the display, the settings stand further to the left than the buttons.

![General, the end of General, Delete all and the fonts](round-3-boards-1.png)

![New keys, light, solid, and the three states of Math](round-3-boards-2.png)

![The right-click panel and the setup of Juno](round-3-boards-3.png)

The seven states of an update (EdgeS8), the ring of the keyboard (FocusKeys, FocusTab), and the accent colors (FilmThemes) were compared by their places, sizes and colors, but not as pictures. The tip was compared only in the browser engine.

## Failures

**Open: the closed program on GitHub's Macs (A96).** The test measures ten seconds, and in several runs the program needed 0.25 to 0.87 percent there instead of at most 0.1. It is the unexplained failure of round 6. One cause was the store on the disk (failure 24), and since its repair the network part of WebKit rests. But the test failed in two later runs with 0.25 and 0.52 percent. In the first of them, it was the web part, which worked for 22 ms at one moment. I do not know what WebKit does there. On this Mac the test always passes, and over ten minutes the program needs 0.016 percent. The test is unchanged (question 5).

**Open: two hundred quick presses on Windows.** In one of five runs on GitHub's Windows, a new row had no answer within ten seconds after the presses. It passed in the four others, and it always passes on the Macs. I do not know the cause, and I cannot look into it without Windows.

All other failures are repaired.

**My mistake with your screen:** One of my test pictures showed a part of your real screen, with the tabs of your browser and a message of iCloud. My test background lay in front of the program instead of behind it. I deleted the picture at once. It was only in my temporary folder and was never sent anywhere. The program now refuses a test picture unless its own background lies directly behind it.

**The program**

1. The public program contained the names of my build folders, and with them the name of your user account. It was only on this Mac. The names are removed, and a test searches for them.
2. macOS would have called a downloaded copy damaged, because the signature of the bundle was not complete.
3. While a progress number changed, the open right-click panel played its opening movement again and again.
4. In a home folder with a very long path, the program did not start.
5. Keys that belong to macOS itself, such as Command Space, were accepted as the shortcut, because I read the list of macOS with wrong names.
6. After a crash of the page, the answers of Math were missing until something was typed.
7. The daily look for updates did not start if the program had been open or busy before.
8. After a panic in its main part, the program stayed there without doing anything, instead of starting again.
9. The program did not start again after the restart of the setup or of an update, if it was opened from its bundle.
10. The search for the name of a key could end the program, because macOS allows it only in the main part.
11. The small numbers on the app buttons did not follow the chosen font, and the formula field had no name for screen readers.
12. An app could add a foreign field to its order for loading data. Now such an order is refused.
13. The accent color changed in 120 ms instead of 80, and the glass changed its theme at once instead of softly.
14. A dragged app jumped for a moment when it was dropped.

**Math, found in this round**

15. A row that was dragged past one other row jumped to the end of the list.
16. Math drew all 200 rows. Now it draws only those near the visible ones.
17. A second curve could have had the accent color.
18. Too many typed signs needed longer than 8 ms. The causes were layouts that nobody used, 200 rows sent to the engine for every sign, and 204 complete drawings of the page while 200 rows were solved.
19. The closed program needed up to 129 MB. WebKit put the page to sleep before it had cleaned up. The window now waits for it.

**Found by the first tests of round 4, and repaired on this branch**

20. With a full disk, or in a folder that nobody may change, the program did not start.
21. If a changed file contained the same row number twice, Math mixed up the two rows.
22. A formula with 5,000 nested fractions emptied the whole page. Now a fault inside an app leaves only this app empty.
23. **The program needed more and more memory.** After ten minutes with 3,700 random actions, it held 259 MB while closed, and the limit is 120 MB. There were six causes:
    - The clean-up after closing ended before it had removed everything.
    - WebKit kept 14,000 copies of old styles.
    - The Undo of WebKit itself kept every typed sign together with its row.
    - The formula field never stopped the cursor of a removed row.
    - The faded copy of a cleared list stayed after its movement.
    - WebKit lost up to 12 MB each time a list grew beyond about 35 rows or was cleared. A tiny window without any of my code loses the same memory, so this is a fault of WebKit. The list is now always painted in tiles, and then nothing is lost.
24. WebKit kept a store on the disk, although the page never saves anything there. It made two folders in the library of the user and tidied them while the program was closed. The store is now only in memory, and a new test looks for such folders.
25. On one slow Mac, the red “Already used” stayed on display, because WebKit had not reported the end of its fade. The program now removes the old text by time.
26. **A Return right after a paste was lost, or the pasted rows came in the wrong order.** The engine reads pasted text first, and Return overtook it. GitHub's slow Mac found it, and the new test failed on this Mac too. Paste, Return and the arrow keys now keep their order. Only a letter that is typed within the few milliseconds of the reading can still stand before the pasted text.

27. The answers of deleted rows stayed in the memory. Now at most 400 answers are kept.

**Faults of my tests:** The Macs of GitHub ask for less motion and no transparency, and the program now respects that, so the tests first set these wishes themselves. One test measured the memory less than a second after the start. Several tests waited at most one second, which is too short for the computers of GitHub.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| Every state in a window test | At most 1 second in some tests | At most 10 seconds, as in all others | Computers in the cloud are slower. The limits of time stand in the measurements. |
| Movements (SR7) | The bar of Juno is fully seen | It is dimmed while the setup is not finished | FilmSetup shows it so. |
| At most 200 rows (MR10) | Counts 200 drawn rows | Scrolls to the end and reads the number 200 | Only the visible rows are drawn. |
| Typing (MR11) | Writes into a separate field | Presses real keys in the rows of Math, and counts from the key to the finished page | The old test hid failure 18. |
| Font of formulas | Read while the settings were open | Read after Done | The page draws only the app on display. |

## Decisions of mine

- `minisign-verify` 0.3.2 checks the signature of an update. Its code is 73 KB large, has the license MIT, needs no other package, and its author also wrote the signature tool itself. My own code for signatures would be a risk.
- The connection for updates uses the network part of each system. It knows the proxies and certificates of the user, and needs no package.
- Esc while the program waits for new keys closes the settings as well, as logic diagram 2 says.
- A dragged app glides into its place in 120 ms. The board shows only an exact drop.
- The labels of Undo and Redo name their keys, as TipRules shows. Shared parts lists only the words.
- After closing, the invisible window stays until the page has cleaned up, usually one second and at most five.

## Differences from the designs

- **Icon in the bar:** A3 says that it is orange only while the program is open. FilmMaster 15, 17 and 18 also show it orange while only the panel is open. I followed the boards.
- **Red buttons:** No board shows them under the pointer or pressed. I used the same relation as for the orange button.
- **A dropped app and a click beside the panel:** No board shows whether a click beside the panel also reaches the program below. It only closes the panel.

## Not tested

Windows on a real computer, macOS 14 and 15, two displays, VoiceOver, the real question for screen recording, a real login, a real certificate, and an update over the internet.

## Questions

1. **Name and identifier:** What are the final name and identifier? Until now it is `com.example.shima`.
2. **Updates:** Which two addresses shall the program ask (B15)? One of them stands on a domain of your own.
3. **Key for updates:** I recommend that you make this key yourself on this Mac with one command that I prepare, and keep a copy in a safe place. Do you agree?
4. **Orange icon:** Shall the icon stay orange while only the panel is open, as on the boards?
5. **The test of the closed program:** May it measure ten minutes, as the test plan says, instead of ten seconds? A single moment of WebKit would then no longer fail it, but work that goes on would.

## To try

1. Open the disk image and drag Shima into Applications. Open it there.
2. Read the tip beside the icon, and press any key.
3. Click on the icon with the right mouse button, and click beside the panel.
4. Open the settings with ⌘ , and change the theme and the accent color.
5. Drag Math to the first place, press Done, and open the program again.
6. Click on the keys of the shortcut and press ⌥ ⇧ K. Open the program with them.
7. Click on the keys again and press ⌘ Space. "Already used" appears in red.
8. Open the tab Math, choose Degrees, and type sin(30) in Math.
9. Press Skip in the setup of Juno, and use Math meanwhile.
10. Press Delete all, and then Cancel.
