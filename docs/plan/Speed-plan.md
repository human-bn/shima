# Speed plan

This tab lists the techniques that make release 1 faster. Each one was examined twice: by a user who watches performance, and by a user who watches privacy. Nine of the first 20 changed, and two were added. All of them are approved.

The tab Basics shows at which step each technique is used. Every technique must prove its gain on the three slow computers of the tab Test plan, or it is removed again.

## Master app

| No. | Technique | Performance | Privacy | Result |
| --- | --- | --- | --- | --- |
| T1 | The window is built at login and waits hidden, with its first picture already drawn. | It costs memory all day, which the limit in A95 controls. | No effect. | Kept |
| T2 | The other two apps are loaded in the idle seconds after the first opening. | Before, they were loaded at login. A user who never opens the program that day now pays nothing for them. | No effect. | Changed |
| T3 | The program keeps two web pages, the window and one selection layer. All work moves into the system part. | Before, a page still did work while the program was closed. Now both pages can sleep. | A page holds less data, because the system part keeps it. | Changed |
| T4 | The system draws the glass effect, not the page. The setting Background turns it off. | A blur drawn by the page would slow down movement. The first round measures the blur of Windows 11 on the slow computer. Windows 10 always uses the solid background. | No effect. | Changed |
| T5 | Animations only move, scale or fade finished surfaces. | The graphics chip does the work. | No effect. | Kept |
| T6 | Updates and other unasked work wait until the program is closed and nothing runs. | They never compete with the user. | The update server is asked only once a day and learns only the version and the system. | Kept |
| T21 | Nothing repeats in the background. The program reacts only to an action or an event. | The battery and the processor stay unused while it is closed. | No effect. | New |
| T22 | Fonts, icons and all code are part of the program. | Nothing waits for the internet. | No server learns when the program is used. | New |

## Juno

| No. | Technique | Performance | Privacy | Result |
| --- | --- | --- | --- | --- |
| T7 | The connection to the provider opens with the first typed character. | Typing takes longer than connecting, so nothing is lost. | Before, every selection contacted the provider, even without a question. | Changed |
| T8 | A selection is compressed while the user types. | Send has nothing left to prepare. | It stays on the computer until Send is pressed. | Kept |
| T9 | Selections are compressed as WebP. | The files were more than four times smaller in a test. If small text is read less well, PNG stays. | No effect. | Changed |
| T10 | Prompt caching lets the provider reuse the earlier part of a chat. | Later answers start sooner. | The provider keeps a calculated form of the chat for a while. Temporary chats therefore switch it off wherever the provider allows that. | Changed |
| T11 | Earlier messages are always sent again in exactly the same form. | Prompt caching needs an identical beginning. | No effect. | Kept |
| T12 | A local model is loaded with the first typed character. | Before, every opening of the program loaded several gigabytes, even for Math. | It runs on the computer. | Changed |
| T13 | Only the new words of an answer are drawn. A long chat draws only the messages in view. | Long chats stay smooth. | No effect. | Kept |

### Prompt caching at each provider

| Provider | What is needed | Extra cost for new text | How long it is kept |
| --- | --- | --- | --- |
| Claude | [One extra field in every request](https://platform.claude.com/docs/en/build-with-claude/prompt-caching) | 25 percent | 5 minutes after the last use |
| ChatGPT | [Nothing, it is automatic](https://developers.openai.com/api/docs/guides/prompt-caching) | 25 percent since GPT-5.6 | At least 30 minutes |
| Gemini | [Nothing, it is automatic](https://ai.google.dev/gemini-api/docs/caching) | Not stated on the pages that were read | Not stated on the pages that were read |
| Mistral | [One fixed name for each chat](https://docs.mistral.ai/inference/conversations/advanced/prompt-caching) | Not stated on the pages that were read | Not stated on the pages that were read |

Reading a part again costs only 5 percent of the normal price with Sonnet 5.6 and Opus 5.6. One follow-up question in time therefore makes a chat cheaper. The provider stores no readable text for this, according to OpenAI and Anthropic. For a temporary chat, ChatGPT gets the mode “explicit” without a mark, so nothing is kept for later questions.

## Math

| No. | Technique | Performance | Privacy | Result |
| --- | --- | --- | --- | --- |
| T14 | Math calculates apart from the window, and a new key press stops an outdated calculation. | Typing never waits. | Everything stays on the computer. | Kept |
| T15 | Only the rows that depend on a change are calculated again. | A long page of rows is as fast as a short one. | Everything stays on the computer. | Kept |

The graph has its own limits for speed and size in the tab Graph plan.

## File Converter

| No. | Technique | Performance | Privacy | Result |
| --- | --- | --- | --- | --- |
| T16 | A video whose content already fits is only copied into the new file type. | A test video of 20 seconds took 0.1 instead of 7.8 seconds from MOV to MP4. | No effect. | Kept |
| T17 | Other videos are made with the video encoder of the system. | It is the only encoder that the free version of FFmpeg may use for MP4. | No effect. | Now a basic rule |
| T18 | Small files are converted side by side. One processor core always stays free, and free memory sets the number. | Before, many files at once could have filled the memory of a slow computer. | No effect. | Changed |
| T19 | Files are examined when they are added, and their converter is loaded then. | Start begins at once. | Files are read only on the computer. | Kept |
| T20 | Conversions run with a slightly lower priority. | Before, the priority was low. On a Mac, the lowest priority uses only the slow cores, and a conversion would take much longer. | No effect. | Changed |

## Left out on purpose

- **Sending a selection before Send is pressed.** It would save time, but the user has not asked for it yet. It would also cost money.
- **Converting before Start is pressed.** It would use the processor for work that may not be wanted.
- **Keeping a local model in memory all the time.** Such a model often needs several gigabytes.
- **Faster paid modes of the providers.** They cost more, so they would need a choice by the user.
