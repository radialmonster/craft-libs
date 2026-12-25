# storytold/craft-libs#8223: IQ250 violet cast

Branch claude/8223-iq250, head 521c0dc59d, base 2e304ab04 (PR branch fix/iiq; fast-forward, no main merge).

## Which matrix the PR uses per back

The PR takes 0x226 if each row sums to 0.95-1.05, else 0x106, normalises rows, and builds a forward matrix (balanced RGB, assumed linear sRGB primaries, to XYZ D50). It published the plain inverse of that forward matrix as ColorMatrix1.
- IQ250 (tester) and IQ150 (CC0 raw.pixls.us 4435, downloaded and read): identical tags, 0x226 = 1.95 -0.95 0 / -0.25 1.75 -0.5 / 0 -0.95 1.95, 0x106 = 1.28 -0.28 0 / -0.05 1.18 -0.13 / 0 -0.25 1.25. The PR uses 0x226 for both.
- P21+ (tester): uses its fitted 0x226.

## Root cause

Both IIQ matrices act on white-balanced values; rows summing to 1 is exactly what keeps a balanced neutral neutral. A ColorMatrix, though, maps XYZ to the camera's own (unbalanced) values, and the develop code finds the as-shot white by pushing 1/multipliers through its inverse. So the as-shot white was M applied to unbalanced camera values, which lands off the Planckian locus by however far the multipliers are from 1. Fed through the same code (craft-develop as_shot_white_of + cct):
- tester IQ250, WB 1.8205/1/2.5653: 5211 K, tint +278.8 (reproduces the report exactly)
- CC0 IQ150 4435, WB 2.6/1/1.35: 7362 K, tint +260 (this "verified" file had the same fault)
- tester P21+, WB 2.48/1/1.31: 6602 K, tint +166 (also out of the +-150 range, only less so)
A host that clamps tint to +-150 then renders with a white that is far greener than the file's own balance on the IQ250, hence the violet cast, and the sliders map through the same wrong matrix, hence no setting fixes it. The deeper cause is not the IQ250's matrix choice: with only a balanced-space matrix and multipliers, the file carries no information that places its white on a Kelvin scale.

General rule: a matrix whose rows each sum to 1 acts on balanced values and cannot locate the white; only a matrix on the camera's own values can. Every IIQ matrix the PR accepts passes that row-sum filter, so none can. No model-name check.

## What changed

- iiq.rs: ColorMatrix1 = diag(1/multipliers) x inverse(forward), i.e. stated for unbalanced camera values at the as-shot balance. The forward matrix is unchanged. The as-shot white is then the D50 reference: 4998 K, tint +9.5 in craft-develop's scale, for all three backs above.
- lib.rs: new RawNotices::assumed_white, set when this is done, so a host can say the as-shot temperature is assumed and temperatures are relative. dng.rs literal updated (false).
- docs/iiq.md: paragraph with the numbers.
- Render at the as-shot balance is unchanged: camera-to-Rec.2020 (matrix x multipliers) before vs after differs by at most 9e-16 for IQ250, IQ150 4435 and P21+ inputs (scratch comparison, not committed).
- Files whose matrices fail the row-sum filter keep the default (no matrix, host fallback) and no notice.

## Tests

- New iiq::tests::balanced_matrix_places_the_as_shot_white_at_its_reference_white, built from the tester's 0x106, 0x226 and 0x107: the white from the camera matrix and 1/multipliers must equal the forward matrix's reference white, and the notice must be set; plus a no-matrix case without a notice. Reverted the scaling and ran it: fails with white xy (0.3557, 0.6420) vs (0.3457, 0.3585); the 5211 K / +279 point.
- rawc_geometry_split_black_and_calibration_survive_probe: its assertion that ColorMatrix inverts ForwardMatrix encoded the old contract; changed to the new relation (camera matrix x forward x multipliers = identity). It also fails on the reverted code.

## Checks run

cargo fmt --check -p craft-raw; cargo clippy -p craft-raw --all-targets -D warnings; cargo test -p craft-raw --lib and --tests (620 + 65 + 1 pass, RUST_TEST_THREADS=2); cargo test -p craft-develop --lib sensor::color (9 pass); cargo check -p craft-raw --target wasm32-unknown-unknown (pass).
Not run: full workspace clippy/test, xtask ci, any render in LightCraft, any IQ250 or P21+ file (not available).

## Follow-ups

- Whether the IQ150/IQ250 0x226 (no red-blue terms, 0.05 steps) is a fitted characterisation or a generic saturation matrix is not settled; hue accuracy for these backs should be measured against the 4435 preview. crates/raw/src/iiq.rs color().
- LightCraft should show RawNotices::assumed_white (and its own As Shot readout) once this lands; host change, not here.
- RawNotices is not carried in RawInfo, so a header-only probe cannot see the flag. crates/raw/src/lib.rs RawInfo.

## Reply to the tester

Thanks, the tag values were enough to reproduce it exactly. Both IIQ matrices work on already white-balanced colour, but the decoder handed them on as if they worked on the camera's raw colour. The as-shot white was then computed from the wrong kind of numbers and fell far off the normal range, which is where the 5211 K / +279 and the violet cast came from. Your P21+ had the same fault in a milder form (about tint +166), and so does the public IQ150 sample, which uses the same matrices as your IQ250.

The decoder now describes the matrix in the camera's own terms. A file opens at its recorded white balance as a neutral, around 5000 K with a small tint, and it is flagged as having no calibrated colour temperature, so the Kelvin number is relative rather than measured. At the as-shot setting the colours come out the same as before for files that already looked right.

Not verified: I could not run an IQ250 or P21+ file, only the public IQ150 and your numbers. Whether the IQ250's own matrix gives accurate hues, and how LightCraft shows the new flag, still need a real file and the app to check.
