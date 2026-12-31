# Round 4: test round of the master app

**This round is not finished.** I could do only the part that is possible in one night on one Mac. Round 4 also asks for the other computers, for eight hours of random use without a break, and for your own list of things to try. Its first tests found five new faults, and all of them are repaired on the branch `round-3`. This report stands on the same branch, because round 4 builds nothing.

## Done on this Mac

| Subject | Result |
| --- | --- |
| Every test after the last repair | See the reports of rounds 3 and 7 |
| Random use without a break | 32 minutes with 10,534 actions and no crash. The slowest answer needed 0.4 seconds. The closed program held 128 MB, and the limit is 120. |
| Full disk, and a folder that nobody may change | The program starts and works, and what was saved before stays |
| Forced end at twelve different moments of use | No saved file is damaged |
| A download that breaks off, a wrong signature, an older version | Nothing is installed, and the file is deleted |
| A clock that stood in the future | The daily check goes on, and no rows are cleared |
| Two hundred quick clicks and keys on every button | The program stays usable |
| Emoji, Arabic, Chinese and 255 characters in names | The panel shows them and keeps its size |
| Damaged and hostile saved files | The last good copy is used |

## Still missing

- **Eight hours of random use:** The longest run is given above. The earlier runs ended because they found the growing memory. The last one was planned for 45 minutes, but the lid of the Mac was closed after 38, and the Mac slept. Right after waking, the program held 228 MB. I have not looked into that yet, and sleeping and waking is a test of this round.
- **Other computers:** The three slow computers, a Mac with Intel, Windows, and two displays with different scaling.
- **By hand:** The real installer, a real login, VoiceOver, sleep and waking, a display that is unplugged, a program in full screen, a video call, and a folder in iCloud Drive.
- **Internet with a login page:** It was not tried.

## Failures

They stand in the report of round 3 under “Found by the first tests of round 4”.

## Questions

1. **When does round 4 count as finished?** I recommend that you agree to the master app on this Mac now, and that the missing computers follow in one test round before anyone else gets the program.
