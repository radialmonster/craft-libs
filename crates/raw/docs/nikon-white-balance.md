# Legacy Nikon as-shot gains

## Measurement and provenance

These layouts were measured directly on the CC0 raw.pixls.us files below.
The issue and closed review (storytold/lightcraft#1273 and #1284) identify
ColorBalance and discuss two offsets. I read that discussion, including
its provenance concern. I did not inspect the referenced implementation
or use another decoder. The following gives an independent way to find
the positions from the data, without starting at a proposed offset.

Read the Nikon maker TIFF with its own byte order. Prefer valid 0x000c
ratios. When absent, group 0x0097 by the first four ASCII bytes. Slide
an eight-byte window two bytes at a time. Look for two unity words (256)
and two colour words, then compare candidate orders against the median
sensor G/R and G/B under neutral patches of the embedded JPEG. Reject
windows that need different green positions between files of one
version. A repeated unity-only group is not enough to identify WB.

For the JPEG check, reduce the preview to fit 1152 by 864, average the
CFA planes over corresponding cells, subtract black and average the greens.
Use preview channels between 40 and 235 with spread below ten, excluding
near-black and saturated raw cells. Allow for the narrower JPEG field
by centring the picture within the sensor border. JPEG tone and colour
processing and registration limit the precision of this check.

- 0100, 2996, byte 72. R B G G = 744 368 256 256. The gains are
  2.906 and 1.438 against 3.089 and 1.612 on 400 neutral cells. Windows
  shifted one or two words would lose the large red correction.
- 0102, 5227 and 5632, byte 10. R G G B = 563 256 256 373 and
  466 256 256 463. Gains 2.199/1.457 and 1.820/1.809 against
  2.194/1.480 and 1.972/2.041. The latter is a weak check with only
  24 usable cells. Shifting one word includes the fixed 771 instead.
- 0103, 2060 and 1117, byte 20. R G B G = 555 256 388 256 and
  589 256 366 256. Gains 2.168/1.516 and 2.301/1.430 against
  2.236/1.610 and 2.363/1.453. These are the only qualifying windows.
- The compact notes in 2082 and 2769 lack both tags. Their 2560-byte
  0x0014 starts with twelve zero bytes and 02 00. The next two big-endian
  words vary with the JPEG neutrals, despite the little-endian TIFF.
  At 256 units per gain they give 2.211/1.578 and 2.555/1.469 against
  2.134/1.576 and 2.532/1.394. The shorter 1280-byte block on 4456 and
  blocks starting with NRW have different layouts.

To check registration sensitivity on the 570 by 375 previews, I also
maximized the green gradient correlation over even offsets. At (2,8)
on 2996 the neutral medians were 3.127/1.535. At (14,6) on 5227 and
(14,8) on 5632 they were 2.194/1.480 and 1.986/2.000 respectively.

## Masked 0205

In the 284-byte block on 1282 the second byte differences modulo 256
repeat over two six-byte spans at 12..18 and 30..36. Treating these
as masked zeros gives a testable prediction. Start from the first
three bytes, extend a constant second difference across the gap, and
XOR the prediction with each observed byte. All nine remaining padding
bytes become zero. Extending backwards also recovers the four 256 words
seen at the start of 0103. Between the runs, byte 18 begins R G G B =
583 264 264 349, followed by the same 03 03 00 01 as 0102. Gains
2.208/1.322 agree with 2.319/1.364 on 37,790 neutral cells.

The reader derives the sequence locally per file. It stores no mask,
serial number or key table. An unknown size, version or inconsistent pad
is insufficient evidence. Only one real 0205 file was available. Other
firmware may use the padding and leave the gains unavailable.
