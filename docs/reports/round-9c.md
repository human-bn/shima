# Round 9c: chats

Questions wait for a running answer, questions can be changed, and chats are copied, saved, searched, renamed and deleted. A temporary chat leaves nothing on the disk. Everything was tested against a server of my own on this Mac. No question went to a real provider, so this round cost nothing.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Built

JR23 to JR25, JR44, JR45, JR50 to JR56, A16 and A46, JR58 again with saved chats, and JR70, which round 9b had left for this one.

- **Each chat is a file of its own,** and its pictures lie beside it. The menu reads all chats at once, so there is no list that could get out of step.
- **While an answer arrives,** the program itself writes it once a second, not the page. So it is also saved while the program is closed and the page sleeps.
- **After Quit or a crash,** the chat opens again with the words that had arrived, and says “Response interrupted”.

@@TESTS@@

@@NUMBERS@@

@@BOARDS@@

## Failures

@@OPEN@@

## Changed tests

@@CHANGED@@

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
