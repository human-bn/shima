# Round 10: local models and the setup

Juno works with a model on this computer, without a key and without internet. The first launch is complete: the permission, the restart, a model, and the account of Ollama. Everything was tested against two servers of my own that behave like Ollama and LM Studio. Neither program is installed on this Mac, so no real model has answered yet.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Differences between the plan and the documentation

I read the documentation of both programs on December 31, 2026, and the source of Ollama where its documentation says nothing.

1. **The web search of Ollama needs no key.** Its documentation demands one, but the program on the computer passes a search on if the user has signed in. Its address contains the word “experimental”, so Ollama may change it. If it does, a local model answers without a search.
2. **Ollama lists models that run in its cloud beside the local ones.** With such a model, the chat would leave the computer. Juno leaves them out.
3. **Asking whether the user has signed in makes Ollama contact ollama.com.** The table in Basics names only the search itself. Juno asks at an opening with a local model until the answer is yes, and then no more until the next start.
4. **Many models cannot search at all,** and Ollama says which. The model qwen2.5vl of the boards is one of them. The setup still offers the sign-in for every model of Ollama, as the board shows it.
5. **Ollama itself allows only 4,096 tokens on a computer like this one.** Juno asks for 8,192, for 16,384 if the model can search, and for at most 32,768 in a long chat. More would need several gigabytes.
6. **LM Studio decides about the length itself.** Until a model is loaded, Juno counts with 4,096 tokens.

## Built

JR63, JR64, JR67, A59 to A65 with the real steps, J13, J16 to J18, and T12.

- **Finding:** Both programs are asked at the same moment, and another computer at the address that the user typed. Without encryption, only this computer and the own network are allowed.
- **The source decides:** With “Local model”, nothing goes to a provider, also not from an old chat that Claude has answered, and also not from a question that waits.
- **Loading:** The first typed sign loads the model into the memory with the same length that the question will need.
- **Looking again:** While the program of the model is closed, Juno looks every two seconds, but only while its window is open.
- **The setup:** It ends as soon as a model is connected. If the last key is deleted, it returns, and saved chats can still be read.

## Tests

| Kind | Result |
| --- | --- |
| Page tests | 66 of 66 |
| Rust tests of the program | 136 of 136 |
| New window tests | 12 of 12 |
| All window tests, release version | 227 of 235 pass, and one more exists only for Windows. Five need the keys Option Shift S, which your open Shima holds. Two test the public version, which is built only at the hand-over. One had a fault of its own and passes since then. |
| Inside of the bundle of macOS | Both tests that I ran there pass. All others use the bare program file. |
| Windows | The code is checked for Windows without a warning. |

## Numbers

| Subject | Value | Round 9c |
| --- | --- | --- |
| Opening, page asleep, 100 times | 95 of 100 within 44 ms, slowest 54 ms | 95 of 100 within 46 ms, slowest 61 ms |
| Opening, page awake, 100 times | 95 of 100 within 47 ms, slowest 66 ms | 95 of 100 within 43 ms, slowest 56 ms |
| Changing the app, 100 times | Median 52 ms, slowest 66 ms | Median 51 ms, slowest 68 ms |
| Keyboard back in the old program, 20 times | Median 13 ms, slowest 32 ms | Median 13 ms, slowest 31 ms |
| Memory, never opened | 80 MB | 79 MB |
| Memory, open, 12 long answers with 240 formulas | 327 MB | 304 MB |
| Memory, closed again for 80 seconds | 111 MB | 109 MB |
| Size of the program file | 12,015,248 bytes | 11,833,248 bytes |

## Boards

Every part of seven boards and of ten steps of the setup was measured against the program. All positions, sizes, colors and texts agree within one point. The preview draws no glass, so the backgrounds differ. The steps for Windows were compared in the place that the window has on macOS.

![Local models in the settings](round-10-boards-1.png)

![A local model in the chat](round-10-boards-2.png)

![The setup with a key and with a local model](round-10-boards-3.png)

![The first steps, and the setup on Windows](round-10-boards-4.png)

FilmJuno step 10 and FilmChat step 20 show the same parts in other places. EdgeS1b and EdgeS1w were compared in round 3, and their tests still pass.

## Failures

1. **My new tests opened a page in your browser,** three times: `ollama.com/connect?name=test&key=test`. It holds nothing of you, and you can close it. The test version can no longer open any page at all.
2. **A chat that was opened during the setup vanished at once.** The program believed that it had just been opened.
3. **The message box did not look off** without internet. This fault is from round 9b, whose comparison had not measured it.
4. **Naming a chat would have loaded the model again,** because its question asked for a shorter length.
5. **A waiting question would have gone to Claude** after the user had changed to a local model.
6. In my tests: two programs used the same folder at the same time, and some names also matched parts of other tabs.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| Cancel, Esc and a click outside delete nothing (A103) | It uses the first prompt of the page | It uses the prompt of the settings | The setup of Juno has a prompt of its own now |
| Three tests with links | They ask the program not to open the browser | They ask for nothing | The test version never opens it now |

## Decisions of mine

- **The first model that can see pictures** is chosen if the user has chosen none.
- **A typed address counts in addition** to the usual ones. If both computers have the same model, the typed one answers.
- **An address without an answer** shows “Local model not running” in red below its field. No board shows this state.
- **“No local model is running” in the settings** looks as in the setup. No board shows it there.
- **A closed program in a new chat** shows the same line as after a question.
- **A chat with a picture cannot go on** with a model that reads only text, until another model or a new chat is chosen.
- **Naming a chat** is done by the model that already is in the memory, and not by a lighter one.
- **What a local model thinks** stays hidden, as with the providers.

## Not tested

- **The real programs.** Please install Ollama with a small model that sees pictures, or tell me to do it. It needs about 6 gigabytes.
- **Another computer in the network.** macOS will ask you once whether the program may look for devices in the local network. I did not provoke this question at night.
- **An older LM Studio** than version 0.4. It has another list, and Juno does not find it.
- **An LM Studio that demands a token.** No board has a field for it.
- **A fresh installation from the disk image,** and Windows without internet. Both follow with the other computers.

## Questions

1. **The question of macOS about the local network** can hold a sentence of ours that says why. Shall it, and which one?
2. **The switch “Web search” with a model of LM Studio** has no effect, because LM Studio has no search. Shall it be hidden or dimmed?
3. **The sign-in of Ollama for a model that cannot search:** Shall the setup leave this step out?
4. **“Local model not running” for a wrong or forbidden address:** Do you want a text of its own?
