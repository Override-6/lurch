# The game's UI

The HUD, the crosshairs and the settings menu, drawn the way the game draws them, from the
user's R5Reloaded install at run time. This file is the UI's plan, and its progress;
"Recovered" at the end says where the findings are. A session picking the UI up reads "How to pick this up", then
takes the first unticked task.

## How to pick this up

- Tick a task (`- [x]`) when it is done and checked, and write under it what was done,
  where it lives and what is still open. A task that turns out bigger than its line gets
  split into new tasks in place.
- Facts recovered from the game go in `docs/ui-elements.md` or `docs/ui-menus.md` as behaviour, with RVAs: into
  `dumps/current.bin` for the engine's RUI runtime, `ui.dll+RVA` for the compiled RUI code.
- The install on the workstation host is a partial copy at `/root/r5r-live` (the paks the
  shell reads, plus `ui*.rpak`, `ui.dll`, `ui_sdk.dll`); the full install is in the guest
  (`docs/setup.md`), which can be reached at the address `ip neigh show dev virbr2` gives
  for its MAC when `192.168.8.2` does not answer.
- Decompile the engine with `tools/dec.sh` as usual. Decompile `ui.dll` by laying it out
  with `tools/peimage.py` first:

      python3 tools/peimage.py /root/r5r-live/paks/Win64/ui.dll /tmp/ui.img
      IMAGE=/tmp/ui.img SLICE=$(stat -c%s /tmp/ui.img) CACHE=$PWD/ghidra-cache/ui \
          tools/dec.sh OUT.c 0x135a30

- Nothing read from the install is committed: not the RUI assets, not code or bytes from
  `ui.dll`, not fonts or images.
- Measure progress with `cargo run --release --bin ruicensus -- /root/r5r-live [NAME...]`: it
  runs every element (or the named ones) from `ui.dll` with its defaults and counts what
  stops each, opcode, callback or job type. Pick work from the top of its list, but know that
  an element that hides itself with its defaults never reaches its later callbacks (until
  sprintf was ported, `compass_flat` showed no text callback at all). Check a
  change by eye with `game/target/release/vmshot /root/r5r-live SCRIPT OUTDIR FRAMES`, which
  renders the shell offscreen with the UI.

## Where the last session stopped (2026-10-14)

The user asked for the tactical's panel and the zipline's use prompt, both 1:1 (tasks under
"The tactical's HUD and the zipline prompt"), and for the pause and settings menus (tasks
under "Menus"). Nothing of the UI track is committed (`main` at 8655ef5 has none of it; the
work is only in the working folder). At the end of this session `cargo test --release` (with
`LURCH_R5R`) and `cargo clippy --release --all-targets` pass on both crates.

Done on 2026-10-14:

- The faint box behind the prompt's labels: explained, and the game should draw it too
  (Recovered, "The UI shader", last paragraphs). Nothing changed in the code.
- The special image source and the screen blur (Recovered, "The special image source and the
  screen blur"). The image job draws it as the image or as the mask (`special_source` in
  `src/rui/draw.rs`; `Frame::screen_blur` says the blur ran). The shell runs the blur in
  `game/src/blur.rs` and `blur.wgsl` on the camera that draws the HUD. The tactical panel's
  backdrop now draws, and so would `screen_blur` and `tabs_background`. Census: 872 of 1405
  elements run and draw fully (821 before). `ruicensus` now runs with the blur on, as the
  image's ConVar default has it.
- Checked in `vmshot`: a debug view of `_rt_SmallFB0` showed the scene blurred, without the
  HUD. The panel looks as before over the test map: its dark fill is close to opaque over
  the backdrop (85% of the blurred scene, multiplied into the panel's shape image 383).
  Not compared with the game.

Seen and open:

- Not modelled: a nested element's styles taking the parent's colour matrix (`0x28f2b0`),
  `hint_display` (every usable but ziplines), the token table's key-name entries and aliases,
  a shape job (type 2) from the special source.
- `vmshot` scripts must hold a key from frame 0: a pilot whose first command after a spawn has
  no input stays stuck at the spot (seen 2026-10-13 in the library alone: `Pilot::new` at a
  spot, one empty command, then forward commands never move it). Reported to the user; not a
  UI matter.
- `Screenshot::image` of an image no camera draws into saves black (Bevy redirects a
  camera's output for a screenshot). To look at `_rt_SmallFB0`, show it with a temporary
  `ImageNode` in `vmshot` instead.

The settings menu, later the same day (what the user meant by "the UI work"):

- "ConVars in the shell" and "The ConVars lurch acts on" are done (`game/src/convar.rs`;
  Recovered, "The ConVar files").
- "Layout files" is done: `src/assets/keyvalues.rs` reads KeyValues as the engine does,
  conditions included, and `src/assets/vgui.rs` builds a layout's panel tree with the scheme's
  templates, nested files and button child groups (Recovered, "KeyValues and the layout
  files"). `menus_build_their_panels_from_the_install` in `tests/assets.rs` checks it on
  `system.menu` and `misc.menu`. Nothing draws the panels yet.

- "Layout" is done: `src/vgui.rs` (Recovered, "Layout and Solve").
- "Panel kinds", in part: RuiPanel, ImagePanel and the paint order are done (`create_rui`,
  `paint_rui`, `paint_list`; Recovered, "RuiPanel and RuiButton", "ImagePanel and paint
  order"). Nothing is drawn in the shell yet.

- RuiButton's text and states, and the panel under the cursor, are done (`label_text`,
  `paint_button_text`, `set_state`, `panel_at`, `focused`, `unfocused`; Recovered, "Input").
  Label waited for VGUI's fonts (done 2026-10-16 through RUI; Recovered, "VGUI's text").

- The pause menu draws in the shell (Escape), with the cursor's focus and the upper-case
  callback (`+0x50`) its buttons needed. Images draw with their own material (`vgui.wgsl`),
  ordered among the RUI runs.

Fixed on 2026-10-16: the pause menu's buttons looked focused until hovered and plain while
hovered. The globals' clock (`+0x90`) was frozen at the template's value, so every state fade
of `generic_button` stayed at its first frame (Recovered, "Instances and a frame"). The shell now
sets the clock from real time for the HUD and the menus. In `vmshot` a button now has a grey
edge, fades to an orange-red edge under the cursor and back when it leaves.
`the_system_menu_shows_two_buttons_and_focuses_under_the_cursor` checks that the fade moves
with the clock (it fails with the clock frozen).

Also on 2026-10-16: Settings opens `MiscMenu` (task "`MiscMenu`'s frame"). Its blur, cover,
vignette, logo, tab strip background and the details panel's box draw. The tabs and the
shoulder hints stop on transform opcode 11; the details panel has no text, the footer no width,
and no tab's content shows (the tab scripts are not ported).

Later on 2026-10-16 (the user asked for the full settings menu), in progress:

- Transform opcodes 11 and 12 ported (`op_basis`, `op_turn` in `src/rui/transform.rs`), checked
  bit for bit against the engine's own handlers run from `dumps/current.bin`
  (`opcodes_11_and_12_match_the_engines_handlers`). Census: 1181 of 1405 draw fully.
- `polyShape` hit tests (`poly_shape`, `within_shape` in `src/vgui.rs`), so the slanted tabs
  hit as the game's do.
- The settings menu's scripts start in `src/vgui/settings.rs` (`SettingsMenu`): tabs (titles,
  the selected one, a click switches, unused ones hidden, the tab last shown opens again), the
  details panel cleared per tab. Test `the_settings_menu_opens_on_its_tabs_and_a_click_switches_them`.
- DialogListButton (the switch rows): `ListButton` and `Menu::sync_lists`, `Menu::click` in
  `src/vgui.rs`; the shell syncs them from `ConVars` each frame and writes the ConVar a click
  picks. Not yet checked by a test.
- Found: the settings details images (`rui/menu/settings/settings_*`) are in none of this
  build's paks (host or guest); the game should draw the missing image or nothing there.
- The rows' titles and the details panel on focus: each tab's `SetupSettingsButton` and
  `SetupSettingsSlider` calls are read from its script at run time (`rows` in
  `src/vgui/settings.rs`, which compiles the script's `#if` branches for PC). Checked by the
  settings test (a row's title, the description of the row under the cursor).
- Scrolling (`_scroll_panel.gnut`): the wheel and the scroll bar's handle (Recovered, "Scroll
  panels"). Checked by the settings test (a notch, the top, a drag, a released handle).
- Sliders (`SliderControl`, Recovered, "SliderControl"): `src/vgui/slider.rs` and the slider
  part of `Menu` (`sync_sliders`, `press`, `drag`, `release`, the layout of its children).
  The Audio tab's volumes and the mic threshold draw with their bar, value and default mark,
  and a press or drag on a bar sets the ConVar. Checked by
  `sliders_follow_their_convar_and_the_cursor` and in `vmshot` (a click at a quarter of the
  master volume's bar shows 25%). `vmshot` now has the ConVars at the image's defaults.
- Fixed on the way: a RuiPanel is never the panel under the cursor (its constructor makes it
  so), and a panel whose clip rectangle is empty paints nothing (PaintTraverse `0x4c4130`);
  `menus_paint_in_zpos_order` had expected the footer's zero-width buttons to paint.
- Seen in `vmshot`, not explained: the Audio tab's subheader bars (`SubheaderBackgroundWide`,
  `ui/menu/common/menu_header_bar_wide`) draw as solid black bars. The texture is BC1, opaque
  black with a light dotted line along its bottom; how the surface blends a VGUI image is
  not recovered (`vgui.wgsl` multiplies by the draw colour, alpha blended). Compare with the
  game.
- The Mouse/Keyboard and Video tabs' bodies, which the engine makes (Recovered, "The engine's
  tab bodies"): their rows draw and act; the Video tab's switches have no choices yet (its
  constructor fills them), and the key bind list waits for Label.
- Found: VGUI's text is drawn through RUI (`drawtext_vgui`; Recovered, "VGUI's text").
- Label is done that way (`src/vgui/label.rs`, `Paint::Text`; Recovered, "VGUI's text"): the
  subheaders' text draws on every tab. The footers too: the pause menu shows Back and Dev
  Menu, each settings tab Back and Restore Defaults (`Menu::set_footer`), each button as wide
  as its text. The text measure (`Ui::text_size`, `0x2f5190`) and the colour conversion
  (`srgb_to_linear`, `0x270130`, checked bit for bit against the engine's code run from the
  dump) are ported. lurch now reads `dev_localization_files.txt` too, as the engine does
  (`DEV_MENU` is in `dev_english.txt`). Checked by `labels_draw_their_text_through_rui` and the
  system menu test (the footer's widths and places).
- Seen, not compared: a small mark over the B of the footer's Back, the Escape keycap that
  `%[B_BUTTON|ESCAPE]%` puts there in style `` `1 ``.
- The key bind list is recovered in part, not ported (Recovered, "The key bind list"): the
  action list, sections and columns, the colours, the layout of rows and columns, how the
  current keys fill in. `scripts/kb_act.lst` was copied from the guest into the host's
  `/root/r5r-live` for it.
- The Video tab's rows: their choice labels are known from the constructor (`0x9a9d30`); which
  choice shows comes from the video config through per-row code, and the resolution and
  aspect lists from the display's modes (`0x9af5b0`); not ported.
- Menu sounds (Recovered, "Menu sounds"): a button the cursor enters, a press, a switch's
  choice and a slider's change play the game's names through Miles (`Menu::sounds`, the
  shell's `MenuSound`). Checked by the system menu, settings and slider tests (the names, in
  order); not yet heard in the guest.
- The key bind list is ported (Recovered, "The key bind list"; task "Mouse/Keyboard tab"):
  rebinding works in the shell and saves to lurch's `settings.cfg`. Found on the way: lurch's
  RUI does not clip `drawtext_vgui`'s glyphs to its `clipRect` (a Label in a scrolled panel
  draws past the panel's edge); the mechanism is not traced.
- Next: the TextEntry beside the sliders, the Video tab's choices, the arrow keys, the footer
  buttons acting (Restore Defaults); then the game comparison.

Next, in order:

1. The pause menu in the game: a 1080p screenshot of R5Reloaded's to compare (the user
   starts the game), above all the buttons' edges and the cover's darkness.
2. Transform opcode 11, for the settings tabs (`tab_button_lobby`) and the shoulder hints;
   then the tabs' labels and the tab shown (`AddTab`, `_tabs.nut`), Label (VGUI's fonts) for
   the footer, and the arrow keys.
2. When the user starts the game in the guest: the prompt and the panel at 1080p (the
   cooldown, the backdrop, the shadow box over sky); and `find` on the twelve ConVars whose
   flags disagree with the game's files ("The ConVar files").

The UI pixel shader's full disassembly is on the guest at
`C:\xfer\shaders\a84403b56d2e69e3.dxbc.txt`. Two throwaway scripts help and are not in the
repo: a scan of `dumps/current.bin`'s code for RIP-relative references to an address (rel32
at each offset plus 4, plus 0, 1 or 4 bytes of immediate), and a `.pdata` lookup that follows
chained unwind info to a function's real start (the dump keeps `.pdata` at `0x2a360000`).
RTTI gives a class's bases: its locator's `+16` is the class hierarchy descriptor, whose base
class array lists each base's type descriptor. Weapon setting names by offset come from the
registration code at `0x100000` to `0x170000`:
`mov eax, offset`, a store of `ax`, then `lea rax, name`.

Files in the VPKs: the SDK's `bin\revpk.exe -unpack vpk\NAME_dir.vpk OUTDIR\` in the guest's
install unpacks one (OUTDIR must exist). `C:\xfer\vpk` holds `englishclient_frontend` and
`C:\xfer\vpkc` holds `englishclient_mp_common`, unpacked on 2026-10-14. A `.vcs` shader's
DXBC blob starts at `+0x3c` (its size at `+0x18` of the blob). `C:\xfer\shaders\dis.ps1`
disassembles every `.dxbc` in that folder. The blur's shaders are disassembled there too.

## Approach

An RUI ("Respawn UI") element is two things in the install:

- an asset of type `ui` in `ui.rpak`: its arguments (name hashes, types, offsets into the
  element's data block), their defaults, and the tables its draw calls read;
- a function of the same name exported by `paks/Win64/ui.dll`, compiled by Respawn from the
  element's source. It runs once per frame on the element's data block and calls back into
  the engine through a table of 34 functions (`0x1300ad0`) to read curves, colours and
  images and to ask for draws.

The engine side (the callbacks, the per-frame update, turning draws into quads and text,
the UI shader) is reimplemented in Rust from the image. The compiled RUI functions are run
as they are, loaded from the install's `ui.dll` the way the shell already loads the game's
Miles DLL: `ui.dll` imports nothing and is built for a fixed base, so it is mapped there
and called with the Windows x64 convention, on Windows and on x86-64 Linux alike. So every
element the game has is available once the callbacks are right, and none of its logic is
re-derived or copied.

Where the code goes:

- `src/assets/rui.rs`: the `ui` asset (and `uimg`, `font`) read from a pak.
- `src/rui/`: the RUI runtime, headless: `ui.dll` loading, the callback table, an element's
  per-frame update, its draw list (quads with atlas coordinates and colours, text runs).
  Tests run it against an install when `LURCH_R5R` is set, like `tests/assets.rs`.
- `game/src/hud.rs` and new modules: what the HUD shows and with which arguments (ported
  from the client scripts), and drawing the draw list with Bevy.

How it is checked: the runtime's pieces against the image as they are ported, and the
drawn result against screenshots of the real game in the guest (the user starts the game;
see `.claude/rules/workstation.md`). No replay gate covers the UI, so nothing here is
claimed beyond what such a comparison shows.

## Tasks

### Foundations

- [x] **Find the UI in the install.**
  `ui.rpak` (RTech stream) holds 1405 `ui` assets (version 39), 5 `uimg` atlases, 2
  `font` assets and the UI shaders; `ui_mp`, `ui_mainmenu` and `ui_sdk.rpak` hold only
  atlases. `paks/Win64/ui.dll` (PE timestamp `0x5dba2a2e`, the oracle's build) exports
  1955 functions, one per element plus `__hidden` variants. Layouts, menus, `.vfont` fonts
  and schemes are loose under `platform/resource`, the client scripts under
  `platform/scripts/vscripts` (`docs/assets.md`, The UI).
- [x] **The `ui` asset.** `src/assets/rui.rs` reads every element's blocks (layout under
  Recovered), the atlases and the palette; `lurch::assets::rpak::guid` is the engine's name
  hash. Checked by `tests/rui.rs`: `crosshair_grapple`'s arguments resolve by the names
  `mp_ability_grapple.txt` passes (`ammoFrac`, `isGrappleInRange`, `grappleInRangeTime`,
  `grappleOutOfRangeTime`, `weaponIsDisabled`, `crosshairMovementX`/`Y`), with their types.
  Open: the eighth argument (float at `+0x14`) is unnamed; the argument type numbers other
  than 3, 5 and 9 are not yet tied to the script functions that pass them.
  The defaults hold pointers to constant strings (text, image names); the pak's pointer
  descriptors say where (`Pak::pointers_in`), and each instance gets pointers to the
  element's copies of them (`Element::strings`), as the engine's relocated pak memory does.
- [x] **Run `ui.dll`.** `src/rui/code.rs` maps it section by section (raw `mmap`/`mprotect`
  syscalls on Linux, `VirtualAlloc` on Windows) and calls exports with `extern "win64"`.
  Checked: `crosshair_grapple` runs on the Linux host and its outputs match what its
  decompiled body computes (`tests/rui.rs`, with `LURCH_R5R=/root/r5r-live`).
- [ ] **The callback table.** Ported in `src/rui/api.rs`: `+0x00`, `+0x08`, `+0x10`,
  `+0x18`, `+0x20` (text layout, see Text; it returns the text's size), `+0x28` (fit),
  `+0x30`, `+0x38`, `+0x40` (sprintf), `+0x48` (format, see Localization), `+0x60`,
  `+0x68`, `+0x78` (project, Recovered "Projecting a point"; its unit test pins a point
  ahead, to the side and behind), `+0x90`, `+0xa0` to `+0xb8` (the mappings, one to four
  outputs), `+0xc8` (font), `+0xd0`. Each other slot stops the frame and names itself
  (`Stop::Api`), so an element needing it is not drawn. Next, by the census of 2026-10-13
  evening (1405 elements, 821 draw fully; the most stopped by opcode 12, 221): `+0x50`
  upper case (`0x2fb7b0`, 185), `+0x70` random (`0x2fbca0`, 57), `+0xd8` (`0x2fc4f0`).
- [ ] **The transform code.** `src/rui/transform.rs` runs opcodes 0, 1, 2, 4 to 9 and 13,
  each from its disassembly (5 to 7 for a plane topology only); any other opcode stops the
  frame (`Stop::Unported`). Opcode 10 is ported too (Recovered, "Transform opcode 10"). Still
  to port: 12 (rotation, with the engine's sine: `draw::sin_quarter_turns` is that sine), 11,
  3.
- [ ] **The per-frame update and the draw list.** `Ui::update` ports `Rui_Draw`'s set-up
  and `Ui::draws` (`src/rui/draw.rs`) the job walk for type-1 jobs: an image, its crop, the
  edge padding for anti-aliasing (`0x301320`, plane case), and the styles (`0x2fc900`, not
  nested, no hue rotation). Each other case is listed in `Draws::unported` and skipped.
  The mask path is ported (`mask_map`, from the disassembly at `0x2f98f6`). The emitter
  (`emit`, `0x2f6880`) has its nine-slice path (`nine_slice`, from the disassembly: the nine
  parts, which the crop cuts away, each part's outer anti-aliased sides, and how each axis
  of the template is scaled; docstring). Job type 2 (`shape_job`, `0x2f9d50`) is ported: a
  quad whose crop lanes carry the box as `[-1, 1]` for the shader's shape mode. The text job
  is under Text. The special image source (`0x2000`) draws as an image or a mask (Recovered,
  "The special image source and the screen blur"). Next: job types 3, 4 and 5, the
  styles of nested instances. Checked by eye in `vmshot` (the prompt's keycap and line, the
  dot); not against the game.
- [x] **Atlases.** `uimg` version 10 read (`src/assets/rui.rs`), registered into one image
  table as `0x2f39c0` does, textures uploaded (BC7 and BC1 sRGB). Fonts: see Text.
- [ ] **The UI shader.** The image mode and the tail every mode shares are ported to WGSL
  (`game/src/rui.wgsl`, a Bevy material reading this frame's style buffer, premultiplied
  blending): the 4-tap supersampling, repeat and clamp, the mask, the edge anti-aliasing,
  the colour matrix, tint, desaturation. Image bounds ride on each vertex instead of the
  `g_imgBounds` buffers. The text mode is under Text. The shape mode is ported from the
  disassembly (the disc, its ring, the two angles' half-planes, the three colours over the
  image; its distances' derivatives taken before the branch, as WGSL wants them in uniform
  flow). Not yet: video.
- [x] **Drawing in the shell.** `game/src/rui.rs`: the runtime read on a thread, one mesh
  per run of quads with one material, uploaded only when it changes, positions through the
  HUD topology in the target's pixels. The viewmodel's camera draws them (layer 3) in its
  transparent pass after the arms, ordered by each run's material; an orthographic camera of
  their own (order 2) is made only when there is no viewmodel, since each camera costs a
  whole view a frame (about 1.3 ms in the guest, 2026-10-13). The last camera hosts the
  shell's own Bevy UI: a later camera on the same target resolves its MSAA over an earlier
  camera's UI pass. `vmshot` renders it offscreen (`game/src/bin/vmshot.rs`).

### Text

Every HUD element the scripts create (`compass_flat`, `survival_player_hud_v2`, the ability
panels) draws text, so text comes before the HUD tasks.

- [x] **Fonts.** `font` version 7 read (`FontAtlas`, `Face`, `Glyph` in `src/assets/rui.rs`)
  with its R8 texture (`texture::load` reads format 53); `Ui::fonts` is the engine's font
  table by slot. Checked by `tests/rui.rs` against the running game's table in the image:
  every slot's face and atlas match, and the four font names `ui.dll` passes to `+0xc8`
  (`DefaultRegularFont`, `DefaultBoldFont`, `TitleRegularFont`, `TitleBoldFont`) land on
  faces.
- [x] **Text styles.** The style buffer's font terms (`0x2fc900`, `style` in
  `src/rui/draw.rs`), from the disassembly.
- [x] **sprintf** (`+0x40`, `src/rui/printf.rs`): C99 `vsnprintf` over the variadic slots;
  its unit test pins the formats `ui.dll` uses. `%.0f` of an exact tie rounds to even, as
  the Universal CRT does since Windows 10 2004; older Windows rounded it up.
- [x] **Layout** (`+0x20`, `0x2f55e0`, `src/rui/text.rs`): ported from the decompile, its
  compares from the disassembly. Checked only against itself (line breaks and widths from
  the font's advances, in its unit test); nothing compares it with the game yet. Embedded
  elements are placed too (Recovered, "Embedded elements").
- [ ] **The text job** (`0x2f7db0`, job type 0). The glyphs are ported from the
  disassembly (`text_job`, `glyph_quad` in `src/rui/text.rs`; behaviour under Recovered,
  "Fonts and text"). The images in the text (a box per image through the emitter, a
  nine-slice one too) and the embedded elements (Recovered, "Embedded elements") are drawn
  before the glyphs. Not modelled: the parent's colour matrix in an embedded element's
  styles. Checked by probing `compass_flat` (`playerAngles 0,37,0`: one quad for "53", 946 to 975 by
  94 to 115 px at 1080p, its texture coordinates inside both glyphs' bounds) and by eye in
  `vmshot` (the tactical panel's "7 sec"); not against the game.
- [x] **The shader's text mode** (`game/src/rui.wgsl`, `glyph`, `shadow`, `mode == 0`), from
  the full disassembly. The shell uploads the font textures as R8 and each font's glyph
  bounds (binding 5), and batches text quads by font atlas. Runs in `vmshot`: the panel's
  countdown draws, light grey with a dark edge. Not compared with the game.
- [x] **`#TOKEN` text** (`+0x48`, `0x2fb6e0`): the localization files read at start
  (`src/assets/localize.rs`, `Ui::localize`), a token found as the engine's table finds it
  (Recovered, "Localized text"). Checked by its unit tests and the panel's countdown
  (`#HUD_ABILITY_RECHARGE_REMAINING_SEC`, "%s1 sec").
- [x] **`%token%` in a string** (the layout's substitution, `0x2f4c70`): the token table
  (Recovered, "Key names in text") built by `lurch::rui::tokens::Tokens` from the shell's
  binds (`Binds::game_binds`: the key codes, and the commands as the game's default config
  binds them) and `scripts/keys_keyboard.rson`; `{a|b}`, `[a|b]`, `&` and `@` as the
  substitution reads them. Its unit test pins `%use%`, `%&use%`, a held bind and an unbound
  name. Not modelled: the entries named after keys and the engine's aliases.

### The tactical's HUD and the zipline prompt

What the user asked for on 2026-10-12: the grapple's ability panel at the bottom left of
centre, and the use prompt on a zipline, both as the game draws them.

- [ ] **`tactical_ability_hud`** (`ui.dll+0x93e80`). `game/src/rui.rs` creates it in draw
  group 7 at `HUD_Z_BASE` with the arguments `InitOffhandRui` gives a `cooldown_type ammo`
  weapon (below), the legend's colours from its character item flavour (`Loadout::character`,
  the one whose `setFile` is the legend's settings), `chargeFrac` from the grapple's clip
  and `refillRate` from its regen. Drawn in `vmshot`: the slanted box, icon, border, the
  fill, the countdown and the key hint (`%offhand1%`, the `Q` keycap). The backdrop, the
  blurred scene behind the HUD masked into the panel's shape, draws since 2026-10-14
  (`game/src/blur.rs`; Recovered, "The special image source and the screen blur"). Still
  needed: a check against the game at 1080p.
  `readyFrac`, `dryfireFrac` and `useFrac` are 0: their tracks are not ported.
- [x] **The grapple's cooldown.** (Removed since, with the grapple.) `game/src/cooldown.rs`: the grapple weapon's clip, run
  each command after movement (`run_cmds`), emptied by the script's drain when the hook
  catches and refilled by the engine's regen (Recovered, "The grapple's clip"). A grapple
  starts only with a full clip (`ammo_min_to_fire`); a press while grappling still detaches,
  as before. A respawn refills it. The crosshair's `ammoFrac` and the panel's `chargeFrac`
  read it (`RUI_TRACK_WEAPON_CLIP_AMMO_FRACTION`, taken to be the clip over its size).
  Checked by `tests/shell/cooldown.rs` (a catch with no travel costs 100, 10 s refill 100)
  and in `vmshot`; not against the game. The suit's grapple power is not what limits a
  grapple in Apex: `power_use_rate` is 0, so it stays at 100.
- [x] **The zipline prompt.** Engine code, not script (Recovered, "The use prompt
  (engine)"): `zipline_flyout` made each frame the use search finds a zipline (`flyout` in
  `game/src/rui.rs`, `Pilot::use_point`), in draw group 9 on the screen in pixels, with the
  HUD globals' view from the camera (`Globals::set_view`; the field of view's tangent is the
  shell's camera's). Its quads are moved onto the HUD's plane, which the shell draws every
  quad through. It hides with the HUD (F1). `ping` is bound to the middle mouse button as the
  game's default config binds it (`Action::Ping`, which does nothing in lurch), so "Ping"
  shows that button. `hint_display`, the prompt for every other usable, is not made: the
  test map has nothing else to use. Checked in `vmshot` beside "zipline down" against the
  user's screenshot (same parts and layout within a few pixels, at half its resolution);
  not yet at 1080p in the game.

### Crosshair and grapple

- [x] **Crosshairs from the weapon script.** `lurch::assets::script::crosshairs` reads
  `RUI_CrosshairData` (`DefaultArgs`, each `Crosshair_N` with its RUI and `Args`, bases
  merged); `game/src/rui.rs` creates the fists' and the grapple's and sets each argument from
  the value it is bound to (`weapon_value`, the engine's names at `0x1477700`; values lurch
  does not model are 0 or false). Which crosshairs show is inferred from the settings'
  names, not ported: a weapon in use shows `active_crosshair_count` from
  `rui_crosshair_index`; an offhand shows those from
  `ordnance_crosshair_always_on_start_index` on at all times. The engine's own choice is in
  the client's crosshair code (find it from the weapon settings `0x8e7869` parses).
- [x] **The grapple's crosshair.** (Removed since, with the grapple.) `ui/crosshair_grapple` runs from `ui.dll` with lurch's
  in-range answer and times, and draws over the view in place of our ring (kept for runs
  without an install). Checked in `vmshot` frames: blue and pulsing in range, faint yellow
  out of range. `ammoFrac` is the grapple's clip fraction (`cooldown.rs`); `adsFrac` (the
  eighth argument) and the crosshair movement are 0.
  `ui/crosshair_grapple_charge` (shown while the tactical is used) is not drawn yet.
- [x] **The fists' crosshair**, `ui/crosshair_dot`, through the weapon script, in place of
  our white dot (kept for runs without an install).

### HUD

- [ ] **What the HUD is made of.** From the client scripts (`cl_main_hud.nut`,
  `client/rui/cl_hud.gnut`, `pilot/cl_pilot_health_hud.gnut`, `sh_minimap.gnut`, ...): each
  RUI the HUD creates, its draw group, sort key, and the arguments set or tracked.
- [ ] **Tracks.** `RuiTrack*` binds an argument to a game value (`RUI_TRACK_*`); port the
  ones the HUD uses for values lurch has (health, shields, grapple power, ability charge).
- [ ] **Compass** (`compass_flat`).
- [ ] **Health and shields.** The panel is `survival_player_hud_v2` (`SURVIVAL_HUD_PLAYER`,
  `sh_consts.gnut`), set up by `SURVIVAL_PopulatePlayerInfoRui` (`cl_gamemode_survival.nut`):
  `playerIcon` is the character's `galleryPortrait`, `shieldFrac` the armour tiers' capacities
  over 100 with tier 3's (100) as alpha. It runs and draws with no unported step. Its draws
  come in job order: backdrop, portrait, frame, team-colour edge, then the name's text and the
  bars. The shell does not draw it. Seen in `vmshot` (2026-10-17), not explained: with `useShields`, `playerShieldFrac` 0.5 to 1 and
  `shieldFrac` set as the script does, no shield bar draws.
- [ ] **Abilities**: tactical (the grapple's charge), ultimate, passive. The ultimate's panel is
  `ability_hud` (`ultimate_ability_hud` only with the playlist's `hud_ultimate_ready_video`).
  It draws at the bottom centre, and the tactical's left of it. With `InitOffhandRui`'s
  arguments both draw with no unported step (`ultimate_ability_hud` stops on job type 3).
- [ ] **Weapon and ammo panel** for the fists.
- [ ] **Minimap.** The test map has no overview image; decide what it shows.

### Menus: the pause menu and the settings menu

What the user asked for on 2026-10-13: Escape in a match opens the game's in-match menu
(`SystemMenu`) with its two buttons, Settings and Leave Match, and Settings opens the
game's whole settings menu (`MiscMenu`), 1:1: every tab, every setting, each backed by its
ConVar whether lurch does anything with it or not (Close Deathbox Menu on Damage, for
instance, is a ConVar and a working switch that changes nothing). Leave Match does nothing
for now (the user's choice; the game opens a confirm dialog that leaves). Everything the
menus show is listed under Recovered, "The pause and settings menus"; the tasks below are
in order.

R5Reloaded loads its menus from `platform/scripts/resource/ui/menus/` (`_menus.nut`,
`AddMenu`); the copy under `platform/resource/ui/menus/` is an older one nothing loads. The
templates a layout names with `InheritProperties`, and the child groups
(`childGroupAlways`), are in `platform/resource/basemodui_scheme.res`.

Groundwork:

- [x] **Inventory.** Every menu, tab, row, label token, ConVar, option list and the
  ConVar's image default: Recovered, "The pause and settings menus".
- [x] **`tools/convars.py`.** Lists the image's ConVars (name, default, live value,
  flags, range) by their vtable. Nine of the menu's ConVars are not in the image: R5Reloaded
  registers them (Recovered, "The ConVar files"). `gameCursor_velocity` is the image's
  `gameCursor_Velocity`.
- [x] **ConVars in the shell.** Done 2026-10-14: `game/src/convar.rs` (`ConVars`,
  `ConVarPlugin`). Its 85 ConVars are the inventory's, with the image's default, flags and
  range, or R5Reloaded's for nine. Values are set as the engine sets them, from a string, a
  float or an int. Files and saving follow the game (Recovered, "The ConVar files"). The user
  chose (2026-10-14) that lurch keeps its own `settings.cfg` and `profile.cfg` next to
  `lurch.cfg`. On the first run, with neither there, it reads the game's from Saved Games and
  writes them as its own; it never writes the game's. Scripted runs (`--script`, `vmshot`)
  read and write nothing. `tests/shell/convar.rs` checks the setters, the format, the save
  rule and the first run. On the guest, with the user's own files, every line both had came
  out byte for byte and in the same order (120 in `settings.cfg`, 57 in `profile.cfg`).
- [x] **The ConVars lurch acts on.** Done 2026-10-14 (`ConVars::apply`, `act` in
  `game/src/convar.rs`). The user decided: the saved files win over `lurch.cfg`, and only a
  flag on the command line itself (`Config::cli`) wins over them.
  - Applied: `mouse_sensitivity`, `m_invert_pitch` (`Look::invert`), `cl_fovScale`,
    `player_setting_autosprint` (1 on; modes 2 and 3 are not modelled and count as off).
  - `fps_max` through the engine's cap (`limiter::engine_cap`, Recovered, "The frame cap"),
    the monitor's refresh from Bevy.
  - The volumes: `sound_volume` as Miles' master volume, the other five ×100 as their
    controllers.
  - The key binds: the movement and ping commands of `settings.cfg`'s `bind_US_standard`
    lines replace lurch's, by the engine's key names (`binds.rs`, `KEY_NAMES`, `0x1309708`).
    lurch's own actions (respawn, spots, HUD) stay. The wheel's binds give `wheel_up` and
    `wheel_down`.
  - Taken again whenever the settings change.
  - Not modelled: held binds (`bind_held_US_standard`), `m_acceleration`, the zoom scalars,
    the voice's focus muting. The prompts' key hints take the binds at start only.
  - Checked by `tests/shell/convar.rs` (the command-line rule, binds, the cap); not in a
    window yet.

VGUI, the engine's panels the menus are made of:

- [x] **Layout files.** Done 2026-10-14 (Recovered, "KeyValues and the layout files").
  `src/assets/keyvalues.rs` parses KeyValues with the engine's tokenizer and evaluates
  conditions with its grammar and PC symbols; `src/assets/vgui.rs` loads `Scheme` (templates
  resolved) and `load` builds `Panel`s: own keys, then the template's missing ones, children
  from an EditablePanel's blocks, a CNestedPanel's `controlSettingsFile` and a button's seven
  `childGroup*` keys. The Mouse/Keyboard and Video tabs' content files are commented out in
  `settings.res`; their engine panels fill them (their own tasks).
  - Not modelled: `#base`/`#include` (only `ingame_mp.menu` has one), a value's int or float
    type, the `$CVAR_` symbols, a second block for a panel already made (replaces its
    settings here).
  - The scheme's two lookups (`InheritableProperties`, `ButtonChildGroups` by name) are read
    from how they are used, not decompiled.
- [x] **Layout.** Done 2026-10-14 (Recovered, "Layout and Solve"): `src/vgui.rs`, `layout`
  turns the panel tree into `Placed` panels (position, size, `zpos`, `visible`, `clip`, pin,
  then the absolute position and clip rectangle Solve gives). Checked by a unit test and by
  `menus_lay_out_as_vpanel_solves_them` (the pause menu's buttons 16 below the centre and 8
  apart; the Gameplay tab's rows from (160, 128), 2 apart).
  - Not modelled: `AutoResize` and its offsets (but a slider's; Recovered, "SliderControl"),
    title-safe insets, insets and minimum sizes, a scheme's own proportional panel, the
    default size of a panel without `wide`/`tall` (0 here; a new panel is 64 × 24,
    `0x4c2d50`, until `auto_wide_tocontents` sizes it). Every panel counts as proportional;
    where the menus are set so was not traced.
  - The steady state is solved: VPanel's Solve reads a sibling where the last frame left it,
    so the engine needs a frame or two to settle a pin to a later sibling.
- Panel kinds (split 2026-10-14; Recovered, "RuiPanel and RuiButton"):
  - [x] **RuiPanel**: the element `rui` names, `clipRui`, `ruiArgs` by their KeyValues type,
    and what paint sets each frame (resolution, topology, `actualRes`, `clipRect`). Done
    2026-10-14: `element`, `create_rui` and `paint_rui` in `src/vgui.rs`, the value types in
    `keyvalues::kind`; `menu_panels_make_their_elements_with_their_arguments` in
    `tests/rui.rs`. Not drawn yet: that waits for "Paint order" and the menus in the shell.
  - [x] **RuiButton**: as RuiPanel, plus `buttonText` from the label and the state arguments
    (`isDisabled`, `isFocused`, `isSelected`, `isLocked`, `isNew`) on it and on its Always
    group's RUI children; `behave_as_label`, `ruiDefaultHeight`, `ruiFont`. Done 2026-10-14
    as functions (`label_text`, `paint_button_text`, `STATE_ARGS`, `set_state`), checked by
    `buttons_take_their_label_and_states`. When the states change belongs to "Input". Not
    modelled: `ruiDefaultHeight` and `ruiFont`, which size a label-like button's text for
    `auto_wide_tocontents` (with "Label").
  - [x] **ImagePanel**: `image`, `drawColor`, `scaleImage`. Done 2026-10-14 as paints
    (`Paint::Fill`, `Paint::Image` from `paint_list` in `src/vgui.rs`): the menus' images are
    the textures `texture/NAME.rpak` in `common_early.rpak`. Not modelled: tiling, rotation,
    frames, `scaleAmount`, an image drawn at its own size (no menu image is), scheme colour
    names. Not drawn by the shell yet.
  - [x] **Label**: the scheme's fonts, `fgcolor_override`, `textAlignment`, `allcaps`,
    `auto_wide_tocontents`. Done 2026-10-16 through TextImage's RUI path (Recovered, "VGUI's
    text"): `src/vgui/label.rs`, drawn by `Menu::draw` as `drawtext_vgui`; a RuiButton with
    `behave_as_label` and `auto_wide_tocontents` sized as `0x939100` sizes it. Checked by
    `labels_draw_their_text_through_rui`, `colours_go_from_srgb_to_linear_as_the_engine_does`
    and `a_label_places_its_text_by_alignment_and_inset`. Not modelled: `wrap`, `centerwrap`,
    `^` colour codes, `associate`, the disabled look.
  - [x] **Paint order**: parents before children, children by `zpos`; what clips a paint.
    Done 2026-10-14: `paint_list`, checked by `panels_paint_by_zpos_then_file_order` and
    `menus_paint_in_zpos_order`. Assumed, not traced: a queued RUI (`0x71ff70`) draws where
    its panel paints, between the surface's own draws.
- Input (split 2026-10-14; Recovered, "Input"):
  - [x] **The panel under the cursor and the button states.** `panel_at`, `focused`,
    `unfocused`, `NEW_BUTTON` in `src/vgui.rs`, checked by
    `the_cursor_finds_the_topmost_panel_and_buttons_change_state`. Not modelled: `polyShape`
    hit tests (the settings tabs have one).
  - [ ] **In the shell**: a cursor while a menu is open, focus under it, clicks,
    `navUp`/`navDown` with the arrow keys, Escape as navigate back, the wheel over a scroll
    panel. No usercmd is made while a menu is open, as now while paused. In part, 2026-10-14:
    the cursor (shown while paused, put at the centre on opening), focus under it, a click on
    a button, Escape opening and closing (`cmd.rs`, `pause_input`; `menu_cursor` and `draw` in
    `rui.rs`). Open: the arrow keys and `navUp`/`navDown`, the wheel, a keyboard focus.
    Script steps `menu`, `cursor X Y` and `click` drive it for `vmshot`.
- [x] **Menu sounds** through Miles: `UI_Menu_Focus`, `UI_Menu_Accept`,
  `UI_Menu_Focus_Large`, `UI_Menu_SettingsTab_Select`, and what a menu plays on opening and
  closing (`_menus.nut`). Done 2026-10-16 (Recovered, "Menu sounds"; `Menu::sounds` in
  `src/vgui.rs`, played by `game/src/audio.rs`), checked by the menu tests. Neither menu
  plays a sound on opening or closing in the scripts read. Not modelled: the keyboard's
  sounds (a button's keys, `0x9484d0`, among them `UI_Menu_Back`), the tabs' shoulder keys
  (`UI_Menu_ApexTab_Select`, `_tabs.nut`), a slider's arrow keys.

The RUI the menus use (census of 2026-10-13: 10 of the 19 elements run and draw fully):

- [x] **`+0x50` upper case** (`0x2fb7b0`): `generic_button`, `tab_button_lobby`,
  `generic_tooltip`, `keybindlist_overlay` stop on it. Done 2026-10-14 (`upper`, `decode` in
  `src/rui/api.rs`; Recovered, "The callback table"). Census: 1002 of 1405 elements run and
  draw fully (872 before). Of the menus' elements only `tab_button_lobby` still stops (opcode
  11).
- [x] **The blur behind a menu**: the special image source (`0x2000`, `0x2f7c50`) that
  `screen_blur` and `tabs_background` draw (and the tactical panel's backdrop), and the
  blurred copy of the scene it reads. Done 2026-10-14 (Recovered, "The special image source
  and the screen blur"). Both elements run and draw fully in the census. A menu's own camera
  setup (which camera's frame the blur reads while a menu is open) is decided with the menus.
- [ ] **Transform opcodes 11 and 12**: `shoulder_navigation_shortcut_angle`, `basic_image`.

The pause menu:

- [ ] **`SystemMenu` on Escape** (`system.menu`, `system.res`, `menu_system.nut`). Drawn
  2026-10-14 (`Menu`, `system_menu` in `src/vgui.rs`, checked by
  `the_system_menu_shows_two_buttons_and_focuses_under_the_cursor`; the shell's draw in
  `rui.rs`): the blur, the cover, `#SETTINGS` and `#LEAVE_MATCH` on `generic_button`, the other
  buttons hidden, the hovered one focused. Seen in `vmshot` on the host (960 × 540): the cover
  halves the scene's brightness (sky 140, 178, 217 to 67, 87, 108); the unfocused buttons have
  a grey edge, the focused one an orange-red edge (white and orange the other way round
  until 2026-10-16, when the clock was frozen). A click on a button closes the menu, then
  Settings opens `MiscMenu` (2026-10-16); Leave Match does nothing. Open: the footer is not
  drawn (its buttons have no width until Label). Not compared with the game. Blur
  (`ScreenFrame`, `ui/screen_blur`), `Cover` (`vgui/HUD/white`, black at alpha 200, twice the
  screen, centred), `SystemPanel` with `Button0` `#SETTINGS` and `Button1` `#LEAVE_MATCH`
  (`ui/generic_button`, 376 × 60, the first 16 below the centre, then 8 apart), `Button2` to
  `Button6` hidden (an empty label hides a button), `DataCenter` empty in a match. The cursor
  moves to the screen's centre on opening. Escape again closes it (`OnSystemMenu_NavigateBack`);
  a button closes it before acting (`OnButton_Activate`). Settings opens `MiscMenu`;
  Leave Match does nothing.
- [ ] **Footer buttons** (`footer_buttons.res`, `_footer.nut`, `LeftRuiFooterButton`):
  the pause menu's `#B_BUTTON_BACK`, the settings menu's `#B_BUTTON_CLOSE`. Drawn 2026-10-16
  (`Menu::set_footer`): `UpdateFooterOptions` takes the top active panel's options (a tab's
  body over `SettingsPanel`, whose Close never shows on PC while a tab is up), with the
  mouse their mouse labels. Pause menu: Back, Dev Menu (`ShouldShowDevMenu` is true outside
  the lobby). Each tab: Back, Restore Defaults (`#FOOTER_CHOICE_HINT` has no mouse label).
  Open: a click on them (Back navigates back; Dev Menu, Restore Defaults and their dialogs
  are not made), the Audio and Video tabs' Apply once a setting changed.

The settings menu:

- [ ] **`MiscMenu`'s frame** (`misc.menu`, `menu_misc.nut`): blur, `Vignette`
  (`rui/menu/common/menu_vignette`), `Logo` (`ui/tab_logo`), `MatchmakingStatus`,
  `ToolTip`, `ButtonTooltip`, footer; `SettingsPanel` (`SettingsPanelFull`, `settings.res`).
  In part, 2026-10-16: `SystemMenu`'s Settings opens it (`OnButton_Activate` closes
  `SystemMenu`, then `OpenSettingsMenu` advances to `MiscMenu`), with `SettingsPanel` shown as
  `OnMiscMenu_Open` does (`misc_menu` in `src/vgui.rs`, checked by
  `the_settings_menu_shows_its_settings_panel`; `MenuOpen` names the menu on top in the
  shell). Escape closes it back to the game, as `CloseAllMenus` and its own navigate-back
  both end there in a match. Seen in `vmshot`: the blur, cover, vignette, logo, the tab
  strip's background and the details panel's empty box. Open: `MatchmakingStatus` and the
  unused footer buttons are not hidden as the scripts hide them; nothing of the menu acts on a
  click.
- [ ] **Tabs** (`tabs_settings.res`, `_tabs.nut`, `lobby_panel_settings.nut`): `#HUD`,
  `#MOUSE_KEYBOARD`, `#CONTROLLER`, `#VIDEO`, `#AUDIO` on `ui/tab_button_lobby` over
  `ui/tabs_background`, the shoulder hints (`ui/shoulder_navigation_shortcut_angle`), the keys
  that switch tabs, `UI_Menu_SettingsTab_Select`; the tab last shown opens again.
- [ ] **Details panel** (`ui/settings_details`): `selectionText`, `descText`, `detailImage`
  (the tab's `rui/menu/settings/settings_*` with nothing focused), `showCbInfo`.
- [ ] **Switch rows** (`SwitchButton`: `ui/settings_base_button`): `ChoiceButtonAlways`
  (two `ui/settings_choice_button`) or `MultiChoiceButtonAlways` (two
  `ui/settings_change_button` around `ui/settings_multichoice_value`), the `list` of label
  and value, the ConVar written on a change, `nonDefaultColor` off the default.
- Slider rows (split 2026-10-16):
  - [x] **SliderControl** (an engine class, Recovered "SliderControl"): its children from
    `SliderControl.res`, `conCommand`, `minValue`, `maxValue`, `stepSize`, the bar, the value
    label, the default's mark, the highlight, a press and a drag. Done 2026-10-16
    (`src/vgui/slider.rs`, `Menu::sync_sliders`, `press`, `drag`, `release`); checked by
    `sliders_follow_their_convar_and_the_cursor`. Not modelled: the arrow keys (`0x94f160`).
    `UI_Menu_Accept` on a change is done with "Menu sounds".
  - [ ] **The `TextEntry` beside a slider** (`SliderControlTextEntrySmall`,
    `showConVarAsFloat`): the Mouse/Keyboard tab's sensitivities and the ADS menu.
- [x] **Scrolling** (`ScrollFrame`, `ScrollBar` `ui/survival_scroll_bar`,
  `_scroll_panel.gnut`): the Gameplay tab's content is 1660 tall in an 836 frame. Done
  2026-10-16 (`SettingsMenu::scroll`, `wheel`, `drag`; Recovered, "Scroll panels"), checked by
  the settings test. Not modelled: scrolling to the focused row, which the script does only
  without the game cursor (`gameCursor_ModeActive` 0, or 2 with a gamepad).
- [ ] **Subheaders**: `SubheaderBackgroundWide` (`ui/menu/common/menu_header_bar_wide`),
  `SubheaderText`. The text draws (2026-10-16, Label). Open: the bar draws solid black here
  (its texture is opaque black with a light line along its bottom; how the surface blends a
  VGUI image is not recovered); compare with the game.
- [ ] **Gameplay tab** (`#HUD`; `hud_options.res`, `panel_hud_options.nut`).
- [ ] **Mouse/Keyboard tab** (`controls_pc.res`, `panel_controls_pc.nut`; the key bind list's
  recovered part: Recovered, "The key bind list"), with the ADS
  sensitivity menu (`controls_ads_pc.menu`, `ads_controls_pc.res`) and the key bind list:
  an engine panel (`CreateKeyBindingPanel`, string `0x141c888`; `listpanel_keybindlist`
  `0x149e798`; the action list `scripts/kb_act.lst`, `0x149ebd0`; `ui/keybindlist_overlay`,
  `ui/keybindlist_message`). A new bind changes the shell's binds.
  In part, 2026-10-16: the tab's body is made as the engine makes it (`SettingsMenu::load`;
  Recovered, "The engine's tab bodies"): the sensitivity slider, the ADS menu's button and the
  three switches draw and act. Not yet: the TextEntry beside the slider. Its `background_keybindings`
  (`ui/basic_image` with no `basicImage`) draws nothing here, as the image job skips an empty
  image name; compare with the game.
  The key bind list, later on 2026-10-16 (Recovered, "The key bind list"; `src/vgui/keybinds.rs`,
  `SettingsMenu::list_*`, the shell's `KeyTrap`): its sections and items from `kb_act.lst`,
  filled in from `settings.cfg`'s binds when the tab shows; a click on a key column captures
  the next key or button (Escape cancels), a right click clears it, Delete clears the item last
  captured into; the binds change as the engine's commands change them, the shell's binds and
  the key names in text follow, and hiding the tab saves `settings.cfg`. Checked by
  `the_list_fills_in_and_binds_as_the_panel_does`,
  `the_key_bind_list_shows_the_binds_and_captures_a_new_key` and in `vmshot` (a capture, then
  the key's keycap in its column). Not yet: the scroll bar's look, the bind messages
  (`KeyBindMessage`), restoring the defaults, the text clipped at the list's edges.
- [ ] **Controller tab** (`controls.res`, `panel_controls_gamepad.nut`), with
  `GamepadLayoutMenu` (`gamepadlayout.menu`) and the advanced look menu
  (`controls_advanced_look.menu`, `advanced_look_controls.res`). ConVars only: lurch reads
  no gamepad.
- [ ] **Video tab**: an engine panel, `VideoOptionsPanel` (`CreateVideoOptionsPanel`,
  string `0x141c958`; its rows' names and option labels at `0x14a1498` to `0x14a1c00`), laid
  out by `video.res`. Recover each row's options and ConVar from its code; apply and discard
  (`uiGlobal.videoSettingsChanged`, `DiscardVideoSettingsDialog`). In part, 2026-10-16: the
  body is made from `video.res` (Recovered, "The engine's tab bodies"); its rows draw with their
  titles and the sliders act, but the switches' choices, which the constructor fills, are
  empty.
- [ ] **Audio tab** (`audio.res`, `panel_sound.nut`), with discard
  (`uiGlobal.SoundSettingsChanged`, `DiscardAudioSettingsDialog`).
- [ ] **Saving on close** (`OnSettingsPanel_Hide`: `SaveSettingsConVars` for each tab) and
  the confirm dialog the discards use (`confirm_dialog.menu`).
- [ ] **Checked against the game**: each menu and tab beside a 1080p screenshot of
  R5Reloaded in the guest (the user starts it), rendered by `vmshot` with a script that
  presses Escape.

## Recovered

- `docs/ui-elements.md`: the RUI side. The `ui` asset, a frame, the callbacks, images, fonts and
  text, transforms, and the elements ported so far.
- `docs/ui-menus.md`: the VGUI side. The pause and settings menus, ConVar files, layout, buttons,
  input, sounds, the key bind list and sliders.
