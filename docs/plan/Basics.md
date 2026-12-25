# Basics

This tab describes how release 1 works inside. It follows the designs and the rules that are already approved. The tab Master app lists every requirement of the shared part. The technical choices here are approved. Numbers such as T1 stand for the techniques in the tab Speed plan.

## The parts of the program

All work happens in the system part, and the pages only show it (The parts of the program and how they are connected):

```mermaid
flowchart TB
  W["Program window: one web page with the app buttons, the open app, settings and the right-click panel. It sleeps while the program is closed"] <--> S
  L["Selection layer: one transparent web page, used only by Juno. It dims a display and draws the outline. It is hidden while no mode is on"] <--> S
  S["System part in Rust: icon, keys, position of the windows, screen capture, saved data, API keys, requests to a provider, the engine of Math, the list of conversions. Without it, no page reaches a file or the internet"]
  S <--> D[Saved files: chats, rows and settings, only on this computer]
  S <--> C[Converters: a separate process for each file, without internet]
  S <--> I[Internet: only the chosen provider and the update server]
```

The program is written completely new, in a new repository. It keeps two web pages in memory: the program window and the selection layer of the display in use. Every further display gets its own layer only while a mode is on. All work happens in the system part, so a page can sleep completely while the program is closed (T3).

## From login to ready

1. The computer starts the program if opening at login is on. Only the icon appears.
2. The system part reads the settings and reserves the keys Option Shift S, or Alt Shift S on Windows.
3. It builds the program window hidden and draws the first app in it (T1).
4. The window sleeps. From now on nothing repeats in the background, except one check for updates and one check of the history setting a day (T21).
5. The other two apps are loaded in the idle seconds after the first opening (T2).

## Opening and closing

| Step | What happens | Time |
| --- | --- | --- |
| 1 | The key press reaches the system part. | 5 ms |
| 2 | It finds the display in use and calculates the position. | 5 ms |
| 3 | The window wakes up, moves there and becomes visible. | 50 ms |
| 4 | The display shows the first picture, and the buttons start to fan out. | 17 ms |

This leaves 23 of the 100 ms free. These times are goals, not measurements. The first round measures step 3 before anything else is built, because a sleeping window could wake too slowly on Windows. In that case the window stays awake and only lowers its memory use.

On closing, the page first returns to its starting state and is hidden after that. The next opening therefore never shows an old picture for a moment. Juno starts with a new, empty chat, while Math and File Converter keep their rows and files. If an answer was still running, Juno shows that chat instead (A16). The window that was used before gets the keyboard back.

## Sizes and positions

| Part | Size in pixels |
| --- | --- |
| App buttons | 40 × 40, with 8 between them |
| Juno | 420 × 480, with the selection buttons above it |
| Math | 420 × 440, and 822 × 440 with the graph |
| File Converter | 560 × 307 |
| Settings | 600 × 480 |
| Right-click panel | 320 wide |

- **macOS.** The buttons are centered under the icon, 12 pixels below the menu bar. The window is 12 pixels below the buttons.
- **Windows.** The buttons are 12 pixels above the taskbar, and the window is 12 pixels above the buttons.
- **Both.** Everything stays at least 16 pixels from the left and right edges of the display. On a small screen, the chat gets shorter and the graph gets narrower, but never below 240 pixels.

The buttons and the app share one transparent window. A click between the visible parts goes to the program behind it. All positions are shown in [the film of the master app](../../design/pictures/FilmMaster/).

## What is saved

| Data | When it is saved | When it is deleted |
| --- | --- | --- |
| Settings | At every change | Never by itself |
| API keys | After the provider has accepted the key | When the user deletes the key |
| Chats with their selections | After every question, and once a second while an answer arrives | When the user deletes the chat. The one exception is JR70. |
| Temporary chats | Never, they exist only in memory | When the program closes, when another chat opens, or with × |
| Rows of Math | Half a second after the last key | By the history setting |
| Files of File Converter | Only the list of files, never their content | By the history setting |

The red button Delete all in settings deletes everything in this table at once (A103 to A105). The data lies in normal files in the folder of the program, and a database is not needed. A file is first written completely beside the old one and then takes its place. A crash therefore never leaves half a file.

## API keys

A key goes through these steps, on both systems unless a row says otherwise:

| Step | What happens | What protects the key |
| --- | --- | --- |
| Typing | The field shows dots. The eye shows the key only while the user wants it. | Once the key is accepted, the page forgets it (JR69). |
| Checking | The system part sends it once to its provider, with HTTPS. | A redirect to another address is refused (JR32). |
| Storing on macOS | It is stored in the Keychain, which macOS encrypts. | [Another program needs the permission of the user](https://support.apple.com/en-gb/guide/mac-help/kychn002/mac) to read it. |
| Storing on Windows | Windows encrypts it before it is written to the disk. | [Only the same user on the same computer](https://learn.microsoft.com/en-us/windows/win32/seccrypto/example-c-program-using-cryptprotectdata) can decrypt it. A copied file is useless. |
| Using | Only the system part reads it, for each request. | A page sees the last four characters. No app, log or crash file contains it. |
| Deleting | × and the prompt delete it at once. | Nothing of it stays in the saved data. |

- **The limit on Windows.** [Every program that the same user starts](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.dpapidataprotector.scope?view=netframework-4.8.1) can ask Windows to decrypt the key. Only a password for the program itself would prevent this, and it would slow down every start.
- **A reset Windows password.** If somebody else resets it, Windows can lose the stored key. The row then says “Rejected”, and the user pastes the key again.
- **Updates on macOS.** If a version is unsigned, macOS asks for the password of the Keychain after every update. Versions that are signed with the same certificate remove this problem. Until then, a certificate made by Claude Code itself is used, and round 3 checks whether macOS accepts it (A85). If macOS still asks for a password, Claude Code reports this to Jeffrey and changes nothing by itself.

## What leaves the computer

| Contact | When | What is sent |
| --- | --- | --- |
| Chosen provider, question | When Send is pressed, a waiting question is answered, or Retry is pressed | The chat with its selections, never the title of the page |
| Chosen provider, web search | When the model decides to search and the setting is on | The search words of the model. The provider itself does the search. |
| Chosen provider, connection | With the first typed character in Juno (T7) | Nothing except the connection itself |
| Provider of a new key | After Submit, once | The API key |
| Chosen provider, models | At most once a day while Juno is used, and once after a missing model | The API key |
| Chosen provider, name of a chat | After the first answer, if chat names by AI are on | The beginning of the chat |
| Local model program | While a local model is chosen, or its list is open in settings | The chat, to an address on the computer or to the address that the user typed. An address without encryption (http) is accepted only on the computer itself or in the home network. |
| Ollama, web search | When a local model searches and the user has signed in to Ollama | The search words of the model |
| Update server | Once a day, and after a click on Check for updates. The second address is asked only if the first one does not answer (B15). | The version of the program and the system |

The program contacts nothing else. It has no statistics, no accounts and no crash reports. On Windows, the web part of Microsoft (WebView2) sends the data that Microsoft requires, and no program can switch this off. The program switches off its reputation check and its crash reports. A link opens in the browser only after a click. Fonts and icons are part of the program (T22). Every test round records all connections, and a connection that is neither in this table nor the required data of Microsoft counts as a failed test.

The plan of a key decides what a provider may do with the content. With a free Gemini key, [Google uses the content to improve its products, and people may read it](https://ai.google.dev/gemini-api/terms). With the free plan of Mistral, [requests may be used for training](https://help.mistral.ai/en/articles/450104-how-can-i-try-the-api-for-free-with-the-experiment-plan). Rule B4 below deals with this.

## The app interface

Every app has two halves. The view is a part of the page and shows things. The engine is a part of the system part and does the work. An app first states what it needs, and the system part refuses everything else.

| What an app can ask for | Juno | Math | File Converter |
| --- | --- | --- | --- |
| Save and load its own data | Yes | Yes | Yes |
| Show details in the right-click panel | Yes | Yes | Yes |
| Copy a value, open a link, show the confirmation prompt | Yes | Yes | Yes |
| Start, stop and follow long work | Yes | Yes | Yes |
| Capture an area of the screen | Yes | No | No |
| Send a request to the chosen provider | Yes | No | No |
| Read chosen files and write to the chosen folder | No | No | Yes |

## Juno: from a selection to an answer

1. The selection layer covers the display under the pointer as soon as a mode is on.
2. When the mouse is pressed, the screen dims, and [the window and all buttons hide](../../design/pictures/JunoBox.png).
3. When the mouse is released, the system part captures that display and cuts out the area. The rest of the picture is dropped at once and never saved.
4. The area is scaled to at most 1,568 pixels, as today, and compressed while the user types (T8, T9).
5. The first typed character opens the connection (T7) or loads the local model (T12).
6. Send builds the request: fixed instructions first, then the earlier messages unchanged, then the new question (T10, T11).
7. The answer arrives in the system part, which saves it. The page shows it word by word and draws only the new words (T13).
8. If the user closes the program, the system part finishes the answer while the page sleeps. Quit stops the answer at once.
9. A failure becomes [one sentence with its button](../../design/pictures/FilmChat/).

## Math: from a key to an answer

1. The page draws the typed character at once and never waits for a result.
2. The changed row goes to the engine. A newer change stops the calculation of the older one (T14).
3. The engine notes which letters each row defines and uses. Only the rows that depend on the change are calculated again (T15).
4. Plain arithmetic is calculated directly. An equation is solved in two steps, a search for all roots and then a refinement to full precision.
5. Every root is put back into its equation. A root that does not fit is never shown.
6. After 100 ms without a result, [the three dots appear](../../design/pictures/EdgeM5.png). After ten seconds the engine stops.
7. The graph gets its points from the same engine, as described in the tab Graph plan.

## File Converter: from a file to a result

1. The first bytes of an added file show its real type, even if its ending is wrong. Its converter is loaded now (T19).
2. [The type menu](../../design/pictures/ConvScenarios.png) lists the types that this file can become.
3. Start estimates the number of files and their size, and [the prompt](../../design/pictures/ConvMany.png) asks if they are large.
4. Each file is converted in its own closed process, also a picture. A damaged file can stop that process, but never the program.
5. A video whose content already fits is only copied into the new type (T16). Small files run side by side (T18), with a slightly lower priority than other programs (T20).
6. The result is written under a temporary name and renamed when it is complete. The folder therefore never shows half a file.
7. Stop pauses the running file, and Resume continues it from the same point. After Quit, rule B6 applies.

| Files | Made with | Limits |
| --- | --- | --- |
| PNG, JPG, WEBP, TIFF, SVG | Rust libraries that are part of the program | None |
| HEIC | The system, or an own reader on Windows | HEIC as a result only on macOS (B3) |
| PDF | PDFium, the PDF part of Chrome | None |
| Sound, video and GIF | FFmpeg in its free LGPL version | MP4 is made with the video encoder of the system |

## Installing and updating

The installers of a public version should be signed, so that macOS and Windows know who made them. An update is downloaded in the background and installs only after a click on Restart. This is needed for it:

| System | What is needed | Without it |
| --- | --- | --- |
| macOS | [Apple Developer Program, 99 USD per year](https://developer.apple.com/support/compare-memberships) | macOS [forgets the screen recording permission](https://developer.apple.com/forums/thread/795739) after every update |
| Windows | [Microsoft’s signing service, about 10 USD per month, or a certificate for 150 to 300 USD per year](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) | Windows blocks the installer with a strong warning |

For private persons, the service of Microsoft exists only in the USA and Canada. Even a signed installer shows a warning until enough people have downloaded it.

The program and the library are open source under the MIT license. A list in the program names the license of every library that it uses. The Windows installer contains the small loader of WebView2, because Windows 10 does not always have it. Both costs can fall away under conditions:

- **Apple.** The fee is waived for [a registered nonprofit, a school or a government body](https://developer.apple.com/support/fee-waiver) that offers only free apps. A single person does not qualify.
- **Windows, open source.** [SignPath Foundation](https://signpath.org/terms) signs open-source programs for free. Its name then stands as the publisher. It accepts only a project that is already released and known, so it cannot sign the very first version.
- **Windows, Microsoft Store.** Microsoft signs programs from its store for free, but users then install the program from the store.

## What the program depends on

The program uses parts that others make. Each of them can change, get a security hole or lose its developers. This is their state on December 24, 2026:

| Part | Used for | State | What could happen | Protection |
| --- | --- | --- | --- | --- |
| [Tauri](https://github.com/tauri-apps/tauri) 2.13 | Window, icon, shortcut, updates | Very active. Version 3 is in an early test phase. | Version 3 changes the window, the icon and the updates. | Release 1 stays on version 2. Only the master app touches Tauri (B9). |
| React, TypeScript, Vite | The pages | Very active | Small changes with new versions | Exact versions (B8) |
| [MathQuill of Desmos](https://github.com/desmosinc/mathquill) | Typing in Math | The original stopped in 2016. Desmos still changes its own copy, last in August 2026. | It follows only the needs of Desmos and is not offered as a package. | An own copy (B10). [MathLive](https://github.com/arnog/mathlive) can replace it. |
| Library for exact numbers | The engine of Math | Not chosen yet. The best ones have one main developer, and the fastest one needs a processor from about 2013 or later. | Wrong digits, or no start on an old computer | Round 5 compares them and asks Jeffrey. |
| [KaTeX](https://github.com/KaTeX/KaTeX) and [marked](https://github.com/markedjs/marked) | Formulas and text in answers | Active | Small | Used in one place (B9) |
| [PDFium](https://github.com/bblanchon/pdfium-binaries), FFmpeg, libheif | Files in File Converter | Very active | Security holes are found regularly, because they read files from strangers. | A closed process for each file, an own copy (B10) and quick updates (B12) |
| Rust libraries for pictures, encryption and the internet | Pictures, keys, requests | Active | Small | Exact versions and the daily list of known holes (B8, B11) |
| WebView2 on Windows | Draws the pages | On Windows 10, [Microsoft updates it until at least October 2028](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-support-lifecycle). | After that, it stands still on Windows 10. | B14 and W16 |
| The web part of macOS | Draws the pages | On macOS 14, it gets no new abilities any more. | A new web feature works everywhere except on macOS 14. | B14 and W16 |
| The four providers | Answers | Gemini has a new main interface, and that of Mistral is a test version. Models are replaced several times a year. | An interface or a model disappears. | One adapter for each provider (B13), and lists of models that are read again (JR62) |
| The address for updates | Updates | Not chosen yet | If it is lost, no installed program can be updated. | Two addresses (B15) |

macOS 27 runs only on Apple chips, and macOS 28 will no longer run programs made for Intel. The program therefore has a native part for each kind of chip (B17).

| No. | Rule | Test | Status |
| --- | --- | --- | --- |
| B8 | Every part has an exact version and a checksum. Only a round with all tests may change one. | Two builds of the same state are compared. | Approved |
| B9 | Every part is used in one place of the code, behind an own interface. It can be replaced without a change elsewhere. React, TypeScript, Vite and the general Rust libraries are the only exceptions, because all code is written with them. | An automatic check refuses every use in another place. | Approved |
| B10 | The project keeps its own copy of MathQuill, PDFium, FFmpeg and libheif in the used version. | The program is built while the addresses of all four are blocked. | Approved |
| B11 | Every build checks the license and the known security holes of every part. A license that does not fit stops the build. An open hole is reported to Jeffrey and stops the publication. | A part with a wrong license and one with a known hole are added on purpose. | Approved |
| B12 | After release 1, a maintenance round follows once a month. A serious hole in a part that reads files or pages from strangers gets a round at once. The prompt stands at the end of the tab Prompts. | The report of each round is kept. | Approved |
| B13 | Each provider has its own adapter with its own tests. A changed interface touches nothing else. | A test provider is added, and no other code changes. | Approved |
| B14 | The pages use only features that the web part of macOS 14.0 and WebView2 both have. | An automatic check compares the code with the list of features, and all tests run on macOS 14. | Approved |
| B15 | The program asks a second address for updates if the first one does not answer. An update names the oldest system that it runs on. An older computer keeps its working version, and the row says “Up to date”. | The first address is switched off, and an update for a newer system is offered. | Approved |
| B16 | Every saved file carries the number of its form. Each later version can read all earlier forms, and it keeps the old copy until the new one is complete. | The files of every version so far are opened with the newest one. | Approved |
| B17 | On macOS, every part of the program exists for Apple chips and for Intel. None needs a translation. | The kind of every program file is read. | Approved |

## Rules from this tab

| No. | Subject | Rule | Status |
| --- | --- | --- | --- |
| B1 | Signing | How the versions for macOS and Windows are signed is decided once the first version exists (W10). Until then, all versions are test versions without a signature of a known publisher. Updates still carry the own signature of the program (A82). | Open |
| B2 | Glass or solid | The user chooses in the setting [Background](../../design/pictures/SettingsGeneral.png), on both systems. The pictures show [glass](../../design/pictures/WinGlassA.png) and [solid](../../design/pictures/WinGlassB.png) on Windows. Windows 11 can blur [the shape of a single part](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute), but only behind a whole window. Single shapes need an own drawing layer, so the first round must prove it. On Windows 10, the background is always solid. | Approved |
| B3 | HEIC on Windows | HEIC files can be read on both systems, but HEIC as a result exists only on macOS. Windows has no encoder for it. | Approved |
| B4 | Free keys | One sentence stands directly under the row of a [Gemini](../../design/pictures/SettingsJunoKeyFree.png) or [Mistral](../../design/pictures/SettingsJunoKeyFreeM.png) key. It says what the provider may do with a free key. The program cannot see whether a key is free, so the sentence always shows. | Approved |
| B5 | Right click while the program is open | The program stays open, and [the panel appears in front of it](../../design/pictures/TrayOpen.png). | Approved |
| B6 | Resume after Quit | Nothing continues by itself. Finished files stay, and after a click on Resume the interrupted file starts again from its beginning. | Approved |
| B7 | Chats on the disk | Chats are not encrypted separately. The disk encryption of macOS and Windows protects them if it is switched on. A program of the same user can read them. | Approved |
