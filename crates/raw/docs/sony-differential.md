# Sony differential 12-bit ARW with a CFA IFD

These are measurements on the six CC0 raw.pixls.us files below. The
discussion of storytold/lightcraft#2495 suggested trying JPEG differences
and a column scan. The code assignment here comes from a prefix search on
the strips. For the signed payload rule see ITU-T T.81, F.2.2.1.

## Identifying the strip

The raw IFD has Compression 32767, BitsPerSample 12, one CFA sample per
pixel and one strip. Tag 0x7000 is 3 on every one of these files. Among
the other DSLR-A files checked, the packed A900 has 1 and the ARW2 files
have 2. The compressed byte count varies with the scene and can fall on
either side of width × height. Check the tag before either fixed-size
test. The earlier A100 container lacks this CFA IFD.

## Reproducing the prefix search

Take the ARWs in order 2730, 2053, 2271, 2448, 2497, 5346 and run
`python3 sony-prefix-search.py` with those six paths. The script uses
only the Python standard library. It extracts the first part of the raw
strip via SubIFDs and StripOffsets.

* Read the bits high first. All six begin with 011, followed by runs of
  zeros of varying length. In 2730 a long repeated three-bit pattern
  follows a run of ones. A saturated region would have zero differences,
  suggesting a three-bit zero code in one of the phases 011, 110, 101.
* Try a complete binary prefix tree with one leaf per payload width
  below m and one escape leaf. At the escape, count zeros up to the next
  one and add m to get the width. Enumerate all ordered trees and all
  assignments for m = 3, 4, 5. Keep candidates for which a running sum
  from zero stays within 0 to 4095 for 9000 samples of each strip.
* There are two equivalent answers. For m = 4 the leaves in width order
  are 011, 11, 10, 010 and escape 00. For m = 5 the last leaf simply
  expands into 001 and escape 000. Thus for widths 4 through 12 the
  prefix is width minus two zero bits followed by a one.
* Read that many payload bits (zero width means no bits and no change).
  For a leading zero in a nonempty payload, subtract (2^width − 1)
  from the unsigned value. Add the signed difference to the predictor.

## Checking the full stream and geometry

Continue without resets. Exactly width × (height + 8) differences fit
before 23 zeros and a one on every file, with zero fill to a 32-bit
boundary. The remaining bit counts including that marker in the order
above were 43, 37, 41, 35, 46 and 33. Widths 0 through 12 all occur.
All six reconstructions span 0 to 4095. Applying the ARW2 expansion to
these samples would take the bright values outside its 11-bit input
domain even though a 0x7010 tag is present.

Place the samples in columns from right to left, even rows top down
then odd rows top down in each column. Consume the eight extra rows for
prediction and retain the declared height. The two green planes agree
spatially. For example, on 2053 the mean absolute difference at the
four adjacent diagonals was 36–38 codes, rising to 67–71 one CFA cell
farther away along an axis. Both horizontal edges contain image data.
The camera preview shows a slightly tighter, near-centred view. Centre
the maker note's recorded image size on an even CFA offset (4,4 here).

For a registration-independent check, average each RGGB cell's two
greens in that crop, subtract the black level from the encrypted
SR2SubIFD, floor at zero and raise to power 0.45. Box resize both that
plane and the green channel of the embedded 1616 × 1080 JPEG to 64 × 42.
Pearson correlations and median cropped sensor codes were

* 2271 A200 — 0.993, 160
* 2448 A230 — 0.964, 265
* 2730 A290 — 0.942, 317
* 2053 A350 — 0.930, 122
* 5346 A380 — 0.981, 1106
* 2497 A390 — 0.957, 300

Flipping either axis lowered every correlation to at most 0.723.
The four black levels in tag 0x7310 were all 4 on 2271 and all 0
elsewhere. Applying a 128-code pedestal would clip over half the
A350 frame. The existing encrypted white-balance reader finds gains
on all six files.
