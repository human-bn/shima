# Round 1: base and measurements

Measured only on this Mac, as Jeffrey asked on December 27, 2026: MacBook Pro M1, 16 GB, macOS 26.5.2, one display with 60 pictures a second, on battery. The numbers are in [round-1.json](round-1.json).

| Subject | Result | Limit |
| --- | --- | --- |
| 100 openings, page asleep | Median 39.0 ms, 95 of 100 within 52.4 ms, slowest 62.6 ms, none over 100 ms | 100 ms (A11) |
| 100 openings, page awake | Median 34.7 ms, 95 of 100 within 41.6 ms, slowest 58.4 ms, none over 100 ms | 100 ms (A11) |
| Memory while closed | 79 MB: program 24, page 37, drawing 12, network 6 | Set by Jeffrey (A95) |
| Processor while closed | 0.25 percent over ten minutes, which failed. After the repair in round 2: 0.018 percent. | 0.1 percent (A96) |
| Keyboard focus | The program had the keyboard after all 200 openings. The program behind got it back in all 20 trials, after 13 ms in the median and 22 ms at most. | A14, A41 |
| Clicks through the gaps | Each click between the parts reached the window behind, and each click on a part stayed in the program. | A36 |
| Over a full-screen program | It opens over it, stays in the same space and gives the keyboard back. | A8 |
| 500 typed characters in MathQuill, 20 a second | Median 4 ms, 95 of 100 within 6 ms, slowest 7 ms, none over 8 ms | 8 ms (MR11) |

![The glass of the board and the glass of macOS](round-1-glass.png)

**Glass.** Over a gray background, the glass of macOS differs from the board by 0.7 of 255 on average. Over white paper it is about 11 of 255 darker, which is more than the 2 of 255 that the test plan allows. The program uses the glass of macOS until Jeffrey decides.

**Risks**

- Opening within 100 ms holds, also while the page sleeps, because the first picture does not wait for the page.
- The keyboard holds, and no other program loses its place as the active one.
- Clicks through the gaps hold on macOS.
- The glass of macOS holds in speed. Its color is the open decision above.
- The work while closed holds after the repair: the window stays invisible for one second, until the page has released its memory.
- MathQuill holds. The own copy is version 0.10.1, commit bb9974a, under MPL 2.0, without the font Symbola.

**Proposed limit for the memory (A95): 120 MB** for the finished program while closed, over all its processes. The empty program needs 79 MB, and the three apps still have to fit in.

**Not measured:** Windows and its glass, virtual machines, macOS 14 and 15, slow and borrowed computers, two and three displays, the seven hours of rest, the videos, the picture of the screen, the selection layer, scrolling, the certificate, the order of the windows after a link, and the keys that other programs have taken. Each number comes from one run with 100 openings, not from five runs with 3,000.
