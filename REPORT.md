# #8223 IIQ: clipped samples after calibration

Branch claude/8223-clip, head 8d6a1e13e7, base 521c0dc59 (fix/iiq, fast-forward, no main merge).

## Claim checked on real files

No P21+ file exists among the CC0 IIQ files on raw.pixls.us, so the tester's numbers could not be reproduced directly. 21 IIQ files were downloaded and decoded with an instrumented copy of the decoder. Several show the same problem. Samples at white in the file finish below the reported white:

- 8009 (P40+, four readouts, white 65532): 606 blue samples, all at odd rows and odd columns, are clipped at 65532. The quadrant curve (gain 1.025) raises them to 67172. The red and blue spatial grid (0x40b) then brings them to between 65265 and 65531 (median 65465). The spatial gain step moves them.
- 6398 (P45, two readouts, white 65025): 9238 clipped samples. Black trims take them to 64982-65019. On the left, the result stays there. On the right, the two-tap gain (+0.7%) pushes them above white.
- 7536 (P45+, white 65025): 7 clipped samples on the left. Trims take them to 64975. The right-side gain on this back is -3.3%, so a clipped sample there would land near 63400.
- 6392 (IQ180): trims put clipped samples at 65531-65533, but quadrant gains above one end them at 65535. 4220, 4367, 4369 and 7521 have no trims at their clipped sites, so their clipped samples stay at white. The rest have no clipped areas.

The decoder reports white 65532 for formats 3 and 6, 65025 for format 5, and 65535 otherwise. Calibration does not change it. The tester's 65212 and 65290 match two-tap gains of about 0.9950 and 0.9963 above black 1024 (0x419 applies gain by row parity). Without the file this is consistent with the claim, not proven.

## Root cause

calibration::apply and the trim-only path in iiq::correct applied trims and gains to every sample, including samples that were already at white. With a positive trim, or a gain below one from a two-tap, curve or grid step, a clipped sample ended up just under white.

## Hold at white vs lower white

In storytold/lightcraft, crates/raw normalizes with (v - black) / (white - black) using one white per sample plane. Highlight reconstruction treats samples at white as clipped. lift_clipped_samples runs only for DNG and CFA TIFF, and it skips plateaus within 3% of white. A sample at 65212 is therefore read as real light. RawImage::white has one entry per sample plane, not per CFA colour, so the crate cannot report a white per channel. Even with per-channel white, the grids vary across the frame, so no single value fits. A lower white would also mark unsaturated calibrated samples as clipped. For these reasons the fix holds saturated samples at white. No other decoder in this crate applies per-pixel calibration gains, and DNG gain maps are applied downstream, so there was no precedent to follow.

## What changed

- calibration::settle(raw, white, calibrated): it returns white when the raw sample is at or above white, and the rounded calibrated value otherwise. It is used in the two-tap path, the four-readout path and the trim-only path. apply and correct now take (black, white).
- docs/iiq.md: one paragraph with the measurements.

## Tests

- iiq::calibration::tests::samples_clipped_in_the_file_stay_clipped_after_quadrant_and_grid_gains: curve above one, then a grid below one.
- iiq::tests::samples_clipped_in_the_file_stay_clipped_after_trims_and_a_two_tap_gain: full decode with trims and a 0.95 right-side gain, plus the trims-only path.

Both tests compare unsaturated samples with a run that has no clipped samples, and require them to be equal. With settle reverted to return the calibrated value, both tests fail. They pass with the fix.

On the real files after the fix, every clipped sample is exactly at white: 8009 65532, 6398 65025, 7536 65025, 6392 65532, 4220 65025. The highest unsaturated values are unchanged (8009 65535, 6398 65098, 7536 64466, 2764 65535).

## Checks

Ran:
- cargo fmt --check -p craft-raw
- cargo clippy -p craft-raw --all-targets -- -D warnings
- cargo test -p craft-raw with RUST_TEST_THREADS=2: 622 lib, 65 integration and 1 doc test, all passing

Not run: workspace-wide clippy and tests (only craft-raw changed), and the wasm check.

## Follow-ups

- crates/raw/src/iiq/calibration.rs, two-tap and four-readout paths: an unsaturated sample whose gain above one takes it past white is clamped to 65535 and then counts as clipped. 6398 has unsaturated samples up to 65098 above white 65025, and 8009 and 2764 reach 65535. These samples are out of range already; reporting them correctly would need float data or more headroom.
- crates/raw/src/iiq.rs decode, white match: on 1291, 4366 and 4368 (format 3/6, white 65532) the largest raw value is 65408. It is unclear whether these backs clip at 65408. None of these files has a clipped area to show it.

## Reply to the tester

Thanks, you were right. Areas that were clipped in the file could end up just below the white level after the split-sensor correction. Black offsets and gains below one moved them there, so the highlight code treated them as real light. Public P40+ and P45 samples show the same thing. A sample that was clipped in the file now stays exactly at white after every correction step. Unclipped samples keep their corrected values, and the reported white is unchanged. Your P21+ file should now show 65532 in those areas. If it doesn't, please send us the file.
