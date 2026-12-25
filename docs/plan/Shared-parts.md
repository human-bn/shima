# Shared parts

This tab holds every value and every rule that all apps share. In the code, each value stands exactly once, in one file, and a check rejects any other value. The components are drawn in [dark](../../design/pictures/ComponentsDark.png) and [light](../../design/pictures/ComponentsLight.png). If a value here and a board differ, Claude Code reports it before it builds.

## Rules with numbers

Each rule below is one requirement. Its test carries its number, and its details stand in the section of the same name.

| No. | Rule | Design |
| --- | --- | --- |
| SR1 | Every color comes from the table Colors. | [All themes and accents](../../design/pictures/FilmThemes/) |
| SR2 | Text can be read on every background, within the limits under Colors. | [Dark](../../design/pictures/ComponentsDark.png), [light](../../design/pictures/ComponentsLight.png) |
| SR3 | Curves take their colors in the order of the table. | [Three curves](../../design/pictures/GraphCurves.png) |
| SR4 | Every text has a size and a weight from the section Text. | [Interface font](../../design/pictures/FontsUI.png), [math font](../../design/pictures/FontsMath.png) |
| SR5 | Every part has its size from the section Space and size. | [Dark](../../design/pictures/ComponentsDark.png) |
| SR6 | Every control has each of the eight states that can apply to it. | [Components](../../design/pictures/ComponentsDark.png), [keyboard ring](../../design/pictures/FocusKeys.png) |
| SR7 | Every movement has one of three lengths and one curve. | [Movements of the program](../../design/boards/AnimMaster.html), [waiting dots](../../design/boards/AnimLoading.html) |
| SR8 | A confirmation prompt appears only in the six places of the table. | [Every prompt](../../design/pictures/PromptAll.png) |
| SR9 | Labels and tips follow the section Tooltips. | [Every text](../../design/pictures/TipRules.png), [in use](../../design/pictures/FilmTips/) |
| SR10 | Every text follows the section Words. | [Failures of Juno](../../design/pictures/FilmChat/), [messages of File Converter](../../design/pictures/ConvTexts.png) |
| SR11 | Every icon follows the section Icons. | [Dark](../../design/pictures/ComponentsDark.png) |
| SR12 | Links and lists follow the last section. | [An opened link](../../design/pictures/EdgeS9.png) |
| SR13 | Every screen, icon, text and movement is an exact copy of its board. Nothing is added, left out, simplified or improved. This rule holds in every round. | Every board of the tab Designs |

## Colors

| Name | Used for | Dark | Light |
| --- | --- | --- | --- |
| text | Text and icons | #f7f1ea | #1f1b18 |
| secondary | Labels, details, icons at rest | #c9bfb5 | #5f574f |
| faint | Handles for dragging | #8f867d | #857c73 |
| glass | Buttons, windows, panel with glass | rgba(44, 38, 34, 0.86) | rgba(250, 247, 242, 0.86) |
| solid | The same parts without glass, menus, prompts | #2d2723 | #f9f6f1 |
| control | Buttons, fields, boxes | white 8% | black 5% |
| hover | Pointer on a control | white 11% | black 6% |
| selected | The chosen option, tab or row | white 16% | black 8% |
| focused | The Math row in use | white 4.5% | black 3.5% |
| darker box | Settings that belong to a choice | black 24% | black 4.5% |
| line | Thin lines between rows | white 9% | black 9% |
| control border | Border of controls | white 13% | black 13% |
| window border | Border of windows | white 16% | black 14% |
| scrollbar | Scrollbars | white 28% | black 25% |
| green | Done, copied, connected | #5fd08a | #17804a |
| red text | Failed, invalid | #ff6b6b | #c62f35 |
| red button | Delete, Stop | #c62f35 | #c62f35 |
| red tint | Background of a failure | red text 14% | red text 14% |
| dim | The screen during a selection, the window behind a prompt | rgba(8, 10, 12, 0.46) | rgba(8, 10, 12, 0.34) |

The accent is orange #e5702a, blue #3d8bf2, violet #8b6cf0 or rose #e5527a in both themes. Its tint is the accent at 14 percent, and text on it is white.

The graph has eight curve colors. The first curve has the accent color, and the others follow in this order without it. Then they repeat.

| Curve color | Dark | Light |
| --- | --- | --- |
| Orange | #e5702a | #d9621f |
| Blue | #3d8bf2 | #2f7fe6 |
| Violet | #8b6cf0 | #7a59e6 |
| Rose | #e5527a | #d63f66 |
| Teal | #1fa89b | #158579 |
| Gold | #cf9f12 | #9c7600 |
| Brown | #a5673f | #8f5631 |
| Sky | #54b8e0 | #1d86b3 |

Blue and violet look almost alike to people with red-green color blindness. The curve of the row in use is therefore drawn 3 pixels wide, and the others 2.2 pixels.

- Each color has one meaning. The accent marks what is selected, typed in or the main action.
- Glass blurs what is behind it by 28 pixels and raises its saturation. Solid uses no blur at all.
- Text and secondary text have a contrast of at least 4.5 to 1 in both themes on every solid background. On glass over pure white or pure black, secondary text can fall to 3.3 to 1. A check measures every pair against these limits. In the same case, red and green text can fall to 2.3 to 1, so an icon or a clear word always stands with them. White on the accent has 3.1 to 3.8 to 1, which is an approved choice.

## Text

| Size | Line height | Used for |
| --- | --- | --- |
| 12 | 16 | Details, labels, tooltips |
| 13 | 20 | Everything else |
| 14 | 20 | Titles |
| 21 | 28 | Mathematics, always in the math font |
| 10 | 12 | Numbers on the app buttons and at the axes of the graph |
| 30 and 20 | 38 and 28 | Only the message in the middle of the screen in the mode Screen |

- The weight is 400. Titles, names of groups in settings and main buttons have 500.
- No text is in capitals only, underlined at rest or in italics, except letters in mathematics.
- Text in a control is centered by the height of its capitals, not by its line.
- Text that is too long is cut with “…”. File names are cut in the middle, so that the ending stays visible, and a label shows the full name.
- Numbers that change have digits of equal width.

## Space and size

| Part | Value |
| --- | --- |
| Distances | 4, 8, 12, 16 or 24. Only a question and an answer in a chat stand 32 apart (JR68). |
| Window | Corner 20, inner distance 16 |
| Header of a window | 28 high, then 12 |
| Button, field, segmented control | 36 high, corner 10, text 12 from the edge |
| Compact button | 28 high, corner 8 |
| Row in settings | 44 high |
| Item in a menu or list | 34 high, corner 8 |
| Menu | Corner 12, inner distance 4, opens 4 from its button |
| Prompt | 320 wide, corner 16, inner distance 16, in the middle of the window |
| Icon button | 32, icon 18 |
| Switch | 36 × 20 |
| Scrollbar | 4 wide, 4 from the edge, only while the content is longer than its box |
| Row in the model menu, detail in the right-click panel | 28 high |
| Button and segmented control in a settings row | 28 high |

- The corner of an inner part is the outer corner minus the distance between them.
- No part is larger than the space inside its container. A check measures every part on every screen.
- A segmented control never leaves empty space.
- The area for the pointer is at least 24 × 24, also around smaller icons.

## States

| State | How it looks |
| --- | --- |
| Rest | The values above |
| Pointer on it | Background “hover” after 80 ms |
| Pressed | Smaller by 3 percent for a button, darker for a row |
| Keyboard ring | 2 pixels in the text color, 2 pixels outside the part, or inside it in a segmented control |
| Off | 40 percent visible, no hover, no pointer change |
| Chosen | Background “selected”, or an accent border for cards |
| Wrong input | Red border and one short text under the field |
| Waiting | Three dots that pulse one after another |

## Movement

| Size | At Fast | Used for |
| --- | --- | --- |
| Small | 80 ms | Hover, color, menus closing, switching a tab |
| Medium | 120 ms | Menus and prompts opening, rows appearing, switches, the panel |
| Large | 160 ms | The app buttons fanning out, a change of the window size, words of an answer |

- The curve is cubic-bezier(0.2, 0.8, 0.2, 1), and nothing swings past its end.
- Only position, size through scaling, and visibility are animated.
- A movement can be interrupted at any time and continues from where it is.
- Nothing waits for a movement: a click during it already works.
- All movements are on the boards: [program](../../design/boards/AnimMaster.html), [Juno](../../design/boards/AnimJuno.html), [Math](../../design/boards/AnimMath.html), [File Converter](../../design/boards/AnimConv.html), [settings](../../design/boards/AnimSettings.html).

## Prompts

Return presses the right button, and Esc means Cancel. Nothing else in the program asks for a confirmation.

| Where | Title | Second line | Buttons |
| --- | --- | --- | --- |
| A saved chat | Delete this chat? | None | Cancel, Delete in red |
| An API key | Delete the ChatGPT key? | None | Cancel, Delete in red |
| Fork in a temporary chat | Fork into a normal chat? | The copy will be saved in chat history | Cancel, Fork |
| More than 20 files or 500 MB | Make 240 files? | Needs about 1.3 GB | Cancel, Convert |
| Not enough space | Not enough space | Needs about 3.2 GB but only 1.1 GB is free | Cancel, Convert anyway |
| Delete all in settings | Delete all stored data? | Chats, rows, API keys and settings | Cancel, Delete all in red |

Design: [every prompt](../../design/pictures/PromptAll.png).

## Tooltips

| Kind | Look | Rule |
| --- | --- | --- |
| Label | 24 high, text 12, corner 6 | It appears after 400 ms beside the pointer, 20 right and 21 down, and stays inside the window. Where it would be cut off, it moves to the left of the pointer or above it. |
| Tip that shows once | 32 high, text 13, corner 8, with an arrow | The next click or key closes it, and only one shows at a time. |

| App | Labels |
| --- | --- |
| Juno | Chats, Temporary chat, New chat, End temporary chat, Send, Stop, Copy, Retry, Fork, Edit, Rename, Delete, Box, Freeform, Screen, Drag to select, the size of the area |
| Math | New row, Undo, Redo, Show in graph, Show as fraction, Copy, Delete |
| File Converter | Filetype incompatible, will be skipped. Filetype already PNG, will be skipped. Already PNG. The full file name. Remove |
| Settings | Show, Hide, Remove |

A button with a visible text never has a label. The app buttons, Settings, × of the program, the arrow and the three zoom buttons of the graph, and the button to the end of a chat have none either. They only have a name for screen readers. The tips that show once are “Click here or press Option Shift S to open” with its variants in the tab Master app, and “Click a mode to select again”. Design: [every tooltip](../../design/pictures/TipRules.png).

## Words

- A text is as short as possible and has no full stop at its end, unless it has two sentences. Only the sentences under the API keys keep their full stop, because Jeffrey worded them that way.
- Buttons say what happens: Delete, Convert, Allow. They never say OK or Yes.
- A failure says what happened in at most six words. The one exception is “Selection too large, select a smaller area”. It has no code, no apology and no exclamation mark.
- The same thing has the same word everywhere: Retry, Settings, Chat, Selection.
- Sizes use KB, MB and GB with one digit after the point at most. Times use the clock of the system.
- All texts stand in one file, so that they can be checked and translated.

## Icons

All icons are drawn as lines of 1.7 on a grid of 24, with round ends. They stand in one file. An icon without a text always has a name for screen readers. The square with a dot is the placeholder for [Logo].

## Links and lists

- A link opens in the browser of the user. The new window stands in front of the program.
- Every list with more than 50 entries draws only its visible rows.
- The wheel scrolls the part under the pointer, and at its end nothing else starts to scroll.
- A list that is cut off fades at the hidden side.
