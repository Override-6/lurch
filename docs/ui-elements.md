# The game's UI: RUI elements

What has been recovered about the elements the HUD is made of. The plan and its progress are in
`docs/ui.md`, the menus in `docs/ui-menus.md`.

## The `ui` asset (version 39)

Registered with header size `0x68` and a native size of `0x78` (`0x2f467d`); the load
callback (`0x2f3cc0`) looks up two exports of the pak's DLL by name with GetProcAddress:
the element's name at `+0x68` and `name__hidden` at `+0x70`. The DLL comes from a table of
one module per loaded pak (`0x27d40c20`, stride `0xb8`, by pak index): `ui.rpak` loads
`paks/Win64/ui.dll`.

| Offset | Type | What |
|---|---|---|
| `+0x00` | pointer | name (`crosshair_grapple`) |
| `+0x08` | pointer | the data block's defaults, `+0x46` bytes |
| `+0x10` | pointer | transform code, up to the next block |
| `+0x18` | 2 × f32 | the size the element is laid out at (1920, 1080 for the HUD's) |
| `+0x20` | 2 × f32 | its reciprocal |
| `+0x28` | pointer | argument names; null in this build |
| `+0x30` | pointer | argument clusters, `0x12` bytes each (one in every element here) |
| `+0x38` | pointer | arguments, 8 bytes each |
| `+0x40` | u16 | argument count |
| `+0x42` | u16 | mapping count |
| `+0x44` | u16 | data block size |
| `+0x46` | u16 | defaults size |
| `+0x48` | u16 | style count |
| `+0x4a` | u16 | transforms the code makes, counting the three every element has |
| `+0x4c` | u16 | job count |
| `+0x4e` | u16 | cluster elements in the data block |
| `+0x50` | pointer | styles, `0x44` bytes each |
| `+0x58` | pointer | draw jobs |
| `+0x60` | pointer | mappings, 16 bytes each |

The blocks follow each other in the pak in the order name, defaults, code, styles, jobs,
clusters, arguments, mappings, mapping data (checked over all 1405 elements).

An argument: type byte, element byte, u16 offset of its value in the data block, u16 name
offset (into the absent name table), u16 check. A cluster: u16 first argument, u16 count,
byte multiplier, byte addend, then at `+0xa` the bytes per element. Lookup (`0x301840`):
over the name's bytes (signed), `h = (c + mul * h + add) ^ (h >> 20)`, starting from the
element byte; the slot is `first + (h & (count - 1))`; the entry must hold `h >> 4` in its
check, the asked type (type 1 also matches 12) and the element byte. Types seen: 3 bool,
4 int, 5 float, 8 colour and alpha, 9 game time, 12 image (`RuiSetImage`, `0x7a4930`; a
`RuiTrackImage` argument such as the panel's `hudIcon` has it). Creation (`0x720fc0`) points every type 1, 2, 12 and 13 argument at an
empty string.

A style (`0x44` bytes): u16 at `+0` (1 in `crosshair_grapple`), then data offsets of the
colour (`+2`, `+4`, `+6`) and alpha (`+8`); the type-1 job skips its draw when that alpha is
not above zero; the text job reads a font at `+0x2c` and sizes at `+0x36`, `+0x38`, `+0x40`.

A job starts with u16 type and u16 transform; sizes by type `0x16, 0x2e, 0x1c, 0x1c, 0x2e,
0xc` (`0x1300a70`); handlers by type at `0x1300bb0`: 0 text (`0x2f7db0`), 1 image
(`0x2f9570`), 2 (`0x2f9d50`), 3 (`0x2fa330`), 4 (`0x2fa7e0`), 5 a nested element
(`0x2fb000`). Over all elements: 8147 type 1, 2872 type 0, 324 type 2, 118 type 4, 80
type 5, 11 type 3. A type-1 job: `+4` u16 (passed on to the emitter), `+6` data offset of
the image index (−1 none, `0x2000` a special source through `0x2f7c50`), `+8` a second
image (a mask), `+0xa` to `+0x18` data offsets of the image's crop and placement, `+0x1a`
to `+0x26` those of a rotation and offset (sine and cosine by the engine's polynomial),
`+0x28` a bool, `+0x2a` u16 flags, `+0x2c` the style byte.

A mapping: u32 key count, u16 outputs per key, u16 cubic, pointer to the keys then the
outputs (twice as many, value and slope per key, when cubic). Evaluated by `0x2fc060`:
below the first key the first segment at `t = 0`; at or past the last, the last segment at
`t = 1`; else the segment holding `x` at `t = (x - k0) / (k1 - k0)`; a line weighs
`1 - t, t`, a cubic the Hermite basis with the slopes times the key gap. `0x2fc1b0` sums one
output in a fixed order.

## Instances and a frame

An instance (`0x2fc550`): the asset, its size and reciprocal (which `RuiSetResolution`
changes), the draw scratch at `+0x18`, last frame's draw box at `+0x20`, the time stamp
counter at creation at `+0x38` (it seeds the random numbers, `0x2fc5b0`), flags at `+0x48`
(destroy) and `+0x49` (hidden this frame), `+0x4a` (no safe area), the topology at `+0x58`,
then the data block at `+0x60`.

`Rui_Draw` (`0x2fc670`; R5Reloaded's SDK detours it, to honour `rui_drawEnable`) sets up
three transforms before the element's function runs: 0 the unit square at the element's
size (the job worker `0x2fd300` passes the asset's size, basis identity), 1 the same inset by
the safe area for the HUD draw groups (mask `0xe40`; ConVar `rui_safeAreaFrac`, image value
0, times 0.05), 2 the element's own aspect fitted into the rect. Transform code then adds
more. After the function, each job's transform extends the instance's draw box. The
function's arguments: the callback table, the draw group's globals, the instance, the data
block.

Draw groups (script constants, `0x77e284`): `RUI_DRAW_WORLD` 2, `RUI_DRAW_VIEW_MODEL` 3,
`RUI_DRAW_COCKPIT` 5, `RUI_DRAW_HUD` 6, `RUI_DRAW_POSTEFFECTS` 7.

The globals (`0x720100`, per draw group, `0x100` bytes): copied from a template at
`0xc05f400` (live values in the image: the clock at `+0x90`, `+0xa8` 1, a
colour at `+0xc8` and again at `+0xe0`, −60 at `+0xec`), then the time at `+0x98`, the
viewport at `+0x48` and `+0x4c`, and projection terms. HUD elements draw only while `+0xa8`
is set; `+0xac`, `+0xb0` and `+0xc4` are other flags they test, not yet named.

The globals' clock: `+0x90` is a u64, the performance counter in microseconds (`0x2f1c90`:
QueryPerformanceCounter times 1,000,000 over the frequency, which it reads once). A frame
function (`0x22ab50`) stores it in the template first thing each frame. The image holds
`0x4_32be_4adb` there (about 18,031 s), which was read as two flags until 2026-10-16.
Elements time their own transitions by it. `generic_button` keeps, for `isDisabled`,
`isFocused`, `isSelected` and the bool at `+0x38`, the value it last saw and the clock when
that value changed. Each state's weight is a smoothstep (`(3 - 2x) x²`) of the time since its
change over 0.15 s, rising when the state is on and falling when it is off. The last-seen
slots default to 1 for the three states (0 for `+0x38`), so a new instance starts as if each
state had just turned off. Its edge colour lerps from grey to orange-red (`+0xc0`, `+0xd0`)
by the focus weight. lurch's shell sets the clock from its real time since start, not from
boot.

The HUD's topology (`cl_mapspawn.gnut`, `BuildTopologyCreateData`): a plane from
`(xOffset, 0)` along `(scaledWidth, 0)` and `(0, scaledHeight)` in screen pixels, where the
virtual screen is 1920 × 1080 at 16:9 (1080 × aspect wide when wider), scaled to the screen's
height and centred.

## The callback table (`0x1300ad0`)

| Offset | RVA | What | Ported |
|---|---|---|---|
| `+0x00` | `0x2fb430` | hide and destroy (`+0x48`, `+0x49`) | yes |
| `+0x08` | `0x2fb440` | hide this frame (`+0x49`) | yes |
| `+0x10` | outside the image | report an error the code found (division by zero, with the source line) | yes: logged, frame hidden (assumed) |
| `+0x18` | `0x2fb450` | the frame's sizes, for the code to fill | yes |
| `+0x20` | `0x2f55e0` | lay out a text job | yes |
| `+0x28` | `0x2f6540` | box of transforms `[a, b)`, then move `[c, b)` by its corner | yes |
| `+0x30` | `0x2f31d0` | run the transform code to an offset | yes |
| `+0x38` | `0x2f3230` | the same with the unit size at one | yes |
| `+0x40` | `0x2fb460` | sprintf into the frame's string buffer (`0x2008` bytes) | yes |
| `+0x48` | `0x2fb6e0` | a localized text with arguments (`0x2fb4e0`), `***` on failure | yes |
| `+0x50` | `0x2fb7b0` | upper-case UTF-8 | yes |
| `+0x58` | `0x2fb900` | a number with the locale's separators | no |
| `+0x60` | `0x270130` | sRGB to linear | yes |
| `+0x68` | `0x2fbbc0` | nothing | yes |
| `+0x70` | `0x2fbca0` | a random number from the frame's seeds | no |
| `+0x78` | `0x2fbcf0` | project a point through the topology | no |
| `+0x80` | `0x2fbda0` | not identified | no |
| `+0x88` | `0x2fbdd0` | a nested instance's size | no |
| `+0x90` | `0x2fc420` | image index by name | yes |
| `+0x98` | `0x2fc000` | an image as a private-use character, for text | no |
| `+0xa0` | `0x2fc1b0` | mapping, one output | yes |
| `+0xa8`, `+0xb0`, `+0xb8` | `0x2fc220`, `0x2fc2c0`, `0x2fc380` | mappings, more outputs | yes |
| `+0xc0` | `0x2fbe20` | a nested instance's size in 1920 × 1080 units | no |
| `+0xc8` | `0x2f3430` | a font's slot by name | yes |
| `+0xd0` | `0x2fc430` | palette colour, linear | yes |
| `+0xd8` | `0x2fc4f0` | 1920 over the screen's width at 16:9 | no |

Upper case (`0x2fb7b0`): an empty string comes back as it is. Otherwise each code point is
decoded (`0x437dd0`: 2 bytes from a lead above `0xc1`, 3 bytes not a surrogate, 4 bytes below
`0x110000`, each continuation `10xxxxxx`; anything else is 0 and does not advance), cut to 16
bits, put through the CRT's `towupper` (`0x11c33e8`) and written back as 1 to 3 bytes at the
string buffer's end (frame `+0x1598` the bytes used, `+0x159c` the buffer). Before each code
point, a buffer past `0x2003` bytes gives back the string as it was. When nothing changed the
string comes back and the buffer is not taken; otherwise the copy, terminated. `towupper` in
the C locale maps only `a` to `z`; under another locale it uses the locale's tables
(`LCMapStringEx`). No `setlocale` name is in the image, so the C locale is taken, not checked.

The colour (`0x2fc430`): row `a + b` (negatives read as 0, past the end row 0) of
`datatable/colorpalette_table` (`common_early.rpak`; columns `colorName`, `default`,
`protanopia`, `deuteranopia`, `trianopia`, `qa`, 0 to 255) at the column the global at
`0x27ed8590` names (1, `default`), times 1/255, through `0x270130`, alpha 0. Row `0x4a` is
`AVAILABLE_COLOR` (40, 90, 220), `0x4b` `UNAVAILABLE_COLOR` (255, 255, 0).

`0x270130`, per lane: below 0.04045 times 0.0773994; else `a = (x + 0.055) * 0.9478673`,
a guess at `a^(-1/5)` from the bits (`0x4c2a6698 - hi32(0x33333333 * bits(a))`), three
steps `y += (1 - a * y^5) * 0.2 * y`, then `(y * a)^3`. Lane 3 is scaled by one.

## Images

`uimg` version 10 (header `0x40`, native `0x48`): f32 reciprocal width and height, u16 width
and height, u16 image count, u16 count of nine-slice images (they come first), pointers to
per-image frames (`0x20` bytes), sizes (u16 × 2), nine-slice borders (`0x20` bytes), and
names (u32 hash, flag bytes), then the texture's GUID at `+0x38`. The CPU data holds each
image's place in the texture (`u, v, w, h`, inset half a texel), which the engine uploads as
a buffer (`0x2f3970`). Registration (`0x2f39c0`) puts each image in one table by its hash: a
later atlas's image replaces an earlier one's. An image's hash is the halves of the asset
hash of its name folded together (`0x2fc420`); a name with no image falls back to
`missing`.

Texture formats in `ui.rpak`: BC7 sRGB (13) and BC1 sRGB (1) for the atlases, 53
(`DXGI_FORMAT_R8_UNORM`, through `0x130a760`) for the two font atlases.

## The UI shader

`code_private/ui` (material in `ui.rpak`): its shader set names an input layout and the
pixel shader `0xa84403b56d2e69e3` (SM5, 535 slots). The reflection survives: `g_styles`
(`UiShaderStyle_s`, 160 bytes: `color[3]`, `colorxfrm[3]`, `tint`, `blend`, `premul`, ...,
`desaturate` at 148), `g_imgBounds0`/`1` (each image's `mins`, `size` in its atlas: the
atlas CPU data), `g_fontBounds`, `g_videoBounds`, `fontTexture`, `materialTexture0`/`1`,
Bink planes. Disassemble it with `D3DDisassemble` from `d3dcompiler_47.dll` on the guest
(a PowerShell `Add-Type` wrapper is enough).

Vertex input: `POSITION` float3, `TEXCOORD1` float4 (the image's frame coordinates in
`xy`, the job's crop coordinates in `zw`), `TEXCOORD2` float2 (text), `TEXCOORD3` int4:
image index, mask image index (−1 none), style index, flags with the draw mode in bits 12
and up (0 text, 1 image, 3 video, else a procedural shape from the style's `+132`
values).

The image mode: four taps at ±¼ of the screen derivatives of the frame coordinates, each
wrapped (flag bits 16, 32: repeat in x, y) or clamped, through `g_imgBounds0[image]`
(`mins + uv * size`), averaged; alpha raised by one when flag 4 is set. A mask image
(texture 1, through `g_imgBounds1`) lerps between `color[1]` and `color[2]`, then adds to or
multiplies the image (flag 1). Edges: the crop coordinates against their own derivatives
give a soft edge (`0.7 × distance + 0.5`), each side switched off by flag bits 8 to 11
(all four set: none). Then for every mode: the colour times `color[0]`; rows of `colorxfrm`
dotted with it plus `(1 - premul × (1 - a))` times their fourth term; times `tint`; lerp to
luminance (0.2126, 0.7152, 0.0722) by `desaturate`; output premultiplied:
`rgb × alpha × (premul × (1 - a) + a)`, `a × blend` (so `blend` 0 is additive).

The style buffer (`0x2fc900`, per style record): `color[0..2]` from the record's `+2` to
`+0x18`; the colour matrix from saturation `+0x28`, brightness `+0x2a` (below zero scales,
above adds in the fourth column) and hue `+0x26` (rotated by `0x2f3d60` when not zero),
times the parent's matrix when the instance is nested (`+0x4a`); `tint` `+0x1a` to `+0x20`;
`blend` `+0x22`; `premul` `+0x24`; for a text style (`+0` = 0) the font's metrics from
`+0x2c` to `+0x3e`; for a shape style the shape's angles and radii from `+0x2c` to `+0x38`;
`desaturate` from ConVar `gfx_desaturate_force` in some draw groups.

A text style with a soft drop shadow draws a faint box around each pair of glyphs. Looked into
on 2026-10-14, seen in `zipline_flyout`'s labels. Style 1 there has shadow alpha `+0x2e` 1,
blur `+0x34` 10 and offset 0, so `t3 = 1 / (k × blur)` = 0.0433, with `k` = 2.31 texels per
pixel. The shadow reaches 0 only at `0.5 / t3 × s` texels from the glyph, 11.5 for a size
class scale `s` of 1. The font's distance field ends at 10 texels (`sample × 12.75 − 10`), so
the shadow bottoms out at `−10 × 0.0433 + 0.5` = 0.067 of black. That floor covers the
glyph's bounds and stops at their edge: over flat sky in `vmshot`, 217 becomes 210.

The game should draw it too. Three things match lurch's line by line: the shader's text and
shadow path, the style terms (`0x2fc900`), and the scales the emitter writes to `TEXCOORD2`
(`0x2f8fc6` to `0x2f9031`: each glyph's `+7` into the face's `+0x48` table). Not yet seen in
the game: the user's screenshot has the labels over a dark doorway.

## Fonts and text

A `font` asset (version 7, header `0x28`, native `0x30`; registered at `0x2f415e`, loaded by
`0x2f3870`) is one R8 texture of signed distances and the faces packed in it:

| Offset | Type | What |
|---|---|---|
| `+0x00` | u16 | face count |
| `+0x02` | u16 | glyph classes per row of the line-break table |
| `+0x04` | 2 × u16 | texture size, then its reciprocal at `+0x08` (2 × f32) |
| `+0x10` | pointer | faces, `0x60` bytes each |
| `+0x18` | pointer | line-break table: a bit per (previous class, class, space between) |
| `+0x20` | u64 | the texture's GUID |

A face: `+0x08` u16 its slot in the font table, `+0x0a` u16 a count of the table at `+0x48`
(not read), `+0x0c` u16 kerning pairs, `+0x0e` u16 blocks of 64 code points, `+0x14` u32
the first code point, `+0x18` u32 glyphs, `+0x1c`/`+0x20` an em in texture units across
and down, `+0x24`/`+0x28` two heights in ems (the layout's baseline is the size times
`+0x24`), `+0x30` u16 per block an index into `+0x40` (u64 a bit per code point present) and
`+0x38` (u16 the glyph of its lowest bit), `+0x50` glyphs (`0x20` bytes: f32 advance in ems,
u16 first kerning pair, u8 class, then six floats the text job reads), `+0x58` kerning
pairs (u32 the code point before, f32 the advance added in ems). A glyph's kerning pairs end
at the next glyph's first, so the glyph array has one more entry than its count.

Loading puts each face's address at its slot of the font table (`0xc05f2d0`, 32 slots) and
its atlas's number at `0xc05f3d0` (5 for none; both set at `0x2f46dd`), and copies the header
to the atlas's place at `0x270f4c30` (`0x30` bytes each). A name's slot (`0x2f3430`) is its
asset hash `h` (`0x46cd80`) folded as `(h ^ h >> 11) & 0x1f` in 16 bits. A glyph
(`0x2f4bc0`): the code point less the first, its block's bit, the glyph of the block's
lowest bit plus the bits below; a code point the face lacks reads as U+25A1, and one that
lacks that too is reported and reads as glyph −1.

A text style's terms in the style buffer (`0x2fc900`): with `k = width × em across / size`
(the atlas's texture width, the face's `+0x1c`, the style's `+0x36`), floats 30 and 31 are
`k × (+0x30) / width` and `k × (+0x32) / height` (the stored reciprocals), 32 is `+0x2e`, 33
`1 / max(FLT_MIN, k × (+0x34))`, 34 and 35 `k × (+0x3a)` and `k × (+0x3c)`, 36
`1 / max(FLT_MIN, (+0x3e) × k)`; the `max` is MAXSS, so a NaN passes through.

A text job (type 0, `0x16` bytes): `+6` to `+9` the style of each of its four fonts, then
data offsets of the string (`+0xa`), the width it is fitted to (`+0xc`), the wrap width
(`+0x10`), the alignment (`+0x12`, 0 left to 1 right) and the line spacing (`+0x14`). A
text style holds data offsets of its font slot (`+0x2c`, u16), size (`+0x36`), advance
scale (`+0x38`) and baseline shift (`+0x40`).

The layout (`0x2f55e0`), per style: the advance scale `size × (+0x38)`, the ascent
`size × face(+0x24) − (+0x40)`, the descent `size − ascent`. It walks the UTF-8 string a
code point at a time (a malformed sequence or a surrogate ends it), counting each:

- `` `n `` (n 0 to 3) switches to style n, raising the line's height to the style's ascent
  plus descent when that is more, and the job's tallest style with it; any other byte after
  the backtick ends the string.
- `%%` is a `%`; `%...%` is substituted (`0x2f4c70`) and walked in place, up to 8 deep: `$`
  an image by name (none: nothing), `<` and `>` U+F2000 and U+F2001, `@` a nested element
  by name, `{a|b}` and `[a|b]` one of two tokens, `&` a token's other form, anything else a
  localized token. A substitution with no closing `%` ends the string.
- A glyph advances by the style's advance scale times its advance, plus the kerning pair
  for the code point before it. A space only marks the next glyph as after a space. A
  newline ends the line. Any other glyph may mark a break, when the first style's atlas's
  table allows one between the previous glyph's class and its own; and when the advance
  passes the wrap width the line ends at the last break, the rest of the line (and its
  images) moving to the next.
- Code points U+F0000 to U+F1FFF are images (index = code point − U+F0000): an image is
  as tall as the style's size, its top at the ascent above the baseline, and advances by
  its width over its height times the advance scale.
  After U+F2000 an image stretches until U+F2001 instead, over every style the text used, a
  nine-slice image adding its borders.
- U+F2002 to U+F2101 are nested elements (registry at `0xd4152c0`, `0x20` each), up to 8.

A line's height adds the spacing; widths are measured to the end of a line's last glyph
that is not a space. At the end every line is shifted by `(widest − its width) ×
alignment`, and the job's scale is `fit / max(fit, widest)` (MAXSS); below one, its images
and nested elements are re-centred vertically. The results go into the draw scratch:

| Offset | What |
|---|---|
| `+0x20 + offset / 16 × 0xc` | per job: f32 scale, u8 first line, line count, first image, image count, tallest style, first nested element, their count |
| `+0x35a4` | 64 line breaks, `0xc` bytes: u32 characters before it, f32 the line's width, f32 the next line's width on the job's last break |
| `+0x38a4`, `+0x38a8`, `+0x3dac` | the counts of breaks, images and nested elements, which `Rui_Draw` zeroes each frame with the string buffer's use (`+0x1598`) |
| `+0x38ac` | 64 images, `0x14` bytes: u16 image, u16 style, f32 `x0, y0, x1, y1` |
| `+0x3db0` | 8 nested elements, `0x1c` bytes: u16 style, u8 registry index, f32 `x, y`, size, and the element's size over it |

The glyph bounds (`g_fontBounds`, one buffer per font asset, built at load by `0x2f3460`):
an entry per glyph of every face, at the face's `+0x2c` (the glyphs of the faces before it).
A face's `+0x48` table (`+0x0a` entries of two floats `s, p`) gives each glyph class (the
glyph's byte `+7`) a scale `S = (em across, em down) × s` (`+0x1c`, `+0x20`) and a margin
`P = S × p`. A glyph whose left and right (`+0x10`, `+0x18`, in ems) match is empty:
mins `(1, 1)`, maxs `(0, 0)`. Otherwise mins `(left · Sx + u) − Px`, `(Sy · top + v) − Py`
and maxs `(Sx · right + u) + Px`, `(bottom · Sy + v) + Py`, with the glyph's place in the
texture `u, v` at `+8`, `+0xc`.

The text job (`0x2f7db0`) draws, in order: the job's inline images (through the image
emitter `0x2f6880`, flags `0x1f00`), the elements nested in it, then the glyphs. Glyphs go
two to a quad: each quad's vertices carry both glyphs' texture coordinates (the shader's
`v0.xy`, `v0.zw`), their classes' scales `s` (`v1.x`, `v1.y`), both glyphs' bound indices
(`v2.x`, `v2.y`), the style and flags 0 (text mode); the shader tests each pixel against both
glyphs' bounds. A quad's sides fall halfway between neighbouring glyphs; its top and bottom
are the glyphs' extents plus the style's margins (the larger of half `+0x34` less the shadow
offset `+0x30`, `+0x32` and half `+0x3e`, plus `+0x3a` and `+0x3c`). Quads are padded for
anti-aliasing (`0x301320`) with a sign per side, starting `(0, 0, −1, 1)`: top and bottom
always, left and right only at a run's ends. Empty glyphs (spaces) only advance. Lines start
at `(box width − line width) × alignment`; the glyph scale is the job's fit scale times the
style's advance scale `+0x38`, the height lerps from the size to the fitted size by the job's
`+0xe`. The style is visible when the largest of its alphas (`+8`, and `+0x10`, `+0x18`
capped by `+0x3a`) is above zero.

sprintf (`0x2fb460`) is the Universal CRT's `vsnprintf` with standard behaviour (`0x2292c0`,
options `| 2`) into the scratch's string buffer at `+0x159c`; when the rest of the buffer is
one byte or less, or the result does not fit, or the format fails, it returns `***`
(`0x133ffd0`) and uses nothing.

## Transform opcodes 8, 9 and 13, and fit

Opcodes 8 (`0x2f2670`) and 9 (`0x2f27d0`) take 0x14-byte entries: parent A, A's point (two
data offsets), parent B, B's point, a point `d` and a vector `c` (data offsets). 8 makes an
upright box from A's point to B's, scaled per axis by `c`; 9 lays a box of the new size along
the line from A's point to B's (in the element's units), turned so its vector
`(c0 · w, c1 · h)` lies on that line. Both put the box's own point `d` on A's point. Opcode
13 (`0x2f30f0`, 6-byte entries: parent, first, end) carries transforms `[first, end)` made in
the unit square into the parent: through its basis over its size, then its origin.

`+0x28` (`0x2f6540`, fit `a, b, c`): the box transforms `[a, b)` cover (MINPS and MAXPS from
±FLT_MAX), transforms `[c, b)` moved by its corner, its size returned as `w, w, h, h`.

## The image job's mask

A type-1 job's mask image (`+8`) is mapped through the job's box (or, with the bool at
`+0x28`, the element's unit square), turned by the angle at `+0x1e` (in turns), scaled by
`+0x24`, `+0x26`, offset by `+0x1a`, `+0x1c` inside the box and `+0x20`, `+0x22` after, then
into the mask's frame (`+0x10` to `+0x1c` of its frame record); with `+0x28` that map is
inverted. Its flags shifted left by 2 join the job's. The shader reads the mask through the
same `zw` coordinates the crop uses otherwise. The sine is the engine's own over quarter
turns: round to the nearest quarter, polynomials in the remainder for sine and cosine, the
quadrant picks one and its sign (constants at `0x15bd220` and `0x15bdd80` on).

## The special image source and the screen blur

Image index `0x2000` is the special source: the scene behind the HUD, blurred
(`special_source` and the image job in `src/rui/draw.rs`, `game/src/blur.rs`).
`tactical_ability_hud`'s backdrop uses it as a mask. 51 elements use it, `screen_blur` and
`tabs_background` among them.

Where it is drawn (`0x2f7c50`): only while the flag `0xd40b2a0` is not zero, and in any draw
group but 1 to 6 (the u16 at the instance's `+0x10`, less one, above 5 unsigned, so group 0
passes too). The topology must be a plane lying flat in the screen: type below 2, its vectors
at `+0x10` (origin), `+0x20` (right) and `+0x30` (down), with origin z, right y and z, and
down x and z all zero (the fourth lanes too). Then it maps the job's box to the texture's
coordinates through the backbuffer's size `W`, `H` (the material system's `+0x1c8`):

- basis: `sizes[0].x · (right.x · inv_size.x) / W` across and `sizes[0].w · (down.y ·
  inv_size.y) / H` down, zero elsewhere. `sizes[0]` is the frame's first transform size
  (scratch `+0x3e90`); `inv_size` is the element's (`+0x20`).
- origin: `org.x / W`, `org.y / H`.

The flag is 1.0 after the screen blur ran this frame (`0x5cdf20`, store at `0x5ce03c`) while
ConVar `mat_screen_blur_enabled` (image default 1) is on; otherwise it is 0 (`0x5cdfd4`).

As the image (`0x2f96f0`): the job's crop is the box's unit square, no placement or repeat
(placement 0, span 1), the clip is `(0, 0, 1, 1)` of the box, the job's flags `| 4` (the
image's alpha forced to 1), no nine-slice. The rows above replace the frame's map.

As the mask (`0x2f990f`, `0x2f99c1`): the mask is image 0 of the special atlas, the job's
flags `| 8` (the mask's alpha forced to 1), and the crop rows are the map above. Either way a
false answer from `0x2f7c50` leaves the job undrawn.

The emitter knows the source by its entry (`0x270f4d20`) and draws it from a separate atlas
record (`0x270f58e0`, `0x2f68cf`). That atlas's one image is `_rt_SmallFB0`, which the UI
fetches by name each frame (`0x3ee3a0`). Its bounds come from the render target's size
(`0x2f4a76`): mins `1 / w`, `1 / h`, size `1 − 1 / w`, `1 − 1 / h`.

The screen blur (`0x756a00`), from the frame `W` by `H`, with `w = W / 4` and `h = H / 4`
(integer division):

1. `dev/downsample_backbuffer` draws `_rt_FullFrameFB` into `_rt_SmallFB0`, `w` by `h`. Its
   source rectangle is the whole frame.
2. `dev/blurfilter` draws `_rt_SmallFB0` into `_rt_SmallFB1` with `$blurDirection` 0 (across).
3. `dev/blurfilter` draws `_rt_SmallFB1` back into `_rt_SmallFB0` with `$blurDirection` 1
   (down).

The blur's `$minUVs` is `1 / (2w)`, `1 / (2h)` and its `$uvRangeWidth` is `1 − 1 / w` (through
a double), `1 − 1 / h`.

The materials are VMTs in `englishclient_mp_common.bsp.pak000_dir.vpk`: FindMaterial
(`0x3bf710`, hooked by the SDK at its entry) tries `material\NAME.rpak` and then
`materials/NAME.vmt`.

- `dev/downsample_backbuffer`: shader `Downsample`, `$useBackbuffer 1`, `$BASETEXTURE
  _rt_FullFrameFB`.
- `dev/blurfilter`: shader `BlurFilter`, `$kernel 4`, commented "Gaussian kernel 25 pixels
  wide, 13 texture fetches", `$basetexture _rt_SmallFB0`.

Their shaders load from `shaders\fxc\NAME.vcs` (`0x1362168`) in
`client_frontend.bsp.pak000_000.vpk`. Each `.vcs` holds one DXBC blob at `+0x3c`.

- `downsample_ps40`: four samples at texel offsets `(−1, −1)`, `(−1, 1)`, `(1, −1)`,
  `(1, 1)`, added in that order, times 0.25. Alpha is the luminance `(0.3, 0.59, 0.11)`.
- `blurfilter_ps40` (`CBufBlurFilter`: `c_offsetToNeighborPixel`, `c_numSideTapPacks`,
  `c_centerWeight`, `c_colorBias`, `c_colorScale`, `c_sideTapPacks[9]`;
  `CBufBlurFilterDynamic`: `c_minUVs`, `c_uvRangeWidthDouble`):
  - the centre sample times the centre weight;
  - then, per pack `(o1, w1, o2, w2)`, the taps at `uv ∓ o · step`, each mirrored into the
    range: `q = p − min`, then `min(|q|, 2·range − q) + min`;
  - the two first-offset taps are summed and times `w1`, then the two second-offset taps
    times `w2`, each added to the running sum;
  - out: `rgb · scale + bias`, alpha as summed.
- Both vertex shaders pass the texture coordinate through.

`BlurFilter`'s draw (`0x41c9b0`, `0x41cb70`) sets the constants:

- step: `(1 / source width, 0)` across, `(0, 1 / source height)` down;
- the kernel's pack count, centre weight and packs;
- bias 0 and scale 1 (`$enableClearColor` off);
- the dynamic range doubled.

Its parameters (`0xd4035d0`) are `$smallRT`, `$kernel`, `$blurDirection`,
`$enableClearColor`, `$clearColor`, `$minUVs` and `$uvRangeWidth`.

The kernels are built once (`0x41c720`):

- Kernel 0 is a fixed table (`0x1362f88`): centre 0.2013, six taps a side.
- Kernels 1 to 7 come from the widths at `0x1362fc0` (7, 9, 13, 25, 7, 25, 33). The width is
  scaled by `height / 1080` (rounded) where `0x1363048` is 0, which applies to kernels 5 to 7.
  It is capped at 18 (`0x41c8da`).

So `$kernel 4` is 18 texels wide, not the VMT's 25.

The generator (`0x459e60`) for a width `n`:

- weights `exp(−(i·k)² / 2)` for `i` from 0 to `n / 2`, with `k = 4 / ((n + 1) · 0.5)`;
- the weights scaled by `1 / (w0 + Σ 2·wi)`;
- then taps: the centre `(0, w0)`, and each pair `i`, `i + 1` from 1 on as one tap at
  `i + w(i+1) / (wi + w(i+1))` weighing `wi + w(i+1)`; a last odd weight is a tap of its own
  at `i`;
- at most 19 taps.

The table keeps `taps / 2` packs, the side taps two to a pack. An odd last tap's pack is
finished by a tap of weight 0 at the same offset. Width 18 gives the centre and five taps a
side (11 fetches a pass). Width 25 gives 13 fetches, which matches the VMT's comment.

Not checked: whether `_rt_FullFrameFB` and `_rt_SmallFB0` are sRGB, the screen rectangle
draw's exact texel mapping (lurch maps each target pixel's centre straight onto the source),
the samplers (lurch: bilinear, clamped). The shell runs the blur on the camera that draws the
HUD, between its opaque and transparent passes, so it holds the scene and the arms but not
the HUD.

## The use prompt (engine)

`0x681aa0` runs each frame for the local player: unless use prompts are off
(`disable_player_use_prompts`), the player is in a context action that hides them, or in a
vehicle, it runs the use search (`0x85e8c0` with the client flag) and passes what it finds to
`0x99ea50`, which fills the prompt state at `0x23356e0` through `0x99e470`. A target whose
virtuals `+0x4f0` or `+0x4e0` say it is a zipline makes state 5, with the use point the
search left at the player's `+0x19bc` (written at `0x85e5f2`, the point `find_zipline`
returns). Other targets show their hold or press prompt (`m_holdUsePrompt`,
`m_pressUsePrompt`) through `ui/hint_display`.

`0x99eab0` draws it each frame: an instance of `ui/zipline_flyout` (state 5) or
`ui/hint_display` made for the frame (`0xd410a00`) in draw group 9, on a plane in screen
pixels, with `usePos` (the use point), `hintTextSize` when set, and `timeSincePlayerUsed`.
`zipline_flyout` projects `usePos` through `+0x78` with the draw group's matrix (the
globals' first `0x40` bytes) and formats `#ZIPLINE_INTERACT` (`%&use%`), `#RIDE` and
`#PING_ABILITY` through `+0x48`, with images `white` and
`rui/borders/zipline_flyout_line_border`.

So the prompt is two things: a zipline-only element, and the generic `hint_display` for
every other usable. Only the first exists in lurch (the test map has nothing else usable).
More of it, recovered 2026-10-13:

- `0x681aa0` also skips the search while `+0xe6`'s byte is set or `+0x3a93` is clear, or
  `0x66ce30` says so, or the player's `+0x452` is 12; then it clears the state. A target
  goes through only when its `+0x9e8` mask meets the player's.
- `0x99e470` for a target other than the player: `hintTextSize` from the target's `+0x8d4`
  (taken to be `m_usePromptSize`: the server's datamap puts it beside `m_usableFOV`, as the
  client's `+0x8d0` is), `timeSincePlayerUsed` from now less the target's `+0x9d8` (not
  identified). Both start at −1; `hintTextSize` is set only when not below 0. For a zipline
  it then sets state 5 and the use point (`+0x19bc` to `+0x19c4`) and stops.
- `0x99eab0` builds the instance's topology itself: a plane (type 0) from `(0, 0, 0)` along
  `(w, 0, 0)` and `(0, h, 0)`, the screen's size from `0xd40b3b0`'s `+0x1a8`. It hands the
  draw list draw group 6's globals (`0x24708d38`).
- `zipline_flyout` (`ui.dll+0x12b040`, 1920 × 1080, data `0x74` bytes) hides itself while the
  globals' `+0xb0` is set (a menu is open: `0x71fa40` sets it from the open menu count). It
  writes the projected `usePos` (`+0x40`) at `+0x4c`, the three texts at `+0x58`, `+0x60`,
  `+0x68`, images `white` at `+0x54` and the line border at `+0x70`. Its jobs: four texts
  (`#ZIPLINE_INTERACT` over `#RIDE`, `%ping%` over `#PING_ABILITY`), a shape (job type 2,
  the dot, 8 × 8) and the line from the use point to the dot (an image job on the nine-slice
  `zipline_flyout_line_border`, its box made by opcode 10).

## The HUD's view matrix

The HUD draw groups (6 and 7) get fresh globals every frame (`0x768a45`): the template, the
time, then rows of a matrix built from the view's world-to-view rows `V0`, `V1`, `V2` (view
setup `+0x40`, `+0x50`, `+0x60`) and the screen's `w`, `h` (`+0x238`, `+0x23c`):
`V0 + (0, 0, 0, w/2)`, `(0, 0, 0, h/2) − V1`, `(0, 0, 0, d) − V2`, with
`d = −w/2 / max(T, 0.0001)` and `T` the view setup's `+0x190`; then `(w/2, h/2, d)` at
`+0x30` (the eye), something from `0x436b80` at `+0x3c`, the viewport at `+0x48`, and the
screen-to-clip matrix at `+0x50` (`0x4364e0`). A point through these rows and the line from
the eye to it meet the screen plane at `w/2 + d·x/z`, `h/2 − d·y/z` in view space, so `T` is
the tangent of half the horizontal field of view; this is read from the geometry, not from
the code that writes `+0x190`.

## Projecting a point (`+0x78`)

`0x2fbcf0`: the point (its fourth lane forced to 1) through the matrix's first three rows,
each `(p.z·m2 + m3) + (p.x·m0 + p.y·m1)`, then the topology's function (table `0x1345860` by
type: 0 and 1 a plane `0x2fffd0`, 2 `0x300220`, 3 `0x3004b0`) with the eye `m[12..15]`.
The plane's: with `N = right × down`, the line from the eye through the point crosses the
plane past the eye when `N·(org − eye)` (signed as `N·dir`) and `|N·dir|` are both above 0;
then the crossing in the plane's units, `−(C·down)` and `C·right` with
`C = (x × N) / |N|²`, scaled by the least of 1 and `2^12 / 2^e` per lane (an integer
subtraction on the exponent bits, `0x85000000 − (bits & 0x7f800000)`). Otherwise the same
coordinates of the point itself from the plane's centre, made 4096 long (`RSQRTPS`, no
refinement), or `(0, 4096)` when both coordinates' squares are at most `FLT_EPSILON`.

## Transform opcode 10

`0x2f2a00`, operands as opcode 9's: opcode 9's box along the line between the two points,
but the half of its basis turned across the line is scaled by `|q| / |v|` (a refined
`RSQRTPS` of `|v|² / |q|²`), so the box keeps its own height whatever the line's length.

## Key names in text (`%command%`)

A `%...%` the layout does not know as an image, nested element or span is looked up in the
draw list's token table (the draw context's `+8`, `0x2f4c70`): `%name%` gives the entry's
text, `%&name%` its other form; `{a|b}` and `[a|b]` pick one of two names by the table's
`+0`. Nothing found gives the table's default, `%@ICON_UNBOUND%`. The table is the input
mode's (0 keyboard and mouse, 1 and 2 pads; `0x6fd0b0`), handed to RUI by `0x71fa40` each
frame (`0xd410a78`) and rebuilt by `0x23f8b0` when the mode changes or a bind does:

- An entry per key name (`0x23f6a0`: codes `1..0x72`, `0x73..0x92`, `0xf3..0xf6`,
  `0x103..0x10e`, `0x133..0x134`), its text the key's display string.
- For each key of the mode (keyboard: codes 1 to `0x72`), for each of its two binds (press,
  hold), each `;`-separated command with its `+` dropped, 1 to 24 long: an entry named
  after the command, its text the key's display string (`0x23f550`) and its other form
  `INPUT_PRESS` (`%command%`) or `INPUT_HOLD` (`HOLD %command%`) localized, its `%...%`
  replaced by that text (`0x23f330`); a hold bind is flagged.
- A key's display string (`0x23f550`) is entry `code` of `scripts/keys_keyboard.rson` (an
  `rson` asset in `common_early.rpak`: type `0x1002`, a list of `0x73` strings), wrapped as
  `%<%%$rui/borders/key_border%` … `%>%` unless it holds `%@` (or, for the mouse's codes
  `0x6c` on, `%$`). The list gives `%@KEY_E%` for E (code `0xf`), `%$vgui/HUD/pc_mouse_mb%`
  for the middle button (`0x6e`).

R5Reloaded's default config binds `e` to `+use; +use_long`, so `%&use%` reads `%@KEY_E%`.

## Embedded elements (`%@name%`)

`%@name%` is an element drawn inside the text, from a registry (`0xd4152c0`, `0x20` each:
the asset, its name, its arguments, its size; found by name through `0x722970`). The UI
script fills it: `ui/_embedded_text.nut` calls `RuiCreateEmbedded(asset, name)` (native
`0x722a20`: the size is the element's own) and sets `displayText` for each key:
`KEY_E` is `ui/key_square_pc` with `E` (48 × 48), wider keys `key_rect_pc` (72 × 48) and
`key_wide_pc` (96 × 48), `ICON_UNBOUND` `key_square_icon_pc`.

The layout (`0x2f55e0`) turns code point U+F2002 + i into a record while it holds fewer than
8 (`+0x3db0`, `0x1c` bytes): u16 style, u8 registry index, f32 pen `x` and baseline `y`,
the box `(s/h · w, s/h · h)` for the style's size `s` and the entry's size `w`, `h` (a zero
read as 1), and the element's size over the entry's. The pen moves by the box's width. On a
wrap, a line's alignment and a fit below one, records move as images do (a fit centres them
by their height).

The text job (`0x2f7db0`), after its images, draws each record: a new instance of the
entry's asset (`+0x4a` set), the entry's arguments copied in, its `parentColor` (colour
and alpha) set from the record's style's colour, then `Rui_Draw` (`0x2fc670`) and the job
walk (`0x2fcff0`) into the same draw list, with the parent's colour matrix
(`0x28f2b0`) and a placement from the record's box through the job's transform.

## The tactical's panel (script)

`ClWeaponStatus_AddClient` creates it with `CreateCockpitPostFXRui` (draw group 7),
`HUD_Z_BASE`, tracking `bleedoutEndTime` and `reviveEndTime`. `InitOffhandRui` sets
`hintTime` (now), `isTitan` false, `isVisible` (`GetHudDefaultVisibility()`), `isReverseCharge`
false, `isPaused` (mod `survival_ammo_regen_paused`), `chargeFrac` 0, `useFrac` 0,
`chargeMaxFrac` 1, `minFireFrac` 1, `segments` 1, tracks `refillRate` (ammo regen rate),
`hudIcon` (the weapon's `hud_icon`, `rui/hud/tactical_icons/tactical_pathfinder`),
`readyFrac` (ready to fire), `dryfireFrac`; `chargeFracCaution` 0, `chargeFracAlert` 0,
`chargeFracAlertSpeed` 16, `chargeFracAlertScale` 1, `ammoMinToFire`, and `ultimateColor`,
`ultimateColorHighlight` from the legend's `hudUltimateColor` and `hudUltimateColorHighlight`
(its item flavour's settings), sRGB to linear, alpha 1. For `cooldown_type ammo`:
`minFireFrac` = min to fire / clip, `segments` = clip / per shot, `chargeFrac` tracks the clip
fraction and `useFrac` the `simple_timer` status effect. `hintText` is `%offhand1%` while
`hud_setting_showButtonHints` is on, and is refreshed every frame.

## Localized text

`+0x48` (`0x2fb6e0`, through `0x2fb4e0`): an empty token comes back as it is. Otherwise the
token is looked up in the localization table (`CLocalize`, vtable `0x1357e60`, its object
at `0xd40b388`; `+0x58` finds a text, `0x3a57c0` its index): a leading `#` is dropped and the
names compare ASCII letters without case (`0x466d30`). A token with no text is copied as it
is (`%s` through `0x2f33e0`) when it fits in the rest of the frame's string buffer less one.
A text is UTF-16: each unit from `0xd800` to `0xdfff` takes the next one with it unchecked,
`%s1` to `%s9` becomes the argument it names when that is one of the five passed (pointers in
`r8`, `r9` and three on the stack), and every other code point is written as UTF-8 only with
room for four bytes and the terminator. Whatever does not fit gives `***`. The text then uses
the buffer as sprintf's does.

The table is filled from the files `platform/resource/localization_files.txt` lists, with
`_english.txt` appended (UTF-16 with a byte order mark; `"lang" { "Tokens" { "NAME" "text" } }`,
an entry optionally followed by a condition such as `[$PC]` or `[!$NX&&!$PS4]`). The engine's
loader is not read: which of two entries of one name it keeps, its escapes and its conditions
are taken from the file format (`src/assets/localize.rs` says which).

## `tactical_ability_hud` (`ui.dll+0x93e80`)

Hidden unless the globals' `+0xa8` is set and `+0xac`, `+0xb0` are not, `isVisible` is set,
an unnamed bool at `+0x98` is not, `bleedoutEndTime` (`+0xb4`) is not above 0, and the time
is not before `reviveEndTime` (`+0xb8`). `chargeMaxFrac` 0 is reported as a division by zero
(`weapon_status.rui` line 1548) and hides it.

The charge is `chargeFrac` (`1 - chargeFrac` with `isReverseCharge`) over `chargeMaxFrac`,
capped at 1. While `chargeFrac` is above 0 and below `minFireFrac` and `readyFrac` is 0, with
a `refillRate` above 0, the hint below the box is `#HUD_ABILITY_RECHARGE_REMAINING_SEC` with
`%i` of `int((1 - chargeFrac / minFireFrac) × ammoMinToFire / refillRate)` ("7 sec");
otherwise it is empty. A `refillRate` of 0 also stops the fill's animation. The images: `hudIcon`,
`rui/hud/dpad/slanted_mask`, `slanted_border`, `white`, `rui/hud/ultimate_icons/ultimate_fill`,
`rui/hud/cooldown_gradient`, `rui/hud/status_effects/silenced`,
`rui/hud/tactical_icons/slanted_segments_mask`, `tactical_cooldown_segment`,
`tactical_charges_boosted_4ct`, `tactical_charges_boost_glow_mask`, `flare_tiny_yellow`.
`segments` above 1 draws segment marks. Ready, the box is black at 0.75 alpha and the icon
white; charging, the icon is at 0.15 and a white fill at 0.25 rises with the charge.

The argument offsets: `hintTime` `+0x7c`, `isTitan` `+0x84`, `isVisible` `+0x88`,
`isReverseCharge` `+0x8c`, `isPaused` `+0x94`, `chargeFracAlert` `+0xa0`, `…AlertSpeed` `+0xa4`,
`…AlertScale` `+0xa8`, `chargeFracCaution` `+0xac`, `hudIcon` `+0xc0`, `chargeFrac` `+0xc8`,
`useFrac` `+0xcc`, `ultimateColor` `+0xd0`, `ultimateColorHighlight` `+0xe0`, `chargeMaxFrac`
`+0xf0`, `minFireFrac` `+0xf4`, `segments` `+0xf8`, `readyFrac` `+0xfc`, `dryfireFrac` `+0x100`,
`refillRate` `+0x104`, `hintText` `+0x108`, `ammoMinToFire` `+0x110`.

## The grapple's clip

`mp_ability_grapple.txt`: `cooldown_type ammo`, `ammo_clip_size`, `ammo_min_to_fire` and
`ammo_per_shot` 300, `regen_ammo_refill_rate` 10, `regen_ammo_refill_start_delay` 0,
`fire_duration` 0.001; the mod `grapple_regen_stop` sets the refill rate to 0. Its attack
(`OnWeaponPrimaryAttack_ability_grapple`) uses no ammo; the engine fires a weapon only with
`ammo_min_to_fire` in the clip.

The script (`mp_ability_grapple.nut`): `CodeCallback_OnGrappleAttach` starts
`GrappleDecreaseAmmo`, which keeps the clip it found, empties it, adds `grapple_regen_stop`
and resets the regen. Then, at once and every 0.1 s while the grapple is active or the
player is faster than 500: the clip is emptied again and the step's distance in the plane
added to a path; it stops when the player newly rides a zipline or after 5 s. At its end it
adds the last step and runs `ReduceAmmoBasedOnDistance`: the cost is
`int(GraphCapped(path, 300, 4500, 0, 1) × 300) + 100` (playlist vars
`pathfinder_grapple_drain_min_dist`, `…_max_dist`, `…_base_cost`), the clip becomes the one it
found less the cost, from 0 to `ammo_min_to_fire`, the mod comes off and the regen is reset.
It also works out a distance with the height (`…_z_scalar` 0.5) and does not use it.

The engine's regen (a weapon's think, `0xa3f350`, calls `0xa5a520`; fields of the weapon,
its settings copied at `+0x1874`: clip `+0x1334`, `ammo_clip_size` `+0x1b58`, refill rate
`+0x1ba0`, start delay `+0x1ba4`, `regen_ammo_stockpile_max_fraction` `+0x1ba8`,
`regen_ammo_while_firing` `+0x1bb0`, `fire_duration` `+0x189c`, `cooldown_time` `+0x1e64`):

| Step | Where | What |
|---|---|---|
| Reset | `0xa5a680` | with a refill rate above 0, the regen timer `+0x1658` becomes −2 |
| Marked | `0xa5a520` | timer at −2: the last fire time `+0x1304` becomes now less `fire_duration`, the timer −1 |
| May regen | `0xa59ac0` | refill rate above 0, a last fire time, the clip short of its size, and (unless `regen_ammo_while_firing`) now past last fire + `fire_duration` + start delay + `cooldown_time`; and states lurch never has |
| Not | `0xa3f46e` | when it may not, the timer drops to −1 |
| Start | `0xa59d45` | when `+0x2aac` is not above 0, the timer and `+0x2aac` become now less the frame time |
| Refill | `0xa59dee` | `x = (now − timer) × rate`; at 1 or more the clip gains `int(x)`, up to its size, and the timer becomes `now − frac(x) / rate` |

A weapon with a stockpile fraction regenerates its stockpile instead (`0xa5a210`), starting
its timer whenever it is not above 0, start delay added. `+0x2aac` is written only at the
start step, so read as it is a later run would start from a timer of −1 and refill at once;
`cooldown.rs` starts a run whenever its timer is not above 0, as the stockpile regen does.
That is an inference, to be checked by timing a refill in the game.

## `crosshair_grapple` (`ui.dll+0x135a30`)

Out of range: `UNAVAILABLE_COLOR` at alpha 0.15. In range: `AVAILABLE_COLOR`, and once
past the time since it last went out of range, mappings 0, 1 and 2 over the time since it
came in range scale the 24 × 24 size and give the alpha and `+0x50`. Hidden when `ammoFrac`
is below 1 or the weapon is disabled. The alpha is multiplied by `1 - (+0x14)`. The image is
`rui/hud/crosshairs/grapple_indicator`, centred at `(0.5, 0.5)` plus the crosshair
movement.
