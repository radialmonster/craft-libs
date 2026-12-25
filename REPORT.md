Review of radialmonster/craft-libs claude/8223-clip at 8d6a1e13e7 for storytold/craft-libs#8223
Delta weighed: 521c0dc59..8d6a1e13e (one commit: "raw: keep IIQ samples clipped in the file at white after calibration")

Verdict: CLEAN

What it does: calibration::settle holds any sample that was at or above the reported white in the file at white. This applies after black trims alone (iiq.rs correct fallback), the two-tap gain, and the quadrant curve plus spatial grid (calibration.rs apply). Other samples keep the old rounding and saturating cast. Behaviour is the same as before for samples below white.

Root cause: the decoder reports one white for the whole image, but trims and gains below one move the real clip point per region. A per-region white cannot be expressed in RawImage, so holding file-clipped samples at the stated white is the right layer. It also matches the consumer's convention: lightcraft crates/raw/src/saturation.rs raises stuck samples to the stated white. That lift (convert.rs:56) only runs for DNG and CfaTiff, so IIQ depends on the decoder for this. Highlight reconstruction treats samples at white as clipped, so it will now detect these samples.

Findings: none.

Nits
- iiq.rs:479 / iiq.rs:468-472: for format 5, the literal tail can hold linear 14-bit monitor values up to 65532, above white 65025. They are now forced to 65025 instead of calibrated. They were above white before calibration either way, so nothing changes downstream. This only affects the last six sites of a row, which are believed to be margin.
- In a region with gain below one, unclipped light now tops out near gain*white while clipped samples sit at white. That gap is expected: the clipped samples are meant to read as clipped.
- iiq/docs: the figures for 6398 and 8009 (65002; 65265 to 65531 on 606 samples) could not be checked without those files.
- The commit carries Co-Authored-By/Claude-Session trailers, as do the rest of the branch and many main commits. House rule 15 is about PR text, which I did not have.

Out-of-scope follow-ups: none found.

Checks run
- cargo fmt --check: clean.
- cargo clippy -p craft-raw --all-targets --all-features -D warnings: clean.
- RUST_TEST_THREADS=2 cargo test -p craft-raw --all-features: 626 + 77 + 1 passed, 0 failed.
- Fix reverted with the tests kept: both new tests fail (iiq.rs:817, calibration.rs:321). Only the correct() fallback reverted: the trims-only part fails (iiq.rs:824), so all three settle paths are covered. The tests assert relations (>= white, equal to the unclipped reference) and use no shared state.
- No CRLF, scratch files or unrelated changes in the delta. No other vendor names in the new prose.
- No IIQ decoder or cache version in craft-raw or the lightcraft caches (only ORF has one), so nothing needs bumping.

Not run
- Workspace-wide clippy/test (only craft-raw changed).
- wasm check: no wasm32 target is installed here.
- Real IIQ files from raw.pixls.us (not downloaded).
- PR #8223 description: not available to this session, so not compared with the diff.
