# Logic diagrams

Each diagram shows one flow from its first event to its last. The numbers in brackets are the requirements that a step fulfils. If a diagram and a requirement disagree, the requirement counts, and Claude Code reports the difference.

## 1. The shortcut and the icon

Designs: [opening on macOS and Windows](../../design/pictures/FilmMaster/) (steps 2 to 9) and [the movement](../../design/boards/AnimMaster.html).

```mermaid
flowchart TD
  A[Shortcut pressed] --> B{Is the program open?}
  I[Icon clicked] --> C{Is the program open?}
  B -- no --> O[Find the display in use, A10]
  B -- yes --> D{Does it have the keyboard?}
  D -- yes --> X[Close]
  D -- no --> K[Give it the keyboard]
  C -- no --> O
  C -- yes --> X
  O --> P[Calculate the position, A26 to A34]
  P --> S[Show the window within 100 ms, A11]
  S --> J{Which app is first?}
  J -- Juno --> R{Was an answer running at the last closing?}
  R -- yes --> Q[Show that chat, A16]
  R -- no --> N[Show a new chat, A15]
  J -- Math --> M[Show the saved rows]
  J -- File Converter --> F[Show the saved files]
```

## 2. Esc

Design: [what one press closes](../../design/pictures/EdgeS7.png).

```mermaid
flowchart TD
  E[Esc pressed] --> A{Is an area being drawn?}
  A -- yes --> A1[Cancel only this drawing, A45]
  A -- no --> B{Is the right-click panel open?}
  B -- yes --> B1[Close the panel, A54]
  B -- no --> C{Is a prompt open?}
  C -- yes --> C1[Same as Cancel]
  C -- no --> D{Is a menu, a field in editing or settings open?}
  D -- yes --> D1[Close all of them at once]
  D -- no --> X[Close the program, S1]
```

Settings with an open menu inside count as one thing. This keeps the promise of at most two presses.

## 3. A question to Juno

Designs: [waiting, stopping and every failure](../../design/pictures/FilmChat/) (steps 1 to 7), [the queue](../../design/pictures/JunoQueue.png), [Send now](../../design/pictures/JunoQueueSent.png), [Stop with a queue](../../design/pictures/JunoQueueStop.png) and [the interrupted answer](../../design/pictures/JunoInterrupted.png).

```mermaid
stateDiagram-v2
  [*] --> Ready
  Ready --> Sending: Send or Return
  Sending --> Searching: the model searches the web
  Searching --> Answering: first word
  Sending --> Answering: first word
  Answering --> Searching: the model searches again
  Answering --> Done: end of the answer
  Sending --> Stopped: Stop or Send now
  Searching --> Stopped: Stop or Send now
  Answering --> Stopped: Stop or Send now
  Sending --> Failed: error or no connection
  Answering --> Failed: error or no connection
  Searching --> Failed: error or no connection
  Answering --> Interrupted: Quit
  Searching --> Interrupted: Quit
  Sending --> Interrupted: Quit
  Done --> Sending: next question in the queue
  Stopped --> Sending: Send now had a question
  Failed --> Sending: Retry
  Interrupted --> Sending: Retry
  Stopped --> Sending: Retry
  Done --> Ready: the queue is empty
```

In Failed, Stopped and Interrupted the text that arrived stays. In Failed and after Stop, the queue waits (JR24). Closing the window changes nothing in this diagram.

## 4. From a selection to the chat

Designs: [the area being drawn](../../design/pictures/JunoBox.png), [a mode turned off](../../design/pictures/JunoModeOff.png), [selecting step by step](../../design/pictures/FlowJuno/) and [the missing permission](../../design/pictures/FilmSetup/) (steps 12 and 13).

```mermaid
flowchart TD
  A[A mode is on] --> B[Mouse pressed]
  B --> C[Dim the screen, hide the window and the buttons, JR6]
  C --> D[Mouse moves, draw the area]
  D --> E[Mouse released]
  E --> F{Moved less than four units?}
  F -- yes, not in Screen --> G[Mode off, show everything again, JR7]
  F -- no --> H[Take the picture of this display without the program, JR14]
  H --> I{Did it work?}
  I -- never allowed, or the permission was taken away --> P[Show Allow Screen Recording with its button]
  I -- yes --> K[Cut the area, scale to 1568 pixels, compress]
  K --> L{Auto-upload on?}
  L -- no --> M[Handles and Upload on the screen, JR10]
  M -- Cancel or Esc --> G2[Drop the area, the mode stays on, show the window]
  M -- Upload --> N
  L -- yes --> N[Picture in the chat, message box active, JR17]
  N --> O{Keep selection mode on?}
  O -- yes --> A
  O -- no --> Q[Mode off, the page works again, JR8]
```

## 5. A new API key

Designs: [typed](../../design/pictures/SettingsJunoTyped.png), [several providers fit](../../design/pictures/SettingsJunoKeyAsk.png), [checking](../../design/pictures/SettingsJunoKeyCheck.png), [rejected](../../design/pictures/SettingsJunoKeyRefused.png), [no internet](../../design/pictures/SettingsJunoKeyOffline.png) and [saved](../../design/pictures/SettingsJunoKeys.png).

```mermaid
flowchart TD
  A[First character in the field] --> B[Submit appears]
  B --> C[Submit pressed]
  C --> D{Does the form of the key fit one provider?}
  D -- several --> E[Show the probable ones and Other, J15]
  E --> F[User picks a provider]
  D -- one --> G
  F --> G[Ask that provider once for its models]
  G --> H{Answer}
  H -- accepted --> I[Store the key, empty the field, hide Submit]
  I --> J[Selector and settings show the provider at once]
  H -- refused with 401, or 400 from Gemini --> K[API key rejected in red, nothing is stored]
  H -- too many requests or an error of the provider --> K2[The matching failure in red, the key stays in the field]
  H -- no internet --> L[Connection lost, the key stays in the field, J24]
```

## 6. A changed row in Math

Designs: [rows with every kind of answer](../../design/pictures/FilmMath/), [the use of Math from start to end](../../design/pictures/FlowMath/) and [a row that takes too long](../../design/pictures/EdgeM5.png).

```mermaid
flowchart TD
  A[Key pressed] --> B[Draw the character in the next frame, MR11]
  B --> C[Stop the calculation of the old input, MR28]
  C --> D{Can the input be read?}
  D -- no --> E[After one second: Incomplete, MR37]
  D -- yes --> F1{Is it an equation or inequality with exactly one unknown?}
  F1 -- yes --> H
  F1 -- no --> F{Is a letter undefined above?}
  F -- yes, a letter other than x and y --> G[Undefined, offer a slider, MR17 and MR18]
  F -- only x or y, without an equals sign --> G3[Graph icon, no slider]
  F -- no --> H{What is it?}
  H -- arithmetic or list --> I[Calculate]
  H -- definition --> J[Store the letter for the rows below]
  H -- inequality with one unknown --> L2[Solve its edges, show the range]
  L2 --> Q
  H -- equation --> K{How many unknowns?}
  K -- one --> L[Search and refine all roots]
  K -- more --> M{Does it complete a system above?}
  M -- yes --> N[Solve the system]
  M -- no, only x and y --> O[Only the graph icon]
  M -- no, three or more unknowns --> O2[No answer and no icon]
  L --> P[Put each root back into the equation, MR23]
  N --> P
  I --> Q[Show the answer]
  P --> Q
  J --> R
  Q --> R[Calculate the rows below that use this one, MR29]
```

Three dots show if a step lasts longer than 100 ms, and “Took too long” ends it after ten seconds.

## 7. A conversion

Designs: [every state](../../design/pictures/FilmConv/), [the prompt before many files](../../design/pictures/ConvMany.png), [a full disk](../../design/pictures/ConvFull.png) and [a missing folder](../../design/pictures/ConvGone.png).

```mermaid
stateDiagram-v2
  [*] --> Empty
  Empty --> Files: files added
  Files --> Chosen: type picked
  Chosen --> Converting: Auto-convert is on
  Chosen --> Asking: Start or Auto-convert, large result or little space
  Asking --> Chosen: Cancel
  Asking --> Converting: Convert
  Chosen --> Converting: Start
  Converting --> Paused: Stop
  Converting --> Paused: files dropped
  Converting --> Paused: disk full or folder gone
  Converting --> Paused: Quit
  Paused --> Converting: Resume
  Paused --> Converting: a new folder is chosen
  Paused --> Chosen: another type picked
  Paused --> Empty: Clear all
  Converting --> Files: all files finished
  Files --> Empty: Clear all
```

A damaged file does not leave Converting. It turns red, and the next file starts (CR25). After Quit, only a click on Resume leads back, and the interrupted file starts from its beginning (A47).

## 8. An update

Designs: [every state in settings](../../design/pictures/EdgeS8.png) and [Restart to update in the panel](../../design/pictures/FilmMaster/) (step 20).

```mermaid
stateDiagram-v2
  [*] --> Unknown
  Unknown --> Checking: once a day while closed, or a click
  Checking --> Current: no newer version
  Current --> Unknown: after three seconds
  Checking --> Offline: no internet
  Offline --> Checking: Retry, or the next day
  Checking --> Downloading: newer version
  Downloading --> Offline: connection lost
  Downloading --> Failed: damaged or wrong signature
  Failed --> Checking: Retry, or the next day
  Downloading --> Ready: signature is valid
  Ready --> Installing: click on Restart
  Installing --> [*]: the new version opens, A84
```

## 9. What happens while the program is closed

Designs: [the panel while work runs and after it](../../design/pictures/FilmMaster/) (steps 15 to 18).

```mermaid
flowchart TD
  A[The window closes] --> B[The page returns to its starting state, A50]
  B --> C{Is an answer or a conversion running?}
  C -- yes --> D[The system part goes on and saves it]
  D --> E[Details appear in the right-click panel, A56]
  E --> F
  C -- no --> F[The page sleeps]
  F --> G{Has a day passed?}
  G -- yes --> H[Look for an update, check the history setting]
  H --> F
  G -- no --> F
```
