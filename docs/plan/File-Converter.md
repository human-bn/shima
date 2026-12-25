# File Converter

This tab states everything that File Converter does in release 1. The numbers CR1, CR2 and so on are used by the tests and prompts. Rules such as C1 stand in the tab Open decisions.

## Adding files

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| CR1 | Files are added by a click on the left box, by “Add more”, or by dropping them anywhere on the window. | Each way is used with 1 and with 50 files. | Approved |
| CR2 | A dropped folder adds every file inside it, also from folders in it. | A folder with three levels is dropped. | Approved |
| CR3 | The real type is read from the content and not from the ending. | A PNG that is named .jpg is added. | Approved |
| CR4 | A file that is already in the list is not added twice. Its row shows “Already added” for a moment. | The same file is dropped twice, also through a shortcut. | Approved |
| CR5 | If nothing in a drop can be converted, the box says so while the files are held over it, for example “DWG files can’t be converted”. | Five unknown types are held over the window. | Approved |
| CR6 | A file that does not fit the most common kind stays in the list, dimmed. Its label says “Filetype incompatible, will be skipped”. | A song is added to three pictures. | Approved |
| CR7 | At most 500 files. The box says “At most 500 files” while more are held over it. | 501 files are dropped. | Approved |
| CR8 | 500 files are listed within one second on the slow computers. | The time is measured. | Approved |
| CR9 | A locked PDF asks for its password when it is added. A wrong one turns the field red, with “Wrong password” under it. | A locked PDF is opened with both passwords. | Approved |
| CR10 | The originals are only read, never changed, moved or deleted. | The checksum of each original is compared after every test. | Approved |

Designs: [empty, a folder, a file that fits nothing, the same file again, a file that does not match, a locked PDF, steps 1 to 7](../../design/pictures/FilmConv/) (CR1 to CR6, CR9), [a wrong password](../../design/pictures/ConvPassword.png) and [Start without the password](../../design/pictures/ConvLocked.png) (CR9), [every message in a box or row](../../design/pictures/ConvTexts.png) (CR7, CR25), [four use cases](../../design/pictures/FlowConv/).

## Types

The type menu shows first what fits the files best. Everything after the line in the last column stands under “More options”.

| Added files | Shown at once | Under “More options” |
| --- | --- | --- |
| Photos (HEIC) | PNG, JPG, WEBP, TIFF, PDF | None |
| Pictures (JPG, PNG, WEBP, TIFF, BMP) | PNG, JPG, WEBP, TIFF, PDF, and HEIC on macOS | None |
| Drawings (SVG) | PNG, JPG, WEBP, PDF | None |
| Moving pictures (GIF) | WEBP, MP4, WEBM | PNG and JPG of the first frame |
| PDF | PNG and JPG, one for each page | TXT, only the text |
| Pictures and PDF together | PNG, JPG, PDF | None |
| Sound (MP3, WAV, FLAC, M4A, OGG, AAC) | WAV, FLAC, M4A, OGG, AAC, MP3 | MP4 with a black picture |
| Video (MOV, MP4, MKV, WEBM, AVI) | MP4, WEBM, MKV, MP3, WAV, M4A | An animated GIF |

A type that all files already have is not offered.

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| CR11 | The menu offers only types that every file can become, dimmed files left out. | The nine sets of the board are added. | Approved |
| CR12 | A file that already has the chosen type is skipped. Its label says “Filetype already PNG, will be skipped”. | A PNG is added to photos, and PNG is chosen. | Approved |
| CR13 | If every file already has the type, Start is off, and its label says “Already PNG”. | Three PNG files and PNG are chosen. | Approved |
| CR14 | With “Auto-convert when type is picked” on, the conversion begins with the choice. The prompts of CR15 still ask first. | The setting is used both ways, also with a PDF of 240 pages. | Approved |

Designs: [nine sets of files and their menus](../../design/pictures/ConvScenarios.png) (CR11), [choosing a type, steps 8 to 10](../../design/pictures/FilmConv/) (CR13), [the label of a file that already has the type, step 3](../../design/pictures/FilmTips/) (CR12).

## Quality

There are no settings for quality, so the values below must be right for nearly everybody.

| Result | How it is made |
| --- | --- |
| PNG, TIFF, FLAC, WAV | Without any loss |
| JPG | Quality 90, with full color for text and drawings |
| WEBP | Quality 85, without loss if the source is a PNG or a GIF |
| HEIC | The best setting of macOS |
| Pictures in general | The rotation of the camera is applied, and the color profile stays. A transparent background becomes white in JPG. |
| PNG or JPG from SVG | The size of the drawing, but at least 2,048 pixels on its longer side |
| PNG or JPG from PDF | 200 dots per inch, one file for each page |
| PDF from pictures | One PDF for each picture. JPG keeps its quality, but its hidden details are removed. HEIC is stored as JPG of quality 90, and all others without loss. |
| MP4 | Copied without a new encoding if the content fits. Otherwise the encoder of the system, with the size and the frame rate of the source. |
| WEBM | VP9 in its fast setting |
| MKV | Copied without a new encoding |
| MP3 | 192 kbit/s, changing with the content |
| M4A, AAC, OGG | 160 kbit/s |
| GIF from video | 480 pixels wide, 12 frames per second, an own set of colors for each clip |

## Converting

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| CR15 | Start estimates the number and the size of the results within 300 ms. Above 20 files or 500 MB, the prompt asks. If the space is too small, the other prompt asks. | A PDF with 240 pages and a nearly full disk are used. | Approved |
| CR16 | Start turns into Stop, and Stop into Resume, in the same place. The type, Add more and Clear all are off while it runs. | The buttons are pressed in every state. | Approved |
| CR17 | The arrow between the boxes fills with the share of the whole work that is done. | The share is compared with the finished bytes. | Approved |
| CR18 | Each result shows Waiting, a percentage, or its size when it is finished. | Five files are converted. | Approved |
| CR19 | Small files are converted side by side, and videos one after another. One processor core always stays free. | The processor is measured while the user types in Math. | Approved |
| CR20 | Stop holds the running file within 200 ms. Resume continues it from the same point. | A video is stopped ten times, and the result is compared with an unbroken one. | Approved |
| CR21 | Files that are dropped while it runs stop the work and join the list. Resume continues with all of them. | Two files are dropped at 60 percent. | Approved |
| CR22 | Another type after Stop starts again from the first file. Finished results stay in the folder and in the list. | The type is changed after one of three files. | Approved |
| CR23 | The work goes on while another app is shown and while the program is closed. | Both are done during a video. | Approved |
| CR24 | Each file is converted in its own process, which has no internet and can read only this file. It uses the sandbox of macOS and a restricted process on Windows. Round 1 proves that the video encoder of the system still works inside it. | A damaged file and a hostile file are converted. | Approved |
| CR25 | A damaged file turns red with one reason, and the others continue. A full disk or a missing folder stops the work instead (CR32). | One of five files is damaged. | Approved |

| Text in a row | When |
| --- | --- |
| Damaged | The file cannot be read to its end |
| Not supported | The type is known, but this kind of it cannot be converted |
| Not saved | Only the file at which the work paused, because the disk is full or the folder is gone. Resume makes it again. |
| Password needed | A PDF is still locked at Start, and it is skipped |
| Took too long | One file has made no progress for two minutes |

## Results

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| CR26 | Each result goes into the chosen folder as soon as it is finished. The first folder is Downloads. | The folder is watched. | Approved |
| CR27 | A result has the name of its source. If that name exists, it gets “(1)”, and nothing is ever replaced. | The same files are converted three times. | Approved |
| CR28 | Several results from one file, such as the pages of a PDF, go into a folder with its name. | A PDF with 3 and one with 240 pages are converted. | Approved |
| CR29 | The folder never shows an unfinished file. | The folder is read a hundred times during a conversion. | Approved |
| CR30 | “Show in Downloads” opens the folder and selects the results. It carries the name of the chosen folder. | Two folders are used on both systems. | Approved |
| CR31 | After converting, the type is empty again, skipped files are normal, and the newest results stand on top. | The same files are converted to PNG and then to PDF. | Approved |
| CR32 | If the disk is full or the folder is gone, one message stands at the bottom of the box with its button. The work pauses. | A small disk is filled, and the folder is deleted. | Approved |
| CR33 | The list of files and results is saved, but never a copy of them. A source that is gone when the program opens leaves the list. | A source is deleted while the program is closed. | Approved |
| CR34 | File Converter never opens a connection to the internet. | The connections are recorded during the whole test. | Approved |

| No. | Requirement | Test | Status |
| --- | --- | --- | --- |
| CR35 | If files are added after the work and the same type is chosen, only the new ones are converted. Without new files, all are converted again. | Two files are added after five finished ones. | Approved |
| CR36 | Clear all empties the list, the results and the type. Files on the disk stay. | It is pressed after a conversion. | Approved |
| CR37 | The history setting clears the list as in Math (MR39, MR40). A password is never saved. | The clock of the test is moved forward. | Approved |
| CR38 | A result keeps only the details of the table “What a result keeps”. | Files from a phone, a camera, an action camera and a drone are converted into every type. Each result is searched for the known values. | Approved |

Designs: [converting, stopping and dropping more files, steps 11 to 17](../../design/pictures/FilmConv/) (CR16 to CR22), [finished, step 18; names that exist, step 20; a damaged file, step 21; a second type, step 22; new files after the work, step 23](../../design/pictures/FilmConv/) (CR25 to CR31, CR35), [skipped files after the work](../../design/pictures/ConvSame.png) (CR31), [many files](../../design/pictures/ConvMany.png) and [too little space](../../design/pictures/ConvSpace.png) (CR15), [disk full](../../design/pictures/ConvFull.png) and [folder not found](../../design/pictures/ConvGone.png) (CR32), [every movement](../../design/boards/AnimConv.html).

## Speed

Measured on the slow computers, from Start to the finished file:

| Work | Limit |
| --- | --- |
| A photo with 12 megapixels from HEIC to JPG | 1.5 seconds |
| 20 such photos | 30 seconds, because one of the two cores stays free |
| A PDF page to PNG | 1 second |
| One hour of sound from WAV to MP3 | 90 seconds |
| 200 MB of video from MOV to MP4, content fits | 5 seconds |
| One minute of video in 1080p to MP4 with a new encoding | 60 seconds |
| One minute of video in 1080p to WEBM | Not known yet, it can take many minutes. Round 1 measures it. |

These are first estimates. Round 11 measures them, and Jeffrey then sets the final limits.

## Settings

| Setting | Values | First value |
| --- | --- | --- |
| Auto-convert when type is picked | On, off | Off |
| Save to | Any folder of the user | Downloads |
| Clear history | After a set time, When computer turns off, Never | After 7 days |

[The tab in settings](../../design/pictures/SettingsConverter.png) shows all three.

## Hidden details, DOCX and PPTX

### What a result keeps

Files hold hidden details beside their content, such as the place of a photo. Only the details in this table are kept. Everything else is removed, so nothing can be forgotten.

| Kept | Reason |
| --- | --- |
| Date and time of the photo or video | Photos would otherwise lose their order. The new file itself has the current date. |
| Exposure and model of the camera | Useful in courses, and shared by millions of cameras |
| Color profile | The colors would otherwise change |
| Title, artist, album, number, cover and language of music | They belong to the content |
| Chapters and subtitles, if the new type can hold them | They belong to the content |

| Removed | Reason |
| --- | --- |
| Place, also from the data tracks of action cameras and drones | It often shows where somebody lives |
| Names of people, author, copyright, captions and keywords | They name people |
| Serial numbers, private notes of the maker, identifiers, certificates of origin | They connect different files with one device or person |
| The small preview inside a photo | It can still show parts that were cut away |
| Name and mail address of the buyer in music | They name the buyer |
| Author and program in a PDF | They name people |

The rotation of a photo is applied to the picture itself. A skipped file is not changed, so it keeps all its details.

The original always keeps everything. Status: Approved

### What DOCX and PPTX to PDF would add

No small library draws these files like Word and PowerPoint. The free way is a part of LibreOffice. Its parts were measured on December 24, 2026 by converting a report and a presentation, and by counting every file that was opened. The measurement ran on Linux. macOS and Windows were not measured, so these numbers are the least that must be expected there.

| Part | Needed for | On the disk |
| --- | --- | --- |
| Engine that reads, arranges and writes the pages | Both | 117 MB |
| Word files | DOCX | 25 MB |
| PowerPoint files and their charts | PPTX | 20 MB |
| Rules for all languages and scripts | Both | 36 MB |
| Supporting libraries | Both | 61 MB |
| Free fonts with the same widths as Calibri, Cambria, Arial and Times | Both | 8 MB |
| **Only DOCX** |  | **247 MB** |
| **Only PPTX** |  | **242 MB** |
| **Both** |  | **267 MB, and 75 MB to download** |

The second type costs only 20 to 25 MB more, so either both come or none. New Word files use the font Aptos, which has no free copy with the same widths. Their lines can therefore break at other places. Nothing inside such a file is loaded from the internet, and no macro runs.

| Way | Size | Problem |
| --- | --- | --- |
| The part above, downloaded only when somebody first needs it | 75 MB to download, 267 MB on the disk | One more prompt, and the first conversion waits for the download |
| [An engine cut down to DOCX](https://www.nuget.org/packages/SlimLO.NativeAssets.macOS) | 83 MB to download for both kinds of Macs | No PPTX, and only a few thousand people have used it |
| Word or PowerPoint, if they are installed | 0 MB | It works only for their owners, and those programs open for it |
| Inside the program from the start | 267 MB for everybody | Everybody pays for it, also those who never need it |

**Decision.** This conversion is not a part of the program. It waits for the marketplace and becomes an app there (W7). No code or button for it exists in release 1.

An app of the library cannot contain a normal program, so LibreOffice must run in it as WebAssembly. Its developers reported in 2024 [32 MB for the program and 15 MB for its data](https://sfscon.it/wp-content/uploads/2024/11/17307577791742024-11-08-Moritz-Duge-Allotropia-LibreOffice-JavaScript-WebWidget-SFSCON-2024.pdf), which fits into a package of L84. Another developer measured [10 to 15 seconds to start and 200 to 300 MB of memory](https://dev.to/digitalofen/i-tried-running-file-conversion-fully-in-the-browser-wasm-libreoffice-ffmpeg-57mh) for one file. That is more than the 150 MB that an app may use, so this limit must be decided again when the app is planned. Status: Approved
