# After your answers to rounds 8 to 11

Everything here was done on December 31, 2026. `round-10` is merged into `main`. `round-11` followed at 15:50, after all its tests had passed on GitHub. Everything below stands on the branch `round-11-answers`. Two of its tests failed at their first complete run, so its merge waits for a yes.

## Your answers

| Round | What is new |
| --- | --- |
| 8 | “Click to select this display” stands in the middle of the largest free space beside the program. |
| 9a | A refusal says “Claude refused to answer”, with the name of the provider in use, and has no Retry. The refused question is left out of later ones, because the model would otherwise refuse again. Send is orange with a selection alone. |
| 9b | The sentence about free Mistral keys is gone. A chat with ChatGPT is filled up to 272,000 tokens at most. Answers with a Google search go to no other provider, also not to a local model. |
| 10 | “Web search” is dimmed with a model of LM Studio. The setup leaves out the sign-in if the model cannot search. A forbidden address says “Address not allowed”. |
| 11 | MP3 is a result now. Both questions of macOS hold your sentences. The five licenses count for PDFium only. |

**Notes in copied videos:** I wrote a small filter for FFmpeg. It keeps only what stands in a list: captions, colors, rotation and timing. Everything else is removed, and every picture stays exactly as it was. This is tested with H.264, HEVC, AV1, MPEG-2, MPEG-4 and PNG. If a video cannot be read this way, its pictures are made anew.

**libvorbis:** Only the two named holes are accepted. Every build searches the finished FFmpeg for vorbisfile and stops if it is there. As soon as a newer libvorbis appears, the check turns red and asks for it.

## Repairs

1. **Code in Juno** stands in SF Mono now. The browser has a typeface of its own for such text, and it had won. I compared the typeface of every text that the program shows in my scenes with the boards. Two more differences came out: the dots of a hidden PDF password were too large, and two names were missing in the list of the interface font. A new test checks every text and field of the open program. On Windows it found one more: the hidden field that receives the keys in Math, which nobody can see. It now has the typeface of the formulas.
2. **Stop in Math** took too long because of single steps that never asked: a check with 20,000 slow divisions, and products of numbers with a hundred thousand digits. The longest step fell from 5.7 to 1.3 ms, measured here as an Intel program, and it is 1.6 ms on GitHub's Intel Mac. The limit of 5 ms is unchanged.
3. **PDFium** is a ready-made package. Its checksum is the one of its release. It is stored, and every build compares it. The report of round 11 is corrected.
4. **Found on the way:** A song with a PNG cover could not be converted. Small models write formulas as `$ x $` with spaces, and Juno showed them as raw text. Both work now.
5. **Videos on Intel Macs:** File Converter could not make any video in H.264 there, and on no Mac if the video was wider than 4,096 pixels. FFmpeg offers constant quality only with the video chip of Apple. Such videos now get a number of bits that suits their size, their pace and their source: 9.3 million bits per second for 1080p with 30 pictures, and at most twice the bits of the source.
6. **After you opened the lid, the closed program worked for about 17 seconds.** macOS reports every step of the brightness as a change of the displays, about 200 times after waking. The program prepared its page anew each time, and an open right-click panel closed. It now reacts only to a real change. This repair and that of the videos are already in `main`. I tested the brightness with a message like that of macOS, but not a real waking, because closing the lid stops my tests.

## A real local model

Ollama 0.40.26 is installed, without a login item. `qwen3-vl:4b-instruct` (3.3 GB) is loaded, a small model that sees pictures. 23 GB stay free.

| Question | First word | Whole answer | Result |
| --- | --- | --- | --- |
| The pH of a neutral solution, in one sentence | 5.7 s | 8.0 s | Right |
| “And how is it calculated?” | 0.2 s | 2.1 s | Right |
| Three colors of the squares in a picture | 9.4 s | 10.1 s | Right |

The picture showed only the background of my test. I first tried `qwen3-vl:4b`. It gives the same answers, but it thinks first, so its first word came after 25 to 250 seconds. Juno shows no sign of that thinking except its usual waiting.

## Tests

| Kind | Result |
| --- | --- |
| Window tests, release version | 259 of 261 passed in the complete run. The other two were wrong, and pass since their correction. One more exists only for Windows. |
| Rust tests of the program and the converter | 155 of 155 |
| Page tests | 108 of 108 |
| Checks of licenses, versions, holes and texts | All pass |
| macOS and Windows | The code is checked for both without a warning |
| Closed program | 0.01 percent of a core during ten minutes. Its memory stays the same after six long lists. |
| Bundle | Signed with “Shima Test Versions” and valid. Both sentences for macOS are inside. |
| GitHub, round 11 | macOS 26 and Intel: 255 of 255. Windows: 180 of 180, the others are only for macOS. |
| GitHub, this branch | Its first run found the hidden field on Windows. The merge waits for a run without a failure. |

## Boards

![The typefaces beside their boards](round-11-answers-boards-1.png)

I measured all 28 states of File Converter again. They agree within one point, as in the report of round 11.

- **Your picture of FilmChat, step 19,** shows a third typeface, because it was drawn on a computer without SF Mono. The program follows the list in the board itself.
- **The letters are a little lighter than in the board.** This is the weight that you wanted, because they were once too bold.
- **MP3** stands in the menu of a video as in ConvScenarios. For sounds of other kinds, no board shows its place. It stands first there too.
- **No board exists** for “Address not allowed”, and for “Web search” dimmed because of LM Studio. I used your words and the look of the same parts in other states.

## Texts that differ from your words

I compared all 348 texts of the program with the boards, the plan and all your messages. These are the only ones that are not yours:

| Text of the program | Where | Your words |
| --- | --- | --- |
| “1 source” | Under an answer with one source | “3 sources” |
| “1 file to PDF” | The panel, with one file | “4 files to PDF” |
| “Drop to add 1 file” | One file is dragged during the work | “Drop to add 3 files” |
| “These files can’t be converted” | Dragged files of several kinds, and none of them can be converted | “DWG files can’t be converted” |
| “Requests limited” | The time has run out | “Requests limited, 24s left” |
| “ChatGPT refused to answer”, also with Gemini and Mistral | A refusal | “Claude refused to answer” |
| “Ctrl+Z” and “Ctrl+Shift+Z” | Labels on Windows | The plan writes “Ctrl Z” and “Ctrl Shift Z”. Your board writes “Ctrl+,” with a plus. |
| “Page Up”, “Page Down”, “Home”, “End”, “Left”, “Right”, “Up”, “Down”, “Command”, “Control”, “Ctrl”, “Win”, “Enter” and “Backspace” | The names of keys, if the user chooses a shortcut with one of them | No board shows such a shortcut |

Three more texts are never shown to the user. They tell a model how to name a chat, and a local model what the web search is for and what to put into it. You have approved the first one.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| An answer is written once a second (JR54) | It looks after 1.4 seconds | It looks until the answer is there | A busy computer writes later. The second itself is checked as before. |
| All tests of the chat | They ask as soon as the window is open | They wait until the selector shows a model | Before that, nobody can ask |
| The file that could not be saved is in view (CR32) | It waits 5 seconds for pictures with 36 megapixels | It waits 20 seconds, like the line before for the same pictures | No requirement names 5 seconds, and a slow computer needs more |
| Both tests with a full disk (CR29, CR32) | Their clean-up demands that macOS ejects the small disk at once | It asks until macOS lets go of the disk, for at most 20 seconds | macOS still examined the disk, and the clean-up failed although the program had done everything right |
| The sample videos of the tests | They need a video chip | They are also made without one | The computers of GitHub have none |
| The right-click panel folds a row (AnimMaster) | It begins after 0.3 seconds | It begins when no movement is running | The opening of the panel was still running on a slow computer |
| The played Ollama of the tests | It knows nothing of thinking | It tells what its models support, as an older and as a newer version | Your answer about thinking |
| Tests of refusals, addresses, the setup, the Mistral sentence, the limit of ChatGPT and the MP3 menu | The old rule | Your answer | Your answers of today |

Two of these tests now wait longer. What the tests demand from the program is unchanged, and no limit of the plan was raised.

## Mistakes of mine

- **I reported round 11 as finished although it had never been built on GitHub.** It could not be built there: the parts came too late on the Mac, and the converter did not compile on Windows. Both are repaired.
- **My first script for the checksums was pushed without having run.** It failed at once on GitHub.
- **Window tests ran for about one minute while you used the Mac,** after you had opened its lid at 11:04.
- **An old script of mine overwrote the file with the places of the boards,** and I saved that without noticing. The next complete run showed it, and the file is back.

- **I pushed two new tests about thinking without having run them on the finished change.** Both failed in the complete run. The program was right. The tests asked the second model in the old chat, and an old chat keeps its model (JR58). They now begin a new chat.

## Decisions of mine

- **ChatGPT and Gemini** also have refusals. ChatGPT's own words about a refusal are not shown, and what Gemini calls “safety” counts as a refusal.
- **An address with a writing mistake** also says “Address not allowed”.
- **A video of an unknown kind** is made anew in MKV, because I cannot know where its notes are.
- **LAME 4.1:** The check for security holes cannot ask about it by itself, because its package names no public version of its source. I have to look at it by hand.

## Not tested

- **Claude and every other paid provider,** as you wished.
- **Notes in videos of real cameras and drones.** I hid them myself, at the places where cameras write them.
- **The eight hours of random use.** The test for it now also uses the chat and File Converter, with an invented model on this Mac, without a key, internet or files of yours. It notes every crash, standstill, new start of the page, slow answer and lost file, and goes on afterwards. You allowed it for tonight. A trial of two minutes passed. The result comes tomorrow.
- **Videos on a real Intel Mac by hand.** GitHub's Intel Mac tests them. This Mac cannot run that part in its closed room.
- **The questions of macOS** about Downloads and the local network. My tests do not provoke them.

## Your answers to my three questions

1. **Thinking:** Juno asks Ollama what each model supports. If a model can turn its thinking off, each question says so. A model that does not think, or whose thinking cannot be turned off, gets nothing. Older versions of Ollama only tell that a model thinks, and all of them accept the wish.
2. **Videos without the video chip** keep 0.15 bits for each pixel, and at most twice the bits of the source.
3. **FilmConv, step 20:** The name stays complete. The board is wrong.

**One point about thinking:** A few models, such as gpt-oss, know only “low”, “medium” and “high”. They cannot skip their thinking, so Juno sends nothing, and they think as much as Ollama has set for them.
