# Pictures for the tests of spec 020

Files that our own libraries cannot write, for `tests/f020_shop_pictures.rs` and `tests/f020_shop_picture_refusals.rs`.
`pictures.py` draws what they are made of: red, green / blue, yellow in the corners, and four patches of wide colour.

Made on macOS with libavif 1.4.2, libwebp and `sips`:

```sh
python3 pictures.py # also writes moving.png, which is kept as it is
P3="/System/Library/ColorSync/Profiles/Display P3.icc"

avifenc -s 0 -q 80 upright.png plain.avif
avifenc -s 0 -q 80 --qalpha 90 seethrough.png seethrough.avif
avifenc -s 0 -q 80 --irot 1 sideways.png turned.avif
avifenc -s 0 -q 80 --imir 1 mirrored.png mirrored.avif
avifenc -s 0 -q 80 upright.png blue.png frames.avif
avifenc -s 0 -q 95 -d 10 --icc "$P3" wide.png wide.avif
avifenc -s 0 -q 95 -d 10 --cicp 12/13/6 wide.png wide-cicp.avif
sips -s format jpeg -s formatOptions 100 --embedProfile "$P3" wide.png --out wide.jpg
img2webp -lossless -d 500 upright.png blue.png -o moving.webp
```

| File | What it is |
| --- | --- |
| `plain.avif` | 640 × 320, opaque |
| `seethrough.avif` | a red disc; what is see-through around it hides green |
| `turned.avif` | lies on its side, with `irot` to stand it up |
| `mirrored.avif` | mirrored left to right, with `imir` to undo it |
| `frames.avif`, `moving.png`, `moving.webp` | two frames, the second all blue |
| `wide.avif`, `wide-cicp.avif`, `wide.jpg` | Display P3, by a profile, by numbers, by a profile |
