# Native STATUS visual milestone — 2026-12-29
Branch: feature/unfiltered-native-pipboy, NVForever 0.10.2 stable SP only.

Implemented first native layout pass in the existing hand-built page: five top navigation sections; left anatomy; live player name, level, XP; seven full English SPECIAL names; live HP/AP/RAD; derived carry weight, speed multiplier, DT/DR; all named reputation records, including neutral records, with actual reputation titles and paging; real calendar and location footer. Stock detail tabs, RAD, Effects and aid actions remain accessible. The existing native preview gates preserve XML/co-op/live/modal fallback.

Not 1:1 yet: reference PNG is not available in the repository; final independent amber Ranger art, precise visual geometry/typography/icons, fame/infamy visualization, needs bar/placement reconciliation, pointer/controller visual validation, screenshot comparison at wrist resolution and game tests remain outstanding. This milestone uses installed-game stock body textures as an explicitly temporary fallback, not an assertion that the approved art is implemented. No fictional gameplay values. Hardcore counters are shown raw only when enabled. No invented accuracy. CI on this commit is required before Windows build; real game testing remains separate.

Regression tests: bounded meters, faction paging and nonoverlapping panel geometry.
