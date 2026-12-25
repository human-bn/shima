# Library plan

The library lets anyone build an app for [App name] and later offer it in a marketplace. Everything on this page is a proposal until it is approved, except the MIT license, which Jeffrey has chosen.

![Left: the prompt before an app is added. Middle: the added app is open. Right: its settings and its access.](pictures/library.png)

This page is worked out after release 1. Release 1 needs only the shared app interface, because it has no outside apps. Isolation, access, signatures, version rules and app names must exist before the first outside app can be added.

## What other programs teach

- **Obsidian** cannot [limit its plugins to certain permissions](https://obsidian.md/help/plugin-security), so a plugin can read every file of the user.
- **Raycast** [does not isolate its extensions](https://developers.raycast.com/information/security) from files and the network. It relies on open code and human review.
- **Figma** lets a plugin [reach only the addresses it has declared](https://developers.figma.com/docs/plugins/making-network-requests), and it shows them to the user.

[App name] follows Figma: an app can do nothing except what it declares and the user allows.

## The apps that were examined

Twenty-four kinds of small apps were checked four times each: for their design, their functions, their safety and their speed. The numbers point to the features below. The section “Not possible” names what the library does not reach.

| Kind | Examples | Design | Functions | Safety | Speed |
| --- | --- | --- | --- | --- | --- |
| Time | Pomodoro, alarm, countdown to an exam | Ring and large number (L2), small window (L7) | L10, L11, L13, L14, L17 | It needs no internet | The system part keeps the time, and the page sleeps |
| Calendar and tasks | Google Calendar, deadlines from Canvas, habits | Month, date and time (L72) | L15, L31, L32, L33, L92 | The login stays in the system part (L26) | Only changes are fetched, all apps together |
| Learning | Flashcards, formula sheet, grade calculator | Formulas (L71), sorted tables (L72) | L25, L27, L62 | It needs no internet, and its data stays here | 10,000 cards scroll smoothly (L5) |
| Writing and sources | Notes, citations, word counter | Text with formatting (L72) | L74, L75, L95 | One folder that the user picked | A note is saved half a second after typing |
| Reading | PDF, Markdown, slides | Pages of a document (L73) | L38, L95 | A document cannot run code | Only visible pages are drawn |
| Languages | Dictionary, translator, vocabulary | Every script (L76) | L20, L94, L84 | Marked text is read only after a shortcut | A dictionary is loaded once and then works offline |
| AI | MCP tools, prompts, voice notes, live voice | Answers as in Juno | L50 to L53, L105 | A limit for each day, and a question before changes | Words appear as they arrive |
| Text and clipboard | Snippets, clipboard history, emoji | Lists with search | L23, L24, L40, L44, L45 | Entries marked as secret are never kept | The list opens within 100 ms |
| Music and noise | White noise, radio, podcasts | Player with one row | L18, L35, L57 | Only declared addresses | The sound runs without the page |
| Making music | Metronome, tuner, piano | Own surface (L3) | L78, L19, L99 | The red sign while listening | Beats keep their time within 1 ms |
| Recording | Lecture, memo, meeting | [Red point and time](../../design/pictures/LibMic.png) | L19, L93, L21 | The program draws the sign, not the app | Sound is written to the disk every second |
| Information | Weather, currencies, shares, sports, news | Line and bar chart (L2) | L15, L32, L58, L11 | A city is typed, so no exact place is needed | The last values show at once, then the new ones |
| Travel | Buses, campus map, flights | Map (L81) | L30, L58 | The exact place is asked for when used | The map is loaded only when it is open |
| Messages | Unread mails, state in Slack or Discord | Dot on the button (L12) | L33, L34, L97 | Text in notifications can be private (L89) | One lasting connection for each app |
| Money | Budget, shared costs, shares | Tables and charts | L27, L28, L87 | Locked with a fingerprint, no payments | Everything is local |
| Health | Water, breaks for the eyes, sleep | Ring, rare notifications | L13, L90, L100 | Only “away” or “back”, never what was done | No work between two reminders |
| Security | One-time codes, security keys | Large number with a ring | L87, L88 | The app never sees the secret itself | A code is calculated in the system part |
| Computer | Battery, processor, arranging windows | Small charts | L55, L56, L61 | Numbers only, never names of files | At most once a second, only while visible |
| Development | GitHub, state of a build, JSON, regular expressions | Text with fixed width | L33, L96, L82 | Each program on the computer is named (L96) | Heavy work never blocks the window |
| Programming to learn | Python pad, SQL trainer | Editor and output | L82, L84 | The code runs inside the locked page | Python is loaded only on the first use |
| Laboratory | Molecules, units, data from a device | Drawing in three dimensions (L79) | L62, L98 | Each device is asked for once | Nothing is drawn while nothing moves |
| Files | Smaller pictures, joined PDF files, QR codes | Drop area as in File Converter | L38, L39, L42, L62 | An original is never changed | The converters of the program do the work |
| Home | Lamps, heating, printer in 3D | Switches and sliders | L37, L96, L97 | macOS asks for its own permission too | A lost device never blocks the window |
| Games and together | Word game, sudoku, quiz with friends | Own surface (L3) | L17, L99, L104 | The server of the developer is named | 60 pictures a second, and none while paused |

## What an app is

An app is one signed file. It contains a description, an icon and a page written in web languages. Heavy calculations may use WebAssembly, which runs at almost the speed of a normal program. Other program files are not allowed, because they could not be isolated.

Juno, Math and File Converter use the same interface for their window, settings, keys and right-click panel. Only their engines are part of the program itself. Other apps can use those engines through the library.

## How an app is isolated

1. Each outside app runs in its own web view, apart from the program and from every other app.
2. It has no direct way to files, the network, the clipboard or the screen. It can only send requests to the program.
3. The program checks each request against the list that the user allowed, and it refuses everything else.
4. API keys never reach an app. An app that asks a model gets only the answer.
5. If an app fails, [only its own window says so](../../design/pictures/LibStopped.png). The program and the other apps keep running.

Tauri can place several web views in one window only through [a part that is marked as unstable](https://v2.tauri.app/reference/javascript/api/namespacewebview/). Each outside app therefore gets a window of its own, which stands exactly where the window of Juno stands. It must behave like one window. The first test therefore covers the change of size, the order of the windows, Tab from the app buttons into the app, and hiding during a selection. Esc and the number keys reach the program before the page. A thin strip above the page shows the name and the icon of the app. The program draws it, so an app cannot pretend to be another one.

A first test in Chrome blocked seven attacks from a locked app, such as reading saved data and sending data to a foreign address. Further ways are still untested: direct connections (WebRTC), the lookup of names, links that load early, downloads and workers. Direct connections are removed before the code of an app starts. The same test must still pass inside the real program on macOS and Windows before anything else is built on it.

## What an app can ask for

Access falls into four groups, so that a prompt stays short and is still read.

| Group | What belongs to it | When the user is asked |
| --- | --- | --- |
| Free | Look, own data, details in the panel, copying after a click, short sounds, the engines of Math and File Converter | Never, because nothing leaves the app |
| Named before adding | Internet addresses, any address on the internet (L111), sign-in, refresh, a live connection while closed, notifications, sound while closed, AI with the own key, tools for assistants, programs on this computer, the name of the program in front, whether the user is there | Once, in the prompt before the app is added |
| Asked when used | Choosing and saving files, pasting, a selection, microphone and recording, camera, exact place, a folder, marked text, text for the program in front, moving windows, a layer over the screen, devices | At the first use, and never earlier |
| Never offered | See “What is never offered” | Not at all |

The texts in the prompt always say what happens, not which technology does it:

| Access | What the user sees | Limit |
| --- | --- | --- |
| Internet | Connect to rates.example.com | Only complete declared names, without wildcards, only with HTTPS, and never a redirect to another name. Shared storage such as storage.googleapis.com is refused. |
| Own address | Connect to the address you typed | Asked for each new address. The program draws the field, and it is empty at first. |
| Sign-in | Sign in with Google in your browser | The program keeps the login and sends it only to the one address it belongs to. The prompt lists what the login may read and change. The app sees the answers, so a second address of the same app is shown beside it. |
| Refresh | Look for changes every 15 minutes | At least 15 minutes while closed, 1 minute while open |
| Notifications | Send notifications | At most two buttons, and silent while the system is set to quiet |
| Files | Open files you choose | Only files that the user drops or picks |
| Saving | Save to Downloads | Only new files of harmless types, such as pictures, PDF, text, tables and sound. Each one is marked as coming from the internet, so the system checks it. |
| Clipboard | Read what you paste | Copying needs a click, and reading needs a paste |
| Screen | See what you select | Only the finished selection, never the whole screen |
| AI | Ask AI with your key | Named before adding and then on. At first 50 questions and 100,000 tokens a day, never while closed, always with the default model and without web search. |
| Assistants | Let assistants read events | Reading and changing are two switches, and changing starts off |

Solving math and converting files need no permission, because they send nothing out. [The prompt](../../design/pictures/LibAsk.png) lists the access before an app is added. [The tab of the app](../../design/pictures/LibSettings.png) can turn each one off again.

Designs: [a longer prompt](../../design/pictures/LibAskMore.png), [the tab with every access](../../design/pictures/LibSettingsMore.png).

## Every feature of the library

The stage says when a feature is built. Stage 1 is the first version of the library, stage 2 the second, and stage 3 waits until apps really need it.

### Window and look

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L1 | All shared parts, such as buttons, fields, lists, menus and prompts | The parts keep the look of the program. Only inside its own surface (L3) is an app free in color and font. | 1 |
| L2 | New shared parts: [large number, ring](../../design/pictures/LibTimer.png), list with times, month, line chart, bar chart, empty state | They belong to the library, so they are fast and look alike. Points, histogram and error bars belong to the charts. | 1 |
| L3 | Own drawing surface for games and special charts | Nothing is drawn while nothing changes | 1 |
| L4 | A second size, and an edge that can be dragged | From 280 × 160 to 822 × 480 | 1 |
| L5 | Long lists | Only the visible rows are drawn, so 10,000 entries scroll smoothly | 1 |
| L6 | Pictures and video | From the app, from files of the user or from declared addresses | 1 |
| L7 | [A small window that stays](../../design/pictures/LibBackground.png) after closing | At most 320 × 120, always with ×. The system part draws it from an icon, a value and two buttons, so the page can sleep. | 2 |
| L8 | A web page inside the app, for embeds | Only declared addresses. It runs in a locked view of its own and cannot talk to the program or get data from the app. | 2 |

### Visible without opening

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L9 | Details in the right-click panel, with progress and up to two buttons | At most three for each app | 1 |
| L10 | Notifications with up to two buttons | The program always puts the name of the app first. A click opens exactly that place in the app. | 1 |
| L11 | Text beside the icon on macOS, a small mark on the icon on Windows | One app at a time, chosen by the user, at most eight characters | 2 |
| L12 | A dot on the app button | It leaves when the app is opened | 2 |

### Time

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L13 | Timers and alarms | The system part keeps the time, so a sleeping page cannot delay an alarm. A sleeping computer can, so an app for medicine must say so. | 1 |
| L14 | Alarms after sleep | An alarm that was missed appears as soon as the computer wakes | 1 |
| L15 | Regular refresh | See “Work while the program is closed” | 1 |
| L16 | Dates, weekdays and time zones | One shared set of functions, tested with changes to summer time | 1 |

### Sound and speech

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L17 | Short sounds | A sound of the system or an own file of at most 1 MB | 1 |
| L18 | Long sound, such as noise, radio or music, also while closed | One app at a time, with media keys and a detail in the panel | 2 |
| L19 | Microphone | Only while the window is open. A red point on the app button and in the bar shows it, and no app can cover it. | 2 |
| L20 | Reading text aloud | With the voices of the system, so it costs nothing | 2 |
| L21 | Turning speech into text | With the system or with the key of the user | 3 |

### Keys

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L22 | Keys inside the window | Esc and Tab belong to the program. The number keys belong to it too, unless the app states that it needs them, as Math does. | 1 |
| L23 | An own shortcut that opens the app directly | The user sets it in the tab of the app, and none is set at first | 1 |
| L24 | An own shortcut for one action, such as starting a timer | It answers with a notification or a detail, without a window | 2 |

### Data

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L25 | Own data with search | At most 50 MB, readable by no other app. The user can allow more in the tab of the app. Recordings go into the chosen folder and do not count. | 1 |
| L26 | Secrets, such as a login or a token | The system part keeps them and adds them only to requests to the one address they were saved for. If an answer repeats one, it is removed. | 1 |
| L27 | Import and export of all data as one file | Every app with own data must offer it | 1 |
| L28 | Clearing after a time | The same control as in Math | 1 |
| L29 | The same data on two computers | Through a folder of the user, such as iCloud Drive or OneDrive, without a server of ours | 3 |

### Internet

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L30 | Requests to declared addresses | The system part sends them, and it stops each one after 30 seconds | 1 |
| L31 | Addresses that the user types | Asked for each new one, for example an own server | 1 |
| L32 | The last answer without internet | It stays visible with its time, for example “Updated 11:08” | 1 |
| L33 | Sign-in with another service | Always in the browser of the user, and only in the way without a secret of the developer (PKCE). If a service needs such a secret, the user brings an own key, or the developer runs a server. | 1 |
| L34 | A live connection for messages and prices | While the app is open, and while closed only with its own permission | 2 |
| L35 | Larger downloads with progress | They can be stopped and continued | 2 |
| L36 | Webhooks | See “News from the internet” | 3 |
| L37 | Devices in the own network, such as lamps | Each device is asked for once, also if it speaks only HTTP | 3 |

### Files, clipboard and other programs

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L38 | Opening files by click or by dropping them | Only these files, only while the app is open | 1 |
| L39 | Saving results | An existing file is never replaced | 1 |
| L40 | Copying and pasting text and pictures | Only after a click or a paste | 1 |
| L41 | Opening a link, a folder or a saved result | Only after a click | 1 |
| L42 | Dragging a result out of the window | As a file or as text | 2 |
| L43 | Watching one folder | The user picks it, and the panel shows that it is watched. The same places are refused as in L95. | 2 |
| L44 | Putting text into the program in front | Only directly after the own shortcut or a click, with a switch for each app. Never Return, Tab or a control character, and never into a terminal, a password field or a system window. macOS also asks for the accessibility permission. | 2 |
| L45 | Clipboard history | Entries that another program marks as secret are never kept | 3 |
| L46 | Printing | Through the print window of the system | 2 |

### Screen

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L47 | A selection, made as in Juno | Only Box and Freeform, never Screen. The app gets only the finished picture. | 2 |
| L48 | The text inside a selection or a picture | Recognized by the system on the computer | 2 |
| L49 | The color under the pointer | One click gives one color | 2 |

### AI

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L50 | Asking the model of the user, with answers word by word | The app never sees the key. It can give own instructions and offer its own tools, and Stop always works. Its tab shows how much it used today and holds the limit. | 1 |
| L51 | Pictures in a question, and answers in a fixed form | As far as the chosen model can do it | 2 |
| L52 | Tools for AI assistants | See “AI assistants and MCP” | 2 |
| L53 | Using the tools of an MCP server | See “AI assistants and MCP” | 2 |

### The computer

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L54 | Theme, language, region, clock with 12 or 24 hours | Free, and every app follows them by itself | 1 |
| L55 | Battery, power saving and whether there is internet | Free, so that an app can wait | 1 |
| L56 | Processor, memory and disk as numbers | At most once a second, only while visible | 2 |
| L57 | What music plays, with pause and next | On Windows first, because macOS offers no official way | 2 |
| L58 | The place of the user | A city that the user types is enough at first, and the exact place comes later | 3 |
| L59 | Camera | Like the microphone | 3 |
| L60 | Calendar and reminders of macOS | macOS asks for its own permission | 3 |
| L61 | Moving and arranging other windows | Needs the accessibility permission on macOS | 3 |

### Working together

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L62 | The engines of Math and File Converter | Free, because nothing leaves the computer | 1 |
| L63 | Handing a text, a number or a file to another app | The user picks the app in a menu | 2 |
| L64 | Links that open an app, such as [app-name]://timer/25 | Every link from outside asks first. The prompt shows the app and what it will do. | 2 |

### For developers

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L65 | Template, live preview, checks and packing | Four commands, as described below | 1 |
| L66 | Test switches: a clock that runs faster, no internet, a slow computer, each access refused | They exist only for the developer | 1 |
| L67 | A list of errors in the tab of the app, with Copy | It is never sent by itself | 1 |
| L68 | Texts in several languages | English must exist, and the system chooses the language | 1 |
| L69 | Numbers about users | The program collects none, and the marketplace counts only downloads. An app can still count its users through its own server. | 3 |
| L70 | Paid apps | Only after accounts, taxes and refunds are planned | 3 |

### Showing and writing content

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L71 | [Formulas](../../design/pictures/LibCards.png), shown and typed | The same parts as in Math and Juno | 1 |
| L72 | [Month, date and time, sorted table, text with formatting, views, progress, empty state](../../design/pictures/LibParts.png) | An app only gives the content | 1 |
| L73 | Documents: PDF, Markdown and code | Only visible pages are drawn, and nothing inside can run | 2 |
| L74 | Copying with formatting, for example into Word | Plain text is always copied with it | 1 |
| L75 | Dropping text, links and pictures, not only files | The app gets only what was dropped | 1 |
| L76 | Every script, also from right to left, and typing Chinese or Japanese | Each shared part is tested with it | 1 |
| L77 | First steps, such as signing in | The same list as in [the setup of Juno](../../design/pictures/FilmSetup/) | 1 |
| L78 | Sound at an exact moment | For a metronome or a tuner, only while the window is open | 2 |
| L79 | Drawing in three dimensions | With WebGL. The newer WebGPU exists only from macOS 26 on. | 2 |
| L80 | A pen with pressure | For sketches and signatures | 3 |
| L81 | A map | The developer brings the service for it, because OpenStreetMap [forbids heavy use and offline copies](https://operations.osmfoundation.org/policies/tiles/) | 3 |

### Long and heavy work

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L82 | Heavy calculations apart from the window | One processor core stays free, and Stop works at any time | 1 |
| L83 | One long task that continues while the program is closed | Its progress stands in the right-click panel. It ends after 30 minutes. This limit does not hold for recording and sound. | 2 |
| L84 | A larger package, such as Python with 14 MB or a dictionary | At most 100 MB. It is named with its size and its checksum when the app is checked. | 2 |
| L85 | Search by meaning in the own data | On the computer, without a provider | 3 |

### Trust

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L86 | [What an app did in the last seven days](../../design/pictures/LibActivity.png) | The program counts it, so the app cannot change it | 1 |
| L87 | Content that opens only with Touch ID or Windows Hello | The program asks, and the app learns only yes or no | 2 |
| L88 | Codes and signatures from a secret | The system part calculates them, so the app never reads the secret | 2 |
| L89 | Private text | A notification then shows only the name of the app | 1 |
| L90 | At most six notifications an hour | Further ones are combined into one, such as “5 more”. An alarm that the user set does not count. | 1 |
| L91 | Data of an older version | The app must convert it. The program keeps a copy for 30 days. | 1 |
| L92 | Several accounts in one app | Each has its own login in the system part | 2 |
| L93 | [Recording](../../design/pictures/LibMic.png) that continues while the program is closed | The icon in the bar shows a red point. Only a click can start it. It also continues with a low battery, and a notification says so at 10 percent. | 2 |

### Other programs, connections and devices

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L94 | Taking the marked text of the program in front | Only after the shortcut of the app. macOS asks for the accessibility permission. | 2 |
| L95 | A folder that stays connected, for reading and writing | The user picks one folder, for example with notes. The home folder, whole disks and system folders are refused. Hidden files, programs and links to other places are never touched. | 2 |
| L96 | Programs on the same computer, such as Ollama or a printer in 3D | Only programs from a list of harmless ones, each named in the prompt. Docker, Jupyter and the test port of a browser are never on it, because they control the whole computer. HTTP is allowed here and in the own network. | 2 |
| L97 | Connections other than web pages, such as mail | Only encrypted, and only to declared servers or to one that the user typed | 3 |
| L98 | Devices on USB or Bluetooth | The web engine of macOS offers neither, so the system part must do it | 3 |
| L99 | Game controllers and music keyboards | Only while the window is open | 3 |
| L100 | Whether the user is at the computer | Only “away”, “back” and “locked” | 2 |
| L101 | Which program is in front | Only its name, for measuring time. Named before adding. | 3 |
| L102 | Opening an installed program | Only after a click | 2 |
| L103 | A layer over the screen, for a break or a ruler | It has a frame with the name of the app, and Esc always closes it | 3 |
| L104 | Several people together | Through the server of the developer. A direct connection would show the address of each person. | 3 |
| L105 | Live voice with a model | The key stays in the system part, and the red sign shows | 3 |

### Keeping order

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L106 | A second key for the developer | It is made at the start. It replaces a lost key and cancels a stolen one. Without it, a lost key ends all updates. | 1 |
| L107 | An app that no longer answers | After five seconds, [its window](../../design/pictures/LibStopped.png) offers to open it again | 1 |
| L108 | Kinds of settings | Choice, switch, text, number, list, keys, folder and account. Other kinds do not exist, so all tabs look alike. | 1 |

### Added after the independent review

| No. | Feature | Rule | Stage |
| --- | --- | --- | --- |
| L109 | Access for everybody | Every control has a name for screen readers. Everything works with the keyboard, with larger text and with less motion. An own surface (L3) needs a text that says the same. The check of the developer fails without this. | 1 |
| L110 | Undo and Redo | The library saves the steps of an app, at least 200, together with its data | 1 |
| L111 | Any address on the internet, for feeds and podcasts | The prompt says “Open any address on the internet”. The system part only fetches, without a login, and never inside the own network. | 2 |
| L112 | A large window, for boards, pictures and sheet music | A normal window of the system with the name of the app in its frame | 2 |
| L113 | Sorting by dragging, a tree, a board, a menu on right click | Shared parts like the others | 2 |
| L114 | A shortcut that is held down to speak | Only as long as the keys are held, with the red point of L19 | 2 |
| L115 | Sending a file with progress | Only to a declared address, and only a file that the user picked | 2 |

### Not possible

People ask for these apps, but the library does not offer them, because each one would need control over the whole computer:

- Blocking websites or other programs.
- A magnifier or a color filter for the whole screen.
- Filling in passwords, and extensions for a browser.
- Widgets on the desktop.
- The sound of the computer itself, for example for live captions.
- Large models that run inside an app. An app uses Ollama or LM Studio through L96 instead.

## Work while the program is closed

Small apps are often useful exactly when nobody looks at them. On a computer with 4 GB of memory, ten careless apps would still ruin everything. These rules allow the first without the second:

1. The page of an app sleeps while the program is closed. Timers, sounds, refresh and live connections run in the system part, which needs very little memory.
2. For a refresh, the system part fetches the address itself. It wakes the app only if the answer has changed, for at most ten seconds.
3. All apps refresh together, so the computer wakes once and not once for each app.
4. While the battery is low or the system saves power, only timers, alarms, recording and sound that the user started go on.
5. The tab of an app names everything that it does while closed, and each point has a switch.
6. An app that breaks the limits three times loses its background work until the user opens it again.
7. Quit ends all of this at once, without a question. Opening at login brings the timers and alarms back, and it shows the ones that were missed.

Each app with work in the background may add at most 3 MB to the memory of the closed program (A95). The test for it uses ten apps that all refresh.

## News from the internet

An app often has to learn that something has changed, for example a new event in a calendar. There are three ways:

Only webhooks need a server with a public address (Three ways in which news from the internet reaches an app):

```mermaid
flowchart LR
  subgraph one [1. Asking regularly]
    a1[App on the computer] -- "every 15 minutes: anything new?" --> s1[Service]
    s1 -- only the changes --> a1
  end
  subgraph two [2. A live connection]
    a2[App on the computer] -- opened once --> s2[Service]
    s2 -- news arrives at once --> a2
  end
  subgraph three [3. A webhook through a relay]
    s3[Service] -- webhook --> r3[Relay with an address] -- live --> a3[App on the computer]
  end
```

A webhook is a message that a service sends to an address as soon as something happens. That address must always be reachable from the internet, and a laptop has none. Google, for example, sends such messages only [to a public HTTPS address](https://developers.google.com/workspace/calendar/api/guides/push).

- **Asking regularly** comes first. It works with every service and needs no server. Services such as Google Calendar answer with only the changes, so each question is small.
- **A live connection** comes second. The app opens it from the computer, so no address is needed. It fits chats and prices.
- **A relay** comes last. It is a small server with a public address that receives webhooks and passes them on. Release 1 and the library run no server, so a developer would have to run the relay. The library only accepts its live connection.

## AI assistants and MCP

MCP is a common plug between AI assistants and tools. An assistant with this plug can use every tool that has it. The library uses it in three directions:

| Direction | Example | How it works |
| --- | --- | --- |
| [Juno uses an app](../../design/pictures/LibTools.png) | “Put a chemistry review into my calendar” | The app names its tools. Juno offers them to the model, and every change asks the user first. |
| Another assistant uses an app | Claude Desktop or Claude Code starts a focus timer | The program offers the tools as a local MCP server. It is off until the user turns it on. Each assistant gets its own secret, only this computer can connect, and web pages are refused. The settings list the connected assistants with ×. |
| An app uses an MCP server | A small window for one tool of a company | The app connects to a declared address and signs in through the browser. |

- **Claude Duet and Muse** work on computers in the cloud. Claude connects to a custom server [from the servers of Anthropic](https://support.claude.com/en/articles/11175166), not from the computer of the user. They therefore cannot reach the program directly. An app for them needs a service with a public address, like the relay above.
- **The version.** The newest version of MCP is from [July 28, 2026](https://blog.modelcontextprotocol.io/posts/2026-07-28/). It no longer needs a lasting connection, which suits a program that sleeps most of the time.
- **Safety.** Reading and changing are separate switches. A tool that changes something always shows what it will do, with Cancel and the action as buttons. Juno marks text from a tool as foreign, but no program can promise that a model never follows it. The first use of each app in a chat therefore asks too, also for reading, and shows the words that are sent. A temporary chat uses no apps.
- **Windows from a server.** MCP servers can also send small interfaces of their own. They could later run in the locked view of L8.

## Seven apps worked through

| App | Features it uses | What was found |
| --- | --- | --- |
| [Focus timer](../../design/pictures/LibTimer.png) | L2, L7, L10, L11, L13, L17, L24 | It works with stage 1, except the time beside the icon, the small window and the shortcut for one action. |
| [Google Calendar](../../design/pictures/LibCalendar.png) | L2, L10, L15, L26, L32, L33, L52 | See the list below. |
| Deadlines from Canvas | L15, L31, L32, L10 | Canvas [forbids asking users for a token](https://canvas.wisc.edu/doc/api/file.oauth.html), and many universities block tokens. The calendar address of Canvas works with L31. |
| Claude tools through MCP | L33, L50, L53 | It works with stage 2. A connection from Claude Duet needs a public address. |
| White noise | L17, L18, L9 | It needs stage 2, because the sound must continue while the program is closed. |
| Flashcards | L5, L25, L27, L10, L62 | It works completely with stage 1. |
| Music control for Spotify | L33, L57 | Spotify allows [only five users](https://developer.spotify.com/blog/2026-02-06-update-on-developer-access-and-platform-security) for apps of small developers. The controls of the system are the better way. |

For Google Calendar there are three ways, and they differ much:

1. **Embedding the page of Google.** This is reliable only for public calendars. A private one needs a login, and Google does not allow its login inside a frame. The library therefore does not recommend it.
2. **[The secret address of the calendar](https://support.google.com/calendar/answer/37648).** The user copies it once from the settings of Google. It needs no login and no approval, but it is read-only.
3. **Sign-in.** The app can then also add events. Reading a calendar counts as sensitive access, so [Google must verify the app of the developer first](https://developers.google.com/identity/protocols/oauth2/production-readiness/sensitive-scope-verification). Until then, [only 100 users](https://support.google.com/cloud/answer/7454865) can sign in.

### Eleven more apps

These apps were chosen because each one asks for something difficult.

| App | Features it uses | What was found |
| --- | --- | --- |
| Unread mails from Gmail | L12, L33, L15, L89 | Google calls reading mails restricted. It needs [a further check](https://developers.google.com/identity/protocols/oauth2/production-readiness/restricted-scope-verification), and a paid one every year if a server is involved. An own mail server through L97 avoids this. |
| [Lecture recorder](../../design/pictures/LibMic.png) | L19, L93, L83, L21 | The page sleeps after closing, so the system part must record. L93 allows this. |
| Python pad | L82, L84, L74 | Python for web pages takes 14 MB, but an app may have 5 MB. L84 solves this without weakening the check. |
| Notes as Markdown files | L95, L72, L73 | A changed file from another program must be noticed. The app shows both versions and never overwrites one. |
| One-time codes | L88, L87, L47 | L88 keeps the secret in the system part, so the app never needs it. |
| Time tracker | L100, L101, L27 | The name of the program in front already says much about a person. It stays local and stands in the prompt. |
| Citation helper | L30, L74, L94 | Word needs copying with formatting for italics (L74). |
| Molecule viewer | L79, L82 | It must stop drawing when nothing moves. Otherwise it empties the battery. |
| Dictionary for marked text | L94, L84, L23 | It needs the accessibility permission on macOS. Without it, the user copies the word instead. |
| DOCX and PPTX to PDF | L38, L39, L82, L84 | Jeffrey moved this from File Converter to the marketplace (W7). LibreOffice must run as WebAssembly. It fits into a package of L84, but it may need more than the 150 MB of memory that an app can use. |
| Values from a device in the laboratory | L98, L2, L27 | It is possible only through the system part, and each kind of device needs its own work. It stays in stage 3. |

## What is never offered

- Other program files, scripts or commands, because they could not be isolated.
- The API keys and logins of the user, in any form.
- The whole screen, recording the screen, and reading keys that are typed elsewhere.
- The data of another app without a choice by the user.
- A window that looks like a prompt of the program or of the system. Nothing can stop an app from drawing one, so real prompts also darken the app buttons, which no app can reach. The program refuses a paste that looks like an API key.
- Advertisements, and code that was not part of the check. Larger packages (L84) are checked with the app.
- Changing the master app, its buttons or another app.

## What release 1 already prepares

The library comes later, but some choices would be expensive to change afterwards. Release 1 therefore follows these rules, and none of them costs time at the start:

1. Juno, Math and File Converter each have a description as a data file, in the form shown below. Buttons, settings and tooltips are built from it.
2. A view and the system part exchange only messages. Each message carries the name of the app and the version of the interface, so a view can later move into a locked page.
3. All requests of an app are checked in one single place, even though the three apps are trusted.
4. Saved data, secrets, requests and long work already live in the system part. Timers, sounds and notifications get a fixed place there, but they are not built.
5. Each app has its own folder for data, named after its identifier.
6. The right-click panel accepts details from any app.
7. The identifiers of apps and the start of links ([app-name]://) are reserved.

## What every app gets without work

- **The look.** Theme, accent color, fonts, animation speed and [every component](../../design/pictures/ComponentsDark.png) come from the library, so [an outside app](../../design/pictures/LibApp.png) looks like the others.
- **The place.** The program provides the app button, the number key, the window, Esc and a settings tab.
- **Settings.** The app only declares them. The program draws them, saves them and uses buttons for two or three choices.
- **The right-click panel.** The app returns up to three details, and the program shows them.
- **Storage.** Each app has its own saved data, which no other app can read. Deleting the app asks first, “Delete Notes? Its data is deleted too”.

The components work with every web framework and without one. The three loading dots are the only loading animation, as already decided.

## An example app

This is the complete description of an app that converts currencies:

```json
{
  "id": "com.example.currency",
  "name": "Currency",
  "developer": "Example Studio",
  "version": "1.2.0",
  "library": 1,
  "icon": "icon.svg",
  "languages": ["en"],
  "window": { "width": 360, "height": 264 },
  "typesOnOpen": true,
  "access": { "network": ["rates.example.com"] },
  "settings": [
    { "key": "from", "label": "Start with", "choices": ["USD", "EUR", "GBP", "JPY"] },
    { "key": "to", "label": "Convert to", "choices": ["EUR", "USD", "GBP", "JPY"] }
  ]
}
```

This is the core of its code. It was checked against the proposed interface and has no type errors:

```ts
import { start, net, ui } from "@app-name/library";

const amount = ui.field({ label: "Amount", value: "100", onInput: show });
const from = ui.choice({ setting: "from" });
const to = ui.choice({ setting: "to" });
const result = ui.answer({ label: "Result" });
let rate = 0;

function show() {
  result.value = rate ? (Number(amount.value) * rate).toFixed(2) : "";
}

async function loadRate() {
  try {
    const address = `https://rates.example.com/${from.value}/${to.value}`;
    const answer = await net.json<{ rate: number }>(address, { keepLast: true });
    rate = answer.data.rate;
    result.detail = answer.fresh ? "" : `Updated ${answer.time}`;
  } catch {
    rate = 0;
    result.detail = "Connection lost";
  }
  show();
}

start({
  open({ root, window }) {
    root.append(ui.column(ui.row(amount, from), ui.row(result, to)));
    window.focus(amount);
    void loadRate();
  },
  settingsChanged: loadRate,
  status: () => [{ label: "Result", value: result.value }],
});
```

The window is drawn first, and the rate follows. Without internet, the last rate shows with its time. [The open app](../../design/pictures/LibApp.png) and [its tab in settings](../../design/pictures/LibSettings.png) show the result.

## How somebody builds an app

1. One command creates a working example app from a template.
2. A second command opens it in the real program, and every saved change appears at once.
3. A third command checks size, speed, access, both themes and the keyboard, and it names each failure.
4. A fourth command packs and signs the app, so that it can be shared as a file.

The template contains a short guide for AI tools. Somebody without programming knowledge can therefore let Claude Code build an app from a description.

## Speed and size

| Subject | Proposed limit | What happens beyond it |
| --- | --- | --- |
| Start of the program | Outside apps load nothing until they are opened, so ten added apps do not slow the start. | This is a duty of the program, and its own test fails. |
| Opening an app | Its window is there within 100 ms with the three dots. Its content should follow within 300 ms on the slow computers. This is an estimate until the first test measures it. | The check of the developer names it. |
| Size | An app is at most 5 MB, without the packages of L84. | Packing fails. |
| Memory while open | 150 MB on the slow computers | The app is closed with a note in its tab. |
| Memory while closed | An app that was closed for five minutes is removed from memory. | The program does this by itself. |
| Movement | At most 1 of 100 frames is late on a slow computer. | The check of the developer names it. |
| At rest | Nothing is drawn or calculated while nothing changes. | After three times, the app loses its background work. |
| While closed | It is woken for at most ten seconds, only after a change. | The program ends it. |
| All apps together | Each app with work in the background adds at most 3 MB to the closed program. | The round of the library fails. |

A web view of its own costs memory for every open outside app. The first test measures how much on the slow computers. If it is too much, only one outside app stays loaded at a time.

It is not yet known whether macOS lets the program read the memory of a single web view. The first test of the library answers this. If it does not, only the memory of all outside apps together can be limited.

## Versions

- The library has a version number, and an app names the one it was built for.
- New versions only add things. Something that must go is announced and keeps working for at least one year.
- Before each release of the program, every app in the marketplace is started with it. The release waits if an app breaks.
- An update may install itself only if its access stays the same, and only three days after it appeared. The user can switch this off for each app. If it wants more, [a prompt asks first](../../design/pictures/LibUpdate.png), and the old version keeps working.
- An update must carry the same signature as the first version, so nobody else can replace an app. The first signature on a computer owns the identifier of the app. L106 covers a lost and a stolen key.

## The later marketplace

[A first design](../../design/pictures/LibStore.png) shows how it could look inside the program. It starts as a signed list in a public repository, so it needs no server and no accounts.

1. The developer sends in the app with its code.
2. Automatic checks repeat the third command above, and they build the app from the code that was sent in.
3. A person reviews the first version. A person also reviews every later version that asks for more access, has a new key or owner, or changes much of the code.
4. The app appears in the list with its developer, access, size and date of the last check.
5. A dangerous app is put on a blocked list. The program reads that list once a day and stops the app, also if it was added as a file. Names and icons like Juno, Settings or those of a provider are refused.

An app can also be [added as a file](../../design/pictures/LibAdded.png). It is isolated in the same way, but nobody has reviewed it. [The prompt says so](../../design/pictures/LibAsk.png) behind the name of the developer. Its updates come only from a new file.

## How the library is tested

- Juno, Math and File Converter may not use hidden shortcuts for their windows. A test fails if one of them does.
- One further app is built only with the public library before its first version is fixed. Whatever is missing then is added.
- A hostile test app tries every forbidden action on macOS and Windows in each round.
- The attack list includes addresses that were not declared, other apps’ data, API keys, the screen and imitated prompts.

## Order of building

1. The isolation test on macOS and Windows, because everything else depends on it.
2. The interface of release 1, opened to outside apps.
3. Permissions, signatures and adding an app from a file.
4. The further test app, the template and the guide.
5. The marketplace.

## Open questions

1. **Web languages only.** The recommendation is yes, because other program files cannot be isolated.
2. **Open code in the marketplace.** The recommendation is that apps there must show their code. The program itself is open source by decision, so this fits. Apps shared as files need not.
3. **Apps from files.** The recommendation is to allow them, because developers need them and the isolation is the same.
4. **Money.** The recommendation is free apps only at the start. Paid apps would need accounts, taxes and refunds.
5. **Work while closed.** The recommendation is to allow it with the seven rules above. Without it, alarms, calendars and white noise are impossible.
6. **Tools for other assistants.** The recommendation is stage 2 and off at first.
