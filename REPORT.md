Review of radialmonster/craft-libs claude/8223-iq250 (head 521c0dc59) for storytold/craft-libs#8223
Weighed: 2e304ab04..521c0dc59 ("raw: state the IIQ camera matrix at the as-shot balance").

Verdict: CLEAN

Findings: none.

What was checked
- Math: color_matrix becomes diag(1/wb) * inverse(forward). The XYZ to camera inverse applied to the camera
  neutral 1/wb then gives the forward matrix's white, D50. The forward matrix is unchanged.
- Real CC0 file (raw.pixls.us IQ150 CF006803.IIQ, sha1 534fce79...) through craft-develop's sensor::color:
  before: as-shot white xy (0.257, 0.487), 7362 K, tint +259.6
  after:  as-shot white xy (0.3457, 0.3585), 4998 K, tint +9.5 (D50 sits a little off the Planckian locus)
  camera_transform_of at the as-shot white is the same matrix and the same multipliers [2.6, 1, 1.35] both
  times, to about 1e-16. So the claim that the as-shot rendering is unchanged holds. Other whites now move from D50
  instead of an off-locus point: at 2850/0, multipliers [1.73, 1, 1.92] instead of [1, 1.50, 2.14].
- Consumers: lightcraft (main 376b661, pinned craft-libs ef61dfcc, which has no IIQ) reads matrices through
  craft_develop::sensor::color (as_shot_white_of, camera_transform_of, rebalance, neutral_white). They all take
  the scaled matrix consistently. DcpProfile::applied_to (crates/raw/src/dcp.rs:31) replaces the matrix, so a user profile
  is unaffected. The DNG writers carry color_matrix with the as-shot neutral from the same multipliers, so a
  round trip stays self-consistent.
- API: RawNotices is #[serde(default)], so old serialized notices still deserialize. All in-repo struct literals were
  updated. lightcraft builds no craft_raw::RawNotices literal (its bridge uses Default).
- No catalog, look or cache version clash. IIQ is not on craft-libs main or in lightcraft's pinned rev, so no stored
  edit depends on the old as-shot reading.

Nits
1. crates/raw/src/iiq.rs:388. assumed_white is set whenever a neutral-preserving matrix exists, even when 0x107 is
   missing or out of range (wb = None, so the matrix is unscaled). Then as_shot_white_of falls back to D65, not the
   D50 that the RawNotices doc (crates/raw/src/lib.rs:1061) describes. This behaviour predates the change; only the
   notice text is inaccurate there. Fix: set the flag only when wb is Some, or adjust the doc.
2. crates/raw/docs/iiq.md:41. The paragraph ends in an overlong line ("...is unchanged. Correlation with the embedded").
   Rewrap it.
3. The commit message says the as-shot white is "neutral". On the Kelvin/tint scale it reads tint about +9.5, because
   D50 is off the Planckian locus. Harmless, but the docs could say D50 instead of implying tint 0.
4. The commit carries a Claude-Session link trailer that readers cannot open (house rule 13). The other commits in
   this PR do too, and main has none.

Out-of-scope follow-ups (lightcraft)
- "Read RawNotices::assumed_white so IIQ uses the relative white-balance scale". lightcraft drops all notices at
  crates/raw/src/bridge.rs:81 (notices: Default::default()), and its RawImage has no notices field.
  WbScaleOf::new (crates/engine/src/files/load.rs:340) sees own_matrix = true and puts IIQ on the absolute Kelvin
  scale. Scenario: every IIQ opens at about 5000 K / +9 whatever the light. The Tungsten preset (about 2850 K) on a
  tungsten shot that is already correct as shot then cools the picture heavily. Fix: carry the flag through the
  bridge and treat it like relative_wb_format (crates/catalog/src/model.rs:538) for the scale, with a matching
  catalog rule.

Checks run
- cargo fmt --check: clean.
- cargo clippy -p craft-raw --all-targets -D warnings: clean.
- cargo test -p craft-raw --lib (RUST_TEST_THREADS=2): 620 passed.
- cargo test -p craft-develop --lib sensor::color: 9 passed.
- cargo check -p craft-raw --no-default-features --features iiq: ok.
- Revert check: with iiq.rs non-test code restored to 2e304ab04 (assumed_white asserts removed),
  balanced_matrix_places_the_as_shot_white_at_its_reference_white and rawc_geometry_split_black_and_calibration_survive_probe
  both fail. With the change, both pass.
- Real-file probe on the CC0 IQ150, before and after (above).
- No CRLF and no scratch files. The diff touches only iiq.rs, dng.rs, lib.rs and iiq.md.

Not run
- clippy for craft-develop: 3 needless_range_loop errors in colorops.rs:265 and sensor/color.rs:45-46. The toolchain is
  newer here, and this change does not touch those files.
- Full workspace test, wasm check (no wasm target installed), macOS and Windows.
- PR #8223 text: GitHub API access to storytold/craft-libs is denied in this session.
- Reported IQ250 file: not available.
