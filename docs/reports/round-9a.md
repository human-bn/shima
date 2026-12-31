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

@@TESTS@@

@@NUMBERS@@

@@BOARDS@@

## Failures

@@OPEN@@

**Repaired, all found by my own tests:**

1. While an answer arrived, every word stood on its own line, because Math had already used the same name for another look. This happened four times in rounds 8 and 9a, so the checks of the project now find it.
2. The chat lost its end when words came quickly, because it took its own scrolling for the scrolling of the user.
3. The invisible list of sources made the chat longer and pushed everything 72 pixels up.
4. With 500 waiting words, the words became slower and slower instead of all standing there after a second.
5. In 300 played answers, words that already stood there could still change in eleven kinds of places, such as a table without its second line, a star between two letters, or “$5”. Now nothing changes any more.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| An app gets only what it stated (A86) | “send-request” was the example of a request that is not built | “prompt” is the example | This round builds “send-request” |
| Two tests of Math | Look for `.delete` | Look for `.line-delete` | The part has a new name, because its old one also reached a button in the settings |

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
