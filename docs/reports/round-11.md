# Round 11: File Converter

File Converter works on this Mac: pictures, drawings, PDF, sound and video, with every state of its boards. On Windows it is only a shell without a converter. **MP3 as a result is missing, and the build on GitHub stops, until you have answered questions 1 and 2.**

Tested on this Mac: MacBook Pro M1, 16 GB, macOS 26.5.2, one display of 1440 × 900 at 200 percent.

## Libraries

**Correction of December 31:** PDFium is a ready-made package and is not built from its source, as this report said before. Google does not offer finished files, so it comes from the project [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F8230). I compared its checksum with the one of its release, and they are the same. The checksum is stored, and every build stops if the package differs. All other parts lie in the repository as their source and are built from there. Nothing is loaded during a build. The sizes are those for Apple chips. A version for both kinds of chips is about twice as large.

| Part | What it does | License | Size |
| --- | --- | --- | --- |
| FFmpeg 9.1 | Sound, video and moving pictures | LGPL 2.1 or later, without any part under the GPL | 12.3 MB, with the four below |
| libvpx 1.17.0 | WEBM | BSD 3 | In FFmpeg |
| libvorbis 1.3.7 and libogg 1.3.6 | OGG | BSD 3 | In FFmpeg |
| libwebp 1.6.0 | WEBP | BSD 3 | In FFmpeg |
| PDFium 8230 | Pages of a PDF, and its text | BSD 3 and Apache 2.0, with 17 small parts of its own | 7.6 MB |
| resvg 0.45.1 and svg2pdf 0.13.0 | Drawings | MIT or Apache 2.0 | 3.8 MB, with our own converter |

HEIC, JPG, PNG and TIFF are read and written by macOS itself, so libheif is not needed on the Mac. Own code instead of these parts would take years and would be less safe. `THIRD-PARTY.md` lists all of them, with about 50 smaller Rust libraries that they bring.

## Built

CR1 to CR38, A47, A48 and T16.

- **Closed in:** Each file is converted in a process of its own. It has no internet, cannot write, and reads only this one file. The results come back through a pipe.
- **Real types:** The content decides, not the ending.
- **Nothing half finished:** A result appears in the folder only when it is complete, and nothing is ever replaced.
- **Private:** Only the details of your table are written into a result. I searched every result for hidden names, places and serial numbers and found none.
- **The right-click panel** shows the running work, and afterwards the results that you have not seen yet.

## Tests

| Kind | Result |
| --- | --- |
| Page tests | 102 of 102. Two of them ask the internet. They failed in several runs, because the connection of this Mac kept breaking off, and pass when it holds. |
| Rust tests | 148 of 148 in the program, 10 of 10 in the converter |
| New window tests | 19 of 19, also after the last change |
| All window tests, release version | 248 of 253 pass, and one more exists only for Windows. The other five need the keys Option Shift S, which your open Shima holds. |
| Every type into every type | 274 of 280. The other six are videos without sound that should become sound. |
| Results examined by other programs | 274 of 274 can be opened and have the right size and length, and no hidden name or place. The colors agree, except in eight results from CMYK pictures without a color profile and in one PDF from a transparent picture. There, both programs mix the colors differently. |
| 50 damaged files | 36 turn red. The other 14 can still be read to their end, see the decisions. |
| Inside of the bundle of macOS | The first ten tests of File Converter pass there. |
| Windows | The code is checked for Windows without a warning. |
| GitHub | Not run. The license check stops it, see question 2. |

## Numbers

| Work | Limit for slow computers | This Mac |
| --- | --- | --- |
| A photo with 12 megapixels, HEIC to JPG | 1.5 seconds | 0.26 s, the first one 0.6 s |
| 20 such photos | 30 seconds | 1.1 s |
| 3 pages of a PDF to PNG | 1 second for each | 0.4 s for all |
| One hour of sound, WAV to M4A | 90 seconds, for MP3 | 35 s |
| 223 MB of video, MOV to MP4, content fits | 5 seconds for 200 MB | 0.34 s |
| One minute in 1080p to MP4, new encoding | 60 seconds | 9 s |
| One minute in 1080p to WEBM | Not known in the plan | 6 s |
| 500 files are listed | 1 second | 0.17 s |
| Stop holds the running file | 200 ms | 38 ms |

This Mac is not a slow computer, so these numbers do not prove the limits.

| Subject | Value | Round 10 |
| --- | --- | --- |
| Opening, page asleep, 100 times | 95 of 100 within 44 ms, slowest 58 ms | 95 of 100 within 44 ms, slowest 54 ms |
| Opening, page awake, 100 times | 95 of 100 within 46 ms, slowest 56 ms | 95 of 100 within 47 ms, slowest 66 ms |
| Changing the app, 100 times | Median 51 ms, slowest 64 ms | Median 52 ms, slowest 66 ms |
| Keyboard back in the old program, 20 times | Median 16 ms, slowest 24 ms | Median 13 ms, slowest 32 ms |
| Memory, never opened | 83 MB | 80 MB |
| Memory, open, 12 long answers with 240 formulas | 329 MB | 327 MB |
| Memory, closed again for 80 seconds | 114 MB, the limit is 120 | 111 MB |
| Size of the program file | 12,313,264 bytes | 12,015,248 bytes |
| Size of the whole program | 58 MB, because its parts are built for both kinds of chips | 12 MB |

## Boards

I measured 28 states of 11 boards against the program. All positions, sizes, colors and texts agree within one point. The preview draws no glass, so the backgrounds differ.

![Adding files and choosing a type](round-11-boards-1.png)

![Converting and results](round-11-boards-2.png)

![Prompts, problems and settings](round-11-boards-3.png)

**One difference is left.** FilmConv step 20 shortens “titration-curve (1).png”, although the name just fits. The program shows it in full.

**Two boards contradict each other.** ConvTexts shows the box “DWG files can’t be converted” in gray, FilmConv step 4 in red. I took FilmConv.

**Movements:** I compared the parts, delays, lengths, curves and end values of all twelve films of AnimConv with the running page. They agree. I did not record them frame by frame.

## Failures

All of them are repaired.

1. **A half loaded JPG, PNG, HEIC, WAV or MP4 was converted as if it were whole.** It now turns red with “Damaged”.
2. **Recordings with 8 or 96 kHz failed** for OGG and M4A.
3. **A name with 255 letters was not saved,** because “.webp” is longer than “.png”. The name now gives way.
4. **Two files that finished at the same moment** could end the work twice.
5. **Three services of macOS were missing in the closed process,** so HEIC and AAC failed.
6. **The file that could not be saved was out of view** if other files were still running.
7. **Sizes and long names differed from the boards:** “21 MB” instead of “21.4 MB”, and a gap behind “…”.
8. **FFmpeg carried the path of my build folder.** The build now stops if a part names a folder of the computer.
9. **Several files said “Not saved” at once** if the folder disappeared while they ran side by side. The plan allows this only for one.
10. **Six movements differed from AnimConv,** for example the type menu, which came from below instead of above.
11. **The panel told about results that you had already seen.**
12. **A hidden note stayed in two kinds of results:** in the cover of a song and in the pictures of old camera videos. Both were only copied. They are now drawn anew.
13. **In my tests:** One accepted two different endings of a full disk and is strict now. Another looked too early. One could not make its sample video, because I overloaded the video encoder of macOS with a trial at the same time.
14. **No Intel Mac could make a video in H.264.** FFmpeg offers constant quality in the encoder of macOS only on Apple chips. The same fault hit every Mac with videos that are wider than 4,096 pixels, because they do not fit the video chip. Such videos now get a number of bits that suits their size, their pace and their source.
15. **The closed program worked for seconds after the Mac woke up.** macOS reports every step of the brightness as a change of the displays, about 200 times after waking, and each time the program prepared its page anew. The right-click panel closed as well. The program now reacts only if the number, place, bar or scale of the displays has changed. This fault is older than this round.

## Changed tests

| Test | Old | New | Reason |
| --- | --- | --- | --- |
| The file that could not be saved is in view (CR32) | It waits 5 seconds until pictures with 36 megapixels are finished | It waits 20 seconds, like its line before for the same pictures | No requirement names 5 seconds for such pictures, and a slow computer needs more |
| Both tests with a full disk (CR29, CR32) | The clean-up after them demands that macOS ejects the small disk at once | It asks until macOS lets go of the disk, for at most 20 seconds | On GitHub, macOS still examined the disk, and the clean-up failed although the program had done everything right. What the tests demand from the program is unchanged. |
| The sample videos of the tests | They need a video chip | They are also made without one | The computers of GitHub have none |
| Each app shows at most three details (A56) | It gives File Converter invented results, opens it, and expects them to leave | It tests the same with Juno. A new test does it with real results of File Converter. | The real File Converter now replaces invented details with its own |

## Decisions of mine

- **More than 500 files at once** are refused as a whole, and not cut off at 500.
- **A PDF with several pages** has one row among the results, with the name of its folder.
- **A picture in a PDF** gets a page of at most 11 inches.
- **HEIC results** use the highest quality of macOS, as the plan says. They can be larger than the source.
- **Sound above 48 kHz** becomes 48 kHz in M4A, AAC and OGG, because these types hold no more.
- **Old camera videos in AVI** get a new encoding in MKV too, although the plan says that MKV is only copied. Otherwise their hidden notes would stay.
- **A video without sound** says “Not supported” if a sound type is chosen.
- **Some damage cannot be noticed:** WAV and BMP hold no checksum, and a few wrong bytes in a video or JPG only change its picture. Such files are converted as they are.

## Not tested

- **The first result in Downloads.** macOS will probably ask you once whether the program may use this folder. This question can hold a sentence of ours. My tests used folders of their own.
- **Files from a real action camera or drone.** I had only made ones.
- **The converter for Intel chips in its closed process.** Its parts work here with the translator of Apple, but the closed process locks this translator out. GitHub has an Intel Mac and can test it after question 2.
- **Video with AV1.** Its reader needs another tool for building. Such a file says “Not supported”.
- **The internet of all other programs** during the tests, because that needs the administrator rights of the test program. I recorded the connections of File Converter itself, and there were none.
- **Eight hours of random use,** and all limits on slow computers.

## Before the first publication

The installer must contain the license texts of FFmpeg and PDFium. No board shows a place for them in the program.

## Questions

1. **MP3 as a result needs LAME,** which is under the LGPL. Your rule allows the LGPL only for FFmpeg and libheif. May I use LAME in the same way? I recommend yes, because MP3 is the most common sound type.
2. **PDFium contains five small parts whose licenses are not on your list:** FreeType, libjpeg-turbo (IJG), HarfBuzz (Old MIT), Anti-Grain Geometry 2.3, and LLVM libc (Apache 2.0 with an exception). All are free for every use and only want to be named. May I allow them for PDFium only? I recommend yes. Without them there is no PDFium.
3. **libvorbis 1.3.7, its newest version, has two known security holes** (CVE-2026-137078 and CVE-2026-137079). Both are in the part that plays files. Our program contains only the part that writes OGG, and I checked that the faulty code is not in it. The check for holes stays red until a new version appears, or until you accept this. Which do you want?
4. **A copied video keeps what lies inside its pictures.** Some programs and a few drones write notes there. I can remove them, but this also removes captions of the same kind, which the plan wants to keep. Shall I? I recommend yes, because a place could stand there.
5. **HEIC on Windows needs libde265,** also under the LGPL. May I use it when Windows follows?
