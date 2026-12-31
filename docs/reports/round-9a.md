# Round 9a: asking and answering with Claude

Juno asks Claude and shows its answer word by word, with formulas, tables, code and sources. Everything was tested against a server of my own on this Mac. No question went to Claude, because there is no key yet, so this round cost nothing.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Differences between the plan and the documentation of Claude

I read the documentation on December 30, 2026. The plan is right in all its main points: Sonnet 5.6 is the default and Opus 5.6 the strong model, both think by themselves, the three levels of effort exist, and reading the kept beginning of a chat again costs 5 percent. These points are new or missing:

1. **The interface has a new version,** 2026-10-21. Juno uses it.
2. **Claude can refuse an answer.** It then ends with the reason “refusal”, and the plan has no message for it. Juno shows “Answer failed” with Retry (question 1).
3. **A reached spending limit** arrives as error 429 with its own code, or as error 400 with a sentence about the credit. The plan names only 402. Juno treats all three as “out of credit”. Its message follows in round 9b.
4. **Claude can pause a long answer with a search.** Juno then continues the same answer by itself, at most five times. This is no repetition in the sense of JR49, but each continuation is a request that costs money (question 2).
5. **The newer web search lets the model write and run its own code** to filter the results. Juno switches this off and lets the model search directly. This is faster, and nothing is run at the provider.

## Built

JR20 to JR22, Stop from JR23, JR27 to JR43, JR49, JR68, B13, A38, “Connection lost” with Retry from JR46, T7, T8, T10, T11 and T13. The running and the finished answer replace the test details in the right-click panel.

Until round 9b builds the settings, the key lies in a file: `claude-key.txt` in the folder of the saved data. The file is read for each question, and its content is never written anywhere else.

## Tests

| Kind | Result |
| --- | --- |
| Page tests | 49 of 49 |
| Rust tests of the program | 86 of 86, among them the network and the adapter of Claude |
| Window tests on this Mac | 186 of 193 pass, and one more exists only for Windows. Five need the keys Option Shift S, which your open Shima holds. The two tests of the public version need its own build, and they passed at the end of round 8. |
| Windows | The code is checked for Windows without a warning. |

New window tests ask a server on this Mac that behaves like Claude. It answers slowly, breaks off, redirects, says nothing, or sends a hidden picture address. In every case, exactly one question was sent.

## Numbers

The numbers are in [round-9a.json](round-9a.json).

| Subject | Round 8 | Round 9a | Limit |
| --- | --- | --- | --- |
| Opening, page asleep, 100 times | 95 of 100 within 46 ms, slowest 49 ms | 95 of 100 within 42 ms, slowest 59 ms | 100 ms |
| Opening, page awake, 100 times | 95 of 100 within 47 ms, slowest 62 ms | 95 of 100 within 42 ms, slowest 48 ms | 100 ms |
| Changing the app, 100 times | Median 52 ms, slowest 65 ms | Median 52 ms, slowest 65 ms | 100 ms |
| Memory while closed, never used | 85 MB | 77 MB | 120 MB |
| Memory with a chat of 12 long answers and 240 formulas | Not built | 331 MB | None |
| Memory while closed, after this chat | Not built | 108 MB | 120 MB |
| Size of the program | 10.4 MB | 11.2 MB | None |

## Boards beside the program

![Board and program: searching, stopped, no internet, and the buttons under an answer](round-9a-boards-1.png)

![Board and program: a formula with a table, code, and the list of sources](round-9a-boards-2.png)

My pictures show only the page. The glass, the round buttons and the shadow are drawn by macOS below it, and nothing of round 9a changes them. I measured every part of these seven boards. All positions, sizes and colors agree within one point, with one exception: the formula is about 7 pixels taller than on the board, because KaTeX leaves more room above and below a fraction.

Without internet, the message box is not off yet. This belongs to JR26 in round 9b.

## Failures

**Open:** Five window tests need the keys Option Shift S, which your own open Shima holds, as in round 8.

**Repaired, all found by my own tests:**

1. While an answer arrived, every word stood on its own line, because Math had already used the same name for another look. This happened four times in rounds 8 and 9a, so the checks of the project now find it.
2. The chat lost its end when words came quickly, because it took its own scrolling for the scrolling of the user.
3. The invisible list of sources made the chat longer and pushed everything 72 pixels up.
4. With 500 waiting words, the words became slower and slower instead of all standing there after a second.
5. **The fractions of Math lost their line** and became 2 pixels lower. The chat used two values of the look under a name that Math already had. The comparison with the boards of Math found it before you could. The build now stops if a name of the look occurs twice.
6. In 300 played answers, words that already stood there could still change in eleven kinds of places, such as a table without its second line, a star between two letters, or “$5”. Now nothing changes any more.

7. **Windows noticed a silent connection too late,** after 1.5 seconds instead of 0.4 in the test, because it measures its own waiting time only coarsely. The program now watches the time itself. GitHub found this.

8. **On Windows, the chat could not be reached,** because the program showed the setup, which ends only since round 10. GitHub found this too.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| An app gets only what it stated (A86) | “send-request” was the example of a request that is not built | “prompt” is the example | This round builds “send-request” |
| Tests of Math, the labels and the right-click panel, and 21 boards of Math | Look for `.delete` | Look for `.line-delete` | The part has a new name, because its old one also reached a button in the settings |

Two of my new tests had faults of their own and are corrected: one read the height of the message box while it still moved, and one expected that a played click gives the keyboard to a field.

## Decisions of mine

- **Formulas** are drawn by KaTeX with the letters of the program's math font, as on the board. Its own font stays only for signs that the math font lacks. MathML would have been smaller, but it lost the numbers of isotopes such as ¹⁴₆C.
- **While a text arrives,** signs that could still become something else wait. A bracket, a formula or a row of a table appears only as a whole.
- **HTML in an answer** is shown as plain text. An address without brackets stays text and is no link.
- **The connection** is opened by an empty request without key and content, because macOS offers no other way to prepare one.
- **Two new packages:** KaTeX 0.19.1 (MIT, with seven maintainers) and marked 18.4.4 (MIT, with four maintainers), as the plan names them. KaTeX is loaded only with the first question.

## Not tested

- **The real Claude.** For this I need a key with credit. Please put it into the file yourself and never into the chat.
- **The longest of 200 answers (JR30)** and 300 saved answers of a real model (JR38). I used 300 answers that a test puts together by chance.
- **The slow computers** and Windows on a real computer. Windows is only built and checked.

## Questions

1. **A refusal of Claude:** Shall it say “Answer failed” as now, or get its own text? I recommend an own text without Retry, because asking again costs money and usually changes nothing.
2. **A paused answer:** May Juno continue it by itself, as now? I recommend it. Otherwise such an answer would simply stop in the middle.
3. **Send with a selection but without text:** JR22 says that it sends “Explain this step by step.”, and the board shows Send in gray. Now it is gray and works. Shall it be orange instead? I recommend orange, because gray looks as if it did nothing.
4. **Headings, lists and quotes in an answer** have no board. I gave headings the size 14 and lists the usual indent. Is that right?
5. **Edit and Fork** stand under the messages, as on the boards, but do nothing until round 9c.
