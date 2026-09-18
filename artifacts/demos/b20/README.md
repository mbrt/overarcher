# GlassDB semantic report review

Open [index.html](index.html) for the comparison and review steps, then choose the
native or simulation report. These are full, measured GlassDB snapshots; the
diagram, coverage panel, and source evidence use the actual product renderer.
The static HTML files unpack their embedded report locally in a modern browser.

Feedback requested: **Accept B20**, or name the behavior to change. The feature is
on `backlog/b20-glassdb-semantic`, implementation worktree `/tmp/overarcher-b20`.
The user has already approved the architecture, non-test workspace scope,
GlassDB build/macro execution, and the pinned backend patch. This final review
concerns the implemented behavior.

The extraction code is recorded at
`4fe7f5f7413ac650c4ce618012eea752d0d2d2ac`, including the approved backend patch
and corrections from independent review. The final reviewed
candidate and outcome are recorded in
[the B20 task](../../../docs/tasks/b20.md). Human acceptance is pending.

## Prepared reports

| Profile | Targets | Observations | Unresolved | Coverage gaps |
| --- | ---: | ---: | ---: | ---: |
| Native, all features | 16 | 94,463 | 0 | 0 |
| Simulation | 11 | 96,304 | 0 | 0 |

GlassDB revision: `774925b434000f84a1d91512ff4b8fbc2dd35a0d`.
Backend: rust-analyzer `0.0.352`, patch `local-derived-bodies`.
The [results record](../../../docs/research/glassdb-semantic-results.json)
contains exact report/source hashes, configurations, resolution counts, timings,
and target counts. Both raw JSON reports are preserved as `native.json.gz` and
`sim.json.gz`; their original extraction logs are adjacent `.stderr` files.

To verify the preserved coverage and scope without starting rust-analyzer:

```sh
python3 /home/mbrt/priv/overarcher/artifacts/demos/b20/verify.py
```

This validates target IDs, endpoint integrity, zero gaps/unresolved uses, test
exclusions, and native/simulation runtime separation. The source-case audit is
[preserved separately](../../../docs/research/glassdb-semantic-cases.json).

## Prepared local server

This serves the saved snapshot using the candidate's actual HTML and local
source-navigation server. It avoids a new compiler analysis. It needs Python 3,
Cargo, and the candidate worktree; its small helper does not depend on
rust-analyzer. On this checkout its locked dependencies are already cached.

```sh
python3 /home/mbrt/priv/overarcher/artifacts/demos/b20/run.py \
  --implementation /tmp/overarcher-b20 \
  --project /home/mbrt/priv/glassdb-rs --profile native --serve
```

Open the printed local URL and keep the command running. Ctrl+C stops it.
Use `--profile sim` for the simulation report. Select Zed or VS Code before
clicking a source location. Source links describe the recorded revision; a
later source edit can move the recorded lines. No editor is launched merely
by starting or opening a report.

The helper reconstructs the snapshot from JSON, verifies an exact JSON value
round trip, and imports the implementation's `model.rs`, `html.rs`, and
`serve.rs` directly. Its code, lockfile, and runner are preserved here. Build
caches and decompressed scratch reports go under `/tmp`. This is demo tooling,
not a new supported product snapshot-import API.

## Regenerate the static pages

For an ordinary uncompressed HTML report from prepared JSON:

```sh
python3 artifacts/demos/b20/run.py --implementation /tmp/overarcher-b20 \
  --project /home/mbrt/priv/glassdb-rs --profile native \
  --output /tmp/overarcher-b20-native.html
python3 artifacts/demos/b20/pack.py /tmp/overarcher-b20-native.html \
  artifacts/demos/b20/native.html --title 'GlassDB native semantic report'
```

Repeat with `--profile sim`, a different scratch output, and `sim.html`.
`pack.py` only gzip-packs the actual rendered document; it does not filter or
rewrite its snapshot, coverage, or UI. The landing-page introduction is kept
separate and is not overwritten by regeneration.

To refresh the underlying analysis, use the exact commands in
[the results guide](../../../docs/research/glassdb-semantic-results.md), then
gzip each full JSON output with a zero timestamp and rerun the helper.
Do not replace these accepted/reviewed records silently with a different source
revision. Native and simulation profiles are separate programs; counts are not
directly comparable to the old syntax report that included tests and mixed cfgs.

## Verification

All 33 Rust checks passed, including six semantic regressions. The extended
shadowing regression and new ordering unit test passed after the last guard
correction; the other checks cover unchanged product code. They cover distinct
generated methods, path kinds, implicit language
and formatting calls, tuple-pattern fields, mutable/immutable dereferencing,
anonymous-constant identities, and partial output for unsupported lexical macros,
including ambiguous generated bindings from separate derives at one input span.
The derived-body test proves the concrete generated call to a handwritten field
method, and ordinary deep AST nesting no longer consumes the macro-expansion
limit. Other checks cover retained unresolved uses,
build/proc-macro permission on every invocation, Cargo root isolation,
configuration, source navigation, and existing views. The route comparison and
saved-view codec and projection-conformance checks also passed. Desktop native
and simulation reports and the mobile native report passed
`check_browser.cjs`: exact embedded data, search/focus/context navigation, real
source evidence, the audited generated-body use, and filtering. Existing static
and served source-navigation browser suites also passed with substitute editors.
The independent-review evidence is recorded in the linked task before this demo
is presented for acceptance.

The final full runs produced byte-identical report data, and the renderer code
is unchanged. The verified gzip snapshots, packed HTML, and full browser evidence
are therefore preserved. The updated landing page was checked separately at
1280px and 390px.

The browser check reads expected counts from the adjacent gzip snapshots and
also checks the landing-page totals. To rerun it with an installed Playwright
module and Chrome:

```sh
PLAYWRIGHT_MODULE=/path/to/playwright CHROME_PATH=/path/to/chrome \
  node artifacts/demos/b20/check_browser.cjs
```

Use `--landing-only` to check just the landing page when the report data and
renderer remain unchanged.

Complete means no recorded extraction gap or unresolved use in the selected
configuration. It excludes inactive code, test code, the separate fuzz workspace,
and dependency bodies. Trait dispatch remains a semantic endpoint rather than
a proven runtime implementation. JSON identity and format are provisional.
Unsupported lexical macro shadowing makes a report partial and omits the
substituted expansion; it does not repair dependent type inference. Neither
GlassDB profile encountered this limitation.
