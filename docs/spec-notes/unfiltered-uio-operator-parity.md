# Unfiltered UIO Compatibility 0.2.0 — operator parity

Base: upstream v0.10.2 5a3073b295de50c9d388046b5c1c910f7065e4be; parent Unfiltered 0.1.0 5b65c9fd22442187f6437f98d2b6eca138c59fbd. No main merge or version bump. Scope only fnv-ui and synthetic tests.

[documented] GECK Wiki UIO Extra XML Operators, rev 39959 (https://geckwiki.com/index.php?title=UIO_Extra_XML_Operators&oldid=39959), defines all 17 tags. UIO 2.30 Nexus page (https://www.nexusmods.com/newvegas/mods/57174?tab=logs) identifies rand as introduced in 2.25 ("New XML operator type: <rand>"). GECK rand contract: integer 0 <= x < p. This is XML rand, not NVSE script Rand. Degree input for sin/cos/tan, degree output for asin/acos/atan; argument-based unary math except accumulated pow; signed arithmetic shr; bt tests a bit index. See 0.1.0 specification.

[documented: v0.10.2 repository's original-game measurements] uio-four-operators.md, ui-neg-operator.md, ui-bit-test-operator.md and mcm-rgb-integer-consumers.md record UIO 230 observations on 2026-11-24. Not newly reproduced here. Per-operator audit:
- sqrt, tan, asin, acos, atan, recipr, lor: public normal-domain contracts implemented in 0.1.0; original-game captures still needed.
- pow: normal results measured; native NaN/Inf on invalid/overflow differs from deliberate finite_extra zero policy. Preserve safety, do not claim parity.
- sin, cos: 30/60 degree cases measured. Large angles and native precision unknown.
- log: documented natural logarithm; actual log tag not measured; ln is confirmed ignored, do not alias it.
- land, shl, shr: measured signed values, fractional nearest rounding for land/shl, shl 32 -> zero. Tie direction, negative counts, shr >=32, width overflow, fractional shr and coercion remain open.
- bt: measured set/clear and negative index -> zero. Signed accumulators, fractional input, width, and coercion not established. Keep bounded 0..2^53 existing behavior.
- neg: measured argument replacement, case-insensitive; nonfinite behavior unmeasured.
- rand: public integer interval only, no native redraw timing/distribution/invalid/fractional range captures. Current deterministic policy retained; not native random parity.

[documented: 0.1.0 source review] rand uses only h >> 33 (31 bits), so for integer bound > 2^31, upper results are unreachable. Degree trig converts huge angles directly to radians, losing phase precision; tan already detects exact singularities via degree remainder but evaluates unreduced angle. Mathematical periodicity is implied by documented degree trig; no native large-angle precision claim.

[design] Keep legacy rand results for all existing positive integer bounds <= 2^31 (and existing positive fraction flooring). For wider finite positive bounds, cap effective integer bound at 2^53 (all output integers exactly representable in f64), mix existing deterministic tile/index hash using a standard SplitMix64 finalizer (public mathematical algorithm, independently expressed), integer modulo that bound, then convert to f64. Nonfinite, zero and negative bounds return zero, an explicit safety choice for undefined inputs. This is deterministic and not cryptographic or a promise of unbiased distribution; no redraw scheduling change. No new dependency. Distinct trait expressions sharing tile/index remain a known limitation. Native range widths and redraw lifetime need separate measurements. Documented contract motivates widening reachable support; this is not an observed original-engine RNG implementation.

[design] Reduce finite sin/cos arguments modulo 360 degrees and tan modulo 180 degrees before converting to radians, using signed remainder to preserve small negative arguments and avoid avoidable precision loss. Preserve exact tangent pole zero and finite_extra policy. No changes to global f64 trait representation, bitwise conversion, neg, pow or unknown-tag handling. No reference goldens/tolerances changed.

[design] Synthetic tests: all 17 tags, retained ordinary behavior, exact measured-domain RGB/bit controls, numerical periodicity with large integer-degree offsets, wide rand range plus old narrow range mapping, repeat stability, invalid inputs. Existing 0.1.0 tests unchanged. Run cargo test -p fnv-ui --locked (debug and release if available) and CI at exact source identity; source review or a mathematical model is not a Rust test result.

[hypothesis] Native parity probes to be performed in user's legal isolated original FNV + xNVSE + UIO 230: fractional/halfway/negative integer operands and shifts, bit indices 31/32/53/54, log vs ln, each missing operator's normal and invalid domains, pow overflow, trig periodicity and precision, rand range/frequency under repeated reads, unrelated updates, argument changes and menu reconstruction. Capture public GetUIFloat observations from synthetic XML only; no DLL internals, no writes into installed game, no proprietary assets in repo.


## Validation record (2026-12-28)

[documented: local process] The execution container has neither cargo nor rustc; git ls-remote failed DNS resolution for github.com. No Rust build or native game run was performed there.

[documented: independent arithmetic model, not compiled Rust] A Python model of the deterministic integer mapping compared 64 tile indices x 8 operator positions x 6 narrow bounds (3072 comparisons); all matched the prior mapping. For each of bounds 2^40, 2^53 and 1e100 (effective cap 2^53), all 127 sampled results were integral and in range, with samples exceeding the old 31-bit ceiling (381 samples total). Seven invalid/subunit cases returned zero. Four signed large-angle cases were evaluated with degree reduction; at 360000000000030 degrees direct Python sin(radians(angle)) was 0.5002388841385247 while reduced input gave 0.49999999999999994, matching 0.5 within floating precision. RGB OR control 16711680 | 32768 | 64 = 16744512. These checks do not execute the Rust parser, tree, scheduler or compiler.

[documented: GitHub CI] Workflow .github/workflows/unfiltered-uio-check.yml was committed at 45d59edc737f76d40174d44a9797e48b6db35ecd. Run https://github.com/EndZerg/NVForever/actions/runs/52268895674 started with separate baseline (5b65c9fd22442187f6437f98d2b6eca138c59fbd) and candidate (45d59edc737f76d40174d44a9797e48b6db35ecd) checkout jobs. Both checkout steps succeeded; candidate cargo test was in progress at inspection. No passing Rust result claimed. This documentation-only validation record uses skip ci to avoid rerunning the same source; exact tested source identities remain those above.


### Completed exact-source CI

[documented: GitHub Actions run 52268895674, 2026-12-28] Both jobs completed successfully. Logs record Rust/Cargo 1.101.0, exact revision and workspace version 0.10.2. Baseline job 161640667391 (5b65c9fd22442187f6437f98d2b6eca138c59fbd): 204 unit tests passed, zero failed, one ignored, plus three integration tests passed. All six 0.1.0 additions passed. Candidate job 161640667854 (45d59edc737f76d40174d44a9797e48b6db35ecd): 209 unit tests passed, zero failed, one ignored, plus three integration tests passed; all five 0.2.0 additions and six 0.1.0 additions passed. Zero filtered tests in both suites. Debug-profile cargo test -p fnv-ui --locked only; no release, whole-engine, Windows, installed-mod, original-game, or rendered acceptance claimed.

Logs: https://github.com/EndZerg/NVForever/actions/runs/52268895674/job/161640667391 and https://github.com/EndZerg/NVForever/actions/runs/52268895674/job/161640667854. The subsequent notes-only commits do not change test or runtime source.
