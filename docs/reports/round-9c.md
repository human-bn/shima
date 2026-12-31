# Round 9c: chats

Questions wait for a running answer, questions can be changed, and chats are copied, saved, searched, renamed and deleted. A temporary chat leaves nothing on the disk. Everything was tested against a server of my own on this Mac. No question went to a real provider, so this round cost nothing.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Built

JR23 to JR25, JR44, JR45, JR50 to JR56, A16 and A46, JR58 again with saved chats, and JR70, which round 9b had left for this one.

- **Each chat is a file of its own,** and its pictures lie beside it. The menu reads all chats at once, so there is no list that could get out of step.
- **While an answer arrives,** the program itself writes it once a second, not the page. So it is also saved while the program is closed and the page sleeps.
- **After Quit or a crash,** the chat opens again with the words that had arrived, and says “Response interrupted”.

## Tests

| Kind | Result |
| --- | --- |
| Page tests | 64 of 64 |
| Rust tests of the program | 121 of 121 |
| All window tests, release version | 215 of 223 pass, and one more exists only for Windows. Five need the keys Option Shift S, which your open Shima holds. Two test the public version, which is built only at the hand-over. |
| Window tests of the chats | 13 of 13 |
| Windows | The code is checked for Windows without a warning. |

Every forced stop was tried at three moments: while the answer waits, while it searches, and while it writes. Nothing was lost except the words that had not arrived yet.

## Numbers

| Subject | Value | Round 9a |
| --- | --- | --- |
| Opening, page asleep, 100 times | 95 of 100 within 46 ms, slowest 61 ms | 95 of 100 within 42 ms, slowest 59 ms |
| Opening, page awake, 100 times | 95 of 100 within 43 ms, slowest 56 ms | 95 of 100 within 42 ms, slowest 48 ms |
| Changing the app, 100 times | Median 51 ms, slowest 68 ms | Median 52 ms, slowest 65 ms |
| Keyboard back in the old program, 20 times | Median 13 ms, slowest 31 ms | Median 13 ms, slowest 29 ms |
| Memory, never opened | 79 MB | 77 MB |
| Memory, open, 12 long answers with 240 formulas | 304 MB | 331 MB |
| Memory, closed again for 80 seconds | 109 MB | 108 MB |
| Next opening after that | 14 ms | 16 ms |
| Searching the texts of 1,000 chats | 56 ms, without optimizing | |
| Reading the list of 1,000 chats | 42 ms, without optimizing | |
| Size of the program file | 11,833,248 bytes | 11,237,504 bytes |

## Boards

Every part of nine boards was measured against the program. All positions, sizes, colors and texts agree within one point. The preview draws no glass, so the backgrounds differ.

![Questions that wait](round-9c-boards-1.png)

![Editing, an interrupted answer, deleting and renaming](round-9c-boards-2.png)

![Copying a temporary chat](round-9c-boards-3.png)

## Failures

Nothing is open that the tests of this round can see. These faults were found and repaired:

1. **Esc closed the menu of chats instead of the question above it.** After Esc on “Delete this chat?”, the menu was gone too. A prompt now always comes first.
2. **A deleted chat stood in the menu a moment longer,** and it could come back, because the list was read before the file was gone.
3. **A name from the lightest model did not appear** until the chat was opened again.
4. **The mode Box was switched off again** a moment after the opening, because the old selections were cleared too late.
5. In my tests: two compared more than they meant to.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| Page test: a chat has the name of its first selection or of its question, and forgets its pictures | A new chat deletes the old one with its pictures | The old chat is saved, and only a temporary one is deleted | This round saves chats (JR54) |
| Page tests of asking | Messages have the numbers 1, 2, 3 | The numbers follow the clock, and the tests ask for them | A number must stay different from those of saved chats after a new start |
| Page tests of asking | The request holds the question | It also names the chat, and whether it is temporary | The program saves the answer while it arrives (A16) |

No window test of an earlier round was changed. Some of their shared parts moved into a file of their own.

## Decisions of mine

- **A fourth answer:** JR56 allows three at once. A fourth question looks like one that waits, and it is asked as soon as a place is free.
- **A temporary chat that is still answering** when the program closes is stopped and gone. A16 would open it again, but Basics says that a temporary chat ends when the program closes.
- **The name by the lightest model:** The request holds the first 2,000 letters of the question and of the answer, and no picture. It asks for at most six words in the language of the question. Its text stands in no board, so please read it below. If the user has renamed the chat in the meantime, that name stays.
- **Days in the menu:** The boards show Today, Yesterday and Previous 7 days. After them follow Previous 30 days and Older.
- **Two chats can share a picture,** because Fork copies a chat. The picture is deleted with the last of them.
- **A changed or repeated question deletes what follows it.** The second copy of the file, which protects against damage, holds the old version until the next change.

The request for a name: “Name this chat in at most six words, in the language of the question. Write only the name, without quotation marks and without a full stop.”

## Not tested

- **Real providers,** as in rounds 9a and 9b.
- **Naming with a local model** (JR51). Local models follow in round 10.
- **Two real years** for JR70. The test uses a chat whose answer is that old.
- **The slow computers** and Windows on a real computer.

## Questions

1. **The text of the request for a name:** Is it right?
2. **A fourth answer that waits:** Is that right, or shall Send be off?
3. **Previous 30 days and Older** as further titles in the menu: Are they right?
