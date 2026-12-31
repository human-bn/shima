# Round 9b: all providers, keys, models and failures

ChatGPT, Gemini and Mistral answer like Claude, keys are entered in the settings, the user chooses the model, and every failure has its message and its button. Everything was tested against a server of my own on this Mac. No question went to a real provider, so this round cost nothing.

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Free keys: please read this first

1. **A free key of Mistral cannot ask any question now.** Its free mode includes no requests at all, and Mistral refuses them with 402. Juno then says “Mistral out of credit”. The sentence “With a free Mistral key, Mistral may use what you send” is therefore out of date.
2. **A free key of Gemini cannot search the web.** Google offers the search only to paying users, and Juno has the search switched on from the beginning. A question with a free key would probably fail until the user switches it off. I do not know yet how Google refuses it. Only a real free key shows this.

## Other differences between the plan and the documentation

I read the documentation of the three providers and the terms of Google on December 31, 2026.

**Gemini**

1. **Gemini 4 Argon is withdrawn.** Google passes its questions to Gemini Carbon since December 15, and new users cannot call Argon at all. Juno therefore offers Carbon as the strong model. Gemini 3.8 Flash stays the default one, although Google calls it the previous generation.
2. **The three points** that the plan wants to have proved (answers without storing, earlier messages in the request, web search) are all possible according to the documentation. A real question has to confirm them. One sentence speaks against the plan: Google wants to get the hidden thinking of the model back, and JR28 forbids this.
3. **With a web search, Google keeps the question and the answer for 30 days,** also if storing is switched off.
4. **The terms for the search** forbid to “frame” the suggestions, while the documentation of the interface calls them a part that “can be embedded in a web page or an app webview”. The plan shows them in a locked frame.
5. **The terms allow** to send the text of such an answer again only to Google. If the user changes the model in the middle of a chat, another provider would get it.

**ChatGPT**

6. OpenAI demands that sources of a web search are shown as “prominent, clickable links” in the text. In Juno they stand behind one quiet line.
7. Above 272,000 tokens, a question costs twice as much. The plan fills a chat until 1,050,000 tokens.

**Mistral**

8. Mistral 5 Flash is a preview, and its documentation names no levels of effort. Effort is therefore off for it. Mistral Large 4 has all three levels.
9. The interface with the web search has no place for the “fixed name for each chat” of the Speed plan. Earlier messages may therefore cost the full price.
10. An unknown model is refused with 400 and the code 1500, and not with 404. Juno knows this.

## Built

JR26, JR46 to JR48, JR57 to JR62, JR65, JR69, and JR27 to JR34 for the other three providers.

**JR70 moves to round 9c.** It deletes an answer after two years, and chats are saved only since then.

- **Keys:** Each key is checked once with the list of models, which costs nothing. macOS keeps it in the Keychain, and Windows encrypts it. A page sees it only while the user types it, and later its last four signs.
- **Models:** The strong, the default and a light model of each provider stand first, and all others follow by their age. No version stands in the program, only the names of the lines. A new model therefore appears by itself.
- **The file `claude-key.txt`** of round 9a is no longer read.

## Tests

| Kind | Result |
| --- | --- |
| Page tests | 55 of 55 |
| Rust tests of the program | 117 of 117. Every row of the table of failures is asked for each of the four providers. |
| Window tests of this round | 31 of 31, and the 18 tests of selecting |
| All window tests | They ran with round 9c, which holds everything of this round. The result stands in its report. |
| Windows | The code is checked for Windows without a warning. The store for keys has a test that only Windows can run, on GitHub. |

The test server behaves like all four providers. A test key was searched in all files, in everything that the page gets, and in the Keychain after ×. It was never found where it must not be. One test uses the real Keychain of this Mac under a name of its own and leaves nothing there.

## Numbers

| Subject | Value |
| --- | --- |
| Checking a key | One request for the list of models, and none with a question |
| Requests after each of 11 kinds of failure | One for each question, at all four providers |
| Reading the list of models | Once a day, and once after a missing model |

The times and the memory were measured with round 9c.

## Boards beside the program

![Board and program: the empty field, a typed key, and a key of an unknown form](round-9b-boards-1.png)

![Board and program: checking, rejected, no internet, and saved keys](round-9b-boards-2.png)

![Board and program: the model selector with its lists and its search](round-9b-boards-3.png)

![Board and program: a model without effort, a deleted key, and a model that is gone](round-9b-boards-4.png)

As in round 9a, my pictures show only the page, without the glass of macOS. I measured every part of 19 boards. All positions, sizes and colors agree within one point. The board JunoModelWin belongs to Windows and was not compared.

**One difference is Google's own look.** On the board JunoGoogle, the suggestions are small buttons without a ground. Google delivers them with a dark or a light ground of its own, and its terms forbid to change it. Their place and the distances are those of the board.

## Failures

Nothing is open that the tests of this round can see. These faults were found and repaired:

1. **After deleting the key in use, the next provider answered by itself,** if the user had never chosen a model. J12 forbids this. The provider of the first question now counts as chosen.
2. **The dots of a key became small boxes** while it was typed. The web part of macOS draws wrong signs if the kind of letters changes in a field. The field now has its small dots from the beginning.
3. **Letters typed into the search for models did not arrive,** because the program took them for keys of its own.
4. **The menu told macOS its place while it still moved,** 8 points beside the final one.
5. **Google's row stood 12 points under the sources** instead of 4, and had white corners.
6. In my tests: one read a file through which programs talk to each other, one expected a text without its last space, and one was skipped without a word because of a wrong import. It was the one with the Keychain, and it now runs.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| All tests of the chat | The key lies in a file | The key is given and checked as in the settings | This round builds the settings for keys |
| A silent server and a lost connection (JR46) | “Answer failed” for an overloaded model and for an empty answer | “Model overloaded” and “Empty answer” | This round builds all messages |
| Without a key, nobody is asked | “Answer failed” | “API key rejected” | The same reason |
| The two settings are saved (JR9, JR10) | The settings of Juno are exactly these two | They hold these two | Juno has four more settings now |

## Decisions of mine

- **The light model** of each provider stands in no list of the plan. The boards show Haiku for Claude and GPT-6 Luna for ChatGPT. I took Gemini Flash-Lite and Mistral 5 Nano for the other two.
- **Form of the keys:** `sk-ant-` is Claude, `sk-` is ChatGPT, `AIza` and `AQ.` are Gemini, and 32 letters and digits without a beginning are Mistral. For everything else, Juno asks.
- **If no model was ever chosen,** the first saved key answers. If its key is deleted, the user has to choose again, as J12 says.
- **A refused picture** has no own message in the plan. It says “Answer failed”, and later questions leave the picture out.
- **The frame of Google** gets no clicks and no scripts. A layer above it finds the link, and only searches of Google open.
- **The menu of the models reaches out of the window,** as on the board. The program therefore tells macOS where it lies, so that clicks there do not go to the program below. Without room at the right side, it opens to the left.

## Not tested

- **Real providers.** I need your agreement and one key for each. With them, one short question each, the 20 pictures of JR16 and the long answers of JR30 follow.
- **A second user of the computer** who tries to open a copied key file (JR69), and Windows on a real computer.
- **An update of the program** with a stored key. Round 3 proved that a key stays readable for a version with the same certificate.

## Questions

1. **Free keys:** Shall Juno say something else for them? I recommend to delete the sentence about free Mistral keys, and to switch the web search off by itself when a Gemini key turns out to be free. I can only build the second one after a test with a real free key.
2. **Gemini Carbon** as the strong model: Is that right?
3. **Sources of ChatGPT:** Shall they also stand as small links in the text, as OpenAI demands? The boards show only the line below.
4. **An answer with a Google search in a chat that changes to another provider:** May it be sent there? I recommend to leave it out, as JR70 does with old answers.
5. **The suggestions of Google in a frame:** I recommend to keep the frame, because Google itself describes this use.
6. **The boards contradict each other:** SettingsJunoKeys shows a Gemini key without its sentence, and SettingsJunoKeyFree shows it with the sentence. I followed B4, which says that it always stands there.
7. **The eye beside a key that is shown:** No board shows this state. The eye stays the same and becomes brighter.
8. **“Local model”** can be seen but not pressed until round 10.
