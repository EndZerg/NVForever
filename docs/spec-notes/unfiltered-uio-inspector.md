# Unfiltered UIO Compatibility 0.6.0 — UIO Inspector

Base v0.10.2 5a3073b295de50c9d388046b5c1c910f7065e4be; parent 0.5.0 82527e36425199ea60da325aa7f0323552cf2041. No engine version bump or main merge.

[documented] Supplied UIO 2.30 archive's settings.ini documents [General] bDebugMode=0 and debug logs under Fallout New Vegas/uio_debug. Public UIO description https://www.nexusmods.com/newvegas/mods/57174; public operator descriptions https://geckwiki.com/index.php?title=UIO_Extra_XML_Operators. No original DLL, decompilation, proprietary assets or third-party implementation used.

[design] Inspector extends fnvtool ui with an inspector subcommand, optional menu selection, repeat count bounded 1..10, explicit debug switch and JSON stdout export (existing CLI output mechanism). Reports registration decisions including source list/line, condition, resolved include and target; potential overlapping enabled destinations (not proven overwritten traits); duplicate sibling names, observed XML trait replacement events in debug mode, parsed live expression operator counts (nested arguments included), parser/loader warnings, font/zoom metadata (not rendered pixels), cache statistics. Scan loaded menu trees only; not exhaustive dormant template/file census. No full XML or text contents exported. Use existing active-plugin resolution; distinguish inferred vs explicitly supplied plugin set. Existing ui command schema remains unchanged except correcting read count to not double count retained active duplicate decisions. 

[design] bDebugMode=1 (also true) in [General] enables bounded in-memory XML overwrite events, max 512 with dropped count. It is not a recreation of original uio_debug file layout. Debug events record tile path and trait only, not values; recorded replacements may be intentional. Ordinary diagnostics remain available without debug. Game startup and menu lifetime already forward UIO diagnostics; add debug summaries to their existing output. No automatic arbitrary file writes. Explicit JSON export by shell redirection; user chooses output path. Cache counters track hits, misses, invalidations, bypass, evictions, oversize and retained bytes/documents. Snapshot reports describe inspector's own mounted source, not a running game. Existing code-mod sanitized source boundary unchanged.

[hypothesis] Original debug file contents/format, exact runtime behavior of bDebugMode, font parity and native conflicts require isolated reference observations. No compatibility guarantee from inspector alone. Test synthetic input, deterministic reports and actual CLI path; retain core/game/renderer checks.


## Usage

From a built 0.6.0 candidate, example (paths are placeholders):
```powershell
fnvtool ui inspector --data "D:\Fallout New Vegas\Data" --overlay "D:\MO2\mods\Vanilla UI Plus" --plugin "FalloutNV.esm" --plugin "Vanilla UI Plus.esp" --menu "menus/main/hud_main_menu.xml" --repeat 3 --debug > uio-report.json
```
Specify the real complete active plugin list, and overlays in their actual winning order (later wins); omitting --plugin infers plugin presence from files, not MO2 enablement. Omit --menu for discovered menu scan. --repeat defaults to 1, maximum 10. JSON goes to stdout; redirection is explicit. No automatic report directory or original DLL debug file reproduction. CLI --debug takes effect after initial globals loading; the settings-based flag is read earlier by configure_uio. The inspector's cache is enabled after initial globals load and excludes that initial work. Font metadata is not evidence that the game renderer was run. Raw warnings can contain mod-authored identifiers; review before sharing externally.

## Validation record (2026-12-28)

[documented: previous CI] 0.3.0 run 52270099629 and 0.4.0 run 52270918685 core passed 212 and 216 tests respectively. 0.5.0 final run 52272178911 core passed 221 tests; game-source job 161651634449 passed 22 integration tests including mounted cache reload/exclusion (2203 filtered). Initial 0.5.0 integration command failure was fixed in subsequent run 52272000830. Intermediate runs 52272117097 and 52272155956 core/game-source also passed. All seven historical renderer jobs from these runs remained in progress at inspection; no final renderer result inferred.

[documented: exact 0.6.0 core CI] Tested source 01c795191a31ed7e382f880d32dd201bc51f0cec, run https://github.com/EndZerg/NVForever/actions/runs/52274360765, core job 161658843522: 220 unit + 3 integration tests passed; zero failed; one ignored existing benchmark; both new core debug and cache-stat tests passed. Repeated workload (not counted twice) 99 hits/100 requests, 347757 accounted bytes, cached 21819 us, uncached 232124 us, synthetic sample only. Game-source, inspector and renderer jobs still in progress at inspection. No Windows/game execution or native UIO reference measurements.
