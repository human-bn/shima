# Eight hours of random use, and what they found

The program was used at random from 21:20 on December 31, 2026 to 5:20 on January 1, 2027, with invented data only, no key and no internet. This was the version that is in `main` since 18:15 on December 31. The repair is on the branch `round-11-memory`, which stands on top of `round-11-first-use`. Neither is merged.

## The night

| | Result |
| --- | --- |
| Actions | 133,939 |
| Crashes, standstills, connections to other computers | None |
| Memory of the closed program | 87 MB at the start, 113 after half an hour, 122 at 23:31, 157 at the end. **Your limit is 120 MB.** |
| Slowest answer | 537 ms. Five answers took more than 300 ms, all after 3:55. |
| Repaired itself | At each of the 48 later measurements, the page had started anew to save memory. This did not help, because the memory grew in the program itself and not in the page. |
| In the chats | “Stopped” 44 times and “Empty answer” 9 times, both caused by the played use |
| Interruption | Once, at 0:01, because the Mac was in use. The run went on by itself. |

![The memory of the night, for each part of the program](long-use-1.png)

## Why the memory grew

I repeated each kind of use several hundred times and counted what stayed behind.

| Cause | Share | Repair |
| --- | --- | --- |
| WebKit never releases two layers and their picture for each new row in Math, once the list is long enough to scroll. The same happens when the user goes from such a list to another app. Nothing in the program holds them any more. | About three quarters | Each row and the frame around the rows tell WebKit that they draw only inside their own edges. |
| macOS opens a connection with the first watcher of the mouse, closes it with the last one, and keeps a note of both for good. This happened at each opening and closing. | Less than one tenth | One watcher stays. It hears only of a pen that comes near a tablet, so it never wakes the closed program. |
| Small objects of macOS, such as those of its windows | The rest | None |

With the same mixed use as in the night, and about 11,000 actions between both measurements:

| | Before | After |
| --- | --- | --- |
| Growth in the program itself | 3.6 MB | 0.75 MB |
| For each action | 362 bytes | 71 bytes |

So a night like this one would add about 9 MB instead of more than 40. The closed program would then end close to 120 MB. This is a calculation, and only another long run can prove it. Normal use probably needs months for so many actions.

**What is left:** clearing a long list still loses about four layers each time.

## Why some answers were slow

This is most likely the list of the chats. The random use makes thousands of them. With 3,000 chats, the first opening of their list after a start took 563 ms, and every later one about 10 ms. With 1,000 chats, it took 13 ms. I changed nothing here.

## Nothing else changes

I compared nine views of Math with and without the repair, pixel by pixel. The only difference that comes from it is a fine line between some rows, by at most 6 of 255 steps of brightness, which nobody can see.

## Tests

| Kind | Result |
| --- | --- |
| New window tests | 3 of 3. Before the repair, all three failed, with 60 and 24 lost layers and 80 notes. |
| All window tests here | 272 of 278 in one run of the release version. Five need the keys that your open Shima holds. One stumbled over its own clean-up, which I have corrected, and then it passed three out of three times. |
| Closed program | At most 0.005 percent of a core during ten minutes |
| Rust and page tests | 214 of 214 in all parts, and 110 of 110 |
| macOS and Windows | The code is checked for both without a warning |
| GitHub | GitHub tests this very state, so its result stands in my message and not here. |

## Mistakes of mine

- **My first repair stopped only a third of the growth.** I had tried it with added and cleared rows, and not with a change of the app. The long recording showed it.
- **One recording was worthless.** It counted minutes, and it spent them waiting while the Mac was in use. The new one counts steps.

## Not tested

- **Another eight hours** with the repaired program. It needs your permission for a night.
- **Windows:** The layers belong to macOS. Whether the program of Windows grows is unknown.
