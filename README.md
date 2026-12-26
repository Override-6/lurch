# lurch: an Apex Legends movement trainer

Practise the movement of Apex Legends, from the slide jump to the neo strafe, in a small game
built for nothing else. It shows which key to press and when, times every input, tells you what
cost you speed, and lets you rewind to see it.

**[Play it in your browser](https://override-6.github.io/lurch/)**, or build it for your computer
to have Wraith's arms, her kunai and the textures too.

The movement underneath is not an imitation. It is the game's own, reimplemented in Rust and
checked against recordings of the real engine, position and velocity, bit for bit
([Fidelity reached](#fidelity-reached)).

## Credits

lurch is the work of **[wranglermz1](https://github.com/wranglermz1)**:
**[wranglermz1/lurch](https://github.com/wranglermz1/lurch)**. The reverse engineering, the movement
simulation, the replay gates that prove it, the recordings and the game shell are theirs, and
this trainer would not exist without them. Their video of it:

[![Watch the video](https://img.youtube.com/vi/ferqeYzkhUE/maxresdefault.jpg)](https://www.youtube.com/watch?v=ferqeYzkhUE)

This fork adds the trainer (lessons, coach, rewind, key drill), the web page, and the hull swept as a
capsule. It leaves out the grapple.

lurch is based on [R5Reloaded](https://r5reloaded.com), the community-run Season 3 build of Apex
Legends: the reference every number is checked against, and where the arms, sounds and textures
are read from, in your own install.

lurch is not affiliated with or endorsed by Electronic Arts, Respawn Entertainment or the
R5Reloaded team. Apex Legends is a trademark of Electronic Arts.

## What you can practise

| Level | Lessons |
|---|---|
| Basics | Slide jump, Slide hop, Air strafe |
| Core tech | Tap strafe 90, Momentum shift, Wallbounce |
| Advanced | Superglide, Sideways superglide, Ras strafe, Neo strafe |
| Expert | Superglide tap strafe, Wallbounce tap strafe, Superglide neo strafe, Superjump, Neo strafe, both sides |
| Playground | Free run |

- **Three ways to practise.** Step by step: time stops until you press the right key. Timed: every
  key is graded against an ideal run. Free: move as you like, still measured.
- **Loops.** The moves you travel or dodge by go on lap after lap until you stop.
- **Remarks.** Milliseconds lost, keys too early or too late, speed kept or bled.
- **Rewind.** Up to two minutes, forwards and backwards, in first person, third person or with a
  free camera, with contacts and trajectory drawn.
- **Key drill.** The inputs alone, in rhythm, with nobody to steer.
- **Time and frame rate.** Slow time down to a stop. Cap the frame rate from 30 to 300: as in Apex,
  it changes the movement.
- **Your keyboard.** Labels follow its layout, and any key, mouse button or wheel turn can be bound.

A lesson claims no more than what the simulation does: the ideal run is a scripted player in it.
The neo strafe's keys come from players' descriptions, which disagree; that the loop ends about
where it began, with the view still, is the simulation's own answer to them.

Lessons, the chains they share and their maps are text files. `trainer/course/README.md` says how to
change them or add your own, in `~/.config/lurch/course/`, without building.

## Play

### In a browser

Open the [page](https://override-6.github.io/lurch/). Chrome or Edge in fullscreen is best: there,
Ctrl + W stays in the game while you crouch and run. To build it yourself:

`game/web/build.sh` builds the trainer as a page into `game/target/web`, and `game/web/play.sh`
serves it on this computer and opens it in Chrome. It needs
`rustup target add wasm32-unknown-unknown` and the `wasm-bindgen` CLI at the version in
`game/Cargo.lock`.

- It draws on the graphics card: with WebGPU where the browser has it, else with WebGL2.
  `?draw=webgl2` in the address asks for the second. Chrome leaves WebGPU off on many Linux
  machines; `play.sh` turns it on, in a profile of its own.
- Frames are called at the player's FPS cap, not at the screen's refresh, since the movement
  depends on it. A cap the computer cannot reach runs at what it can; the panel shows both.
- Settings and best scores are kept in the browser's storage for the page.
- The arms, the knife and the guns there are this project's own, with moves of their own; keys 1, 2
  and 3 take the Flatline, the Peacekeeper and the knife. The two guns fire, kick and reload by the
  game's numbers (`game/assets/guns/`).
- Not in the page: everything read from the install (Wraith's arms, heirlooms, textures, sounds,
  the game's own UI), and lessons of your own.

### On your computer

You need Rust 1.95 or later (`rustup`) and, on Debian or Ubuntu, Bevy's system packages:

    sudo apt install g++ pkg-config libx11-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-0 \
      libxcursor1 libxrandr2 libxi6 libx11-xcb1 libvulkan1 mesa-vulkan-drivers

Then:

    cd game
    cargo run --release -- --r5r "C:\Program Files\R5Reloaded\R5R Library\LIVE"

`--r5r` is the folder of your R5Reloaded install that holds `r5apex.exe`. Without it the game asks
once, and keeps the answer in `lurch.cfg` beside the executable. With no install it runs all the
same, with this project's own arms and guns and without textures and sounds. Build 5dba2a2f-02ae8471 is the one checked; another loads
with a warning, and its RTech paks do not load. Sound plays through the game's own Miles library, so
only on Windows.

`lurch-game --help` lists the other flags. `--classic` opens the plain shell on the test map in place
of the trainer. Settings and best scores are in `~/.config/lurch/trainer.cfg`.

To build the Windows executable on Linux:

    rustup target add x86_64-pc-windows-gnu        # needs mingw-w64
    cd game && cargo build --release --target x86_64-pc-windows-gnu

## Work on it

    cargo test --release

This replays every recording in `traces/` through the simulation and needs neither the game nor an
install. `trainer/` and `game/` have their own tests: run the same command in each.

`.github/workflows/web.yml` runs all three on every push and pull request, then, on `main`, builds
the page and publishes it on GitHub Pages.

The code is in three parts:

- `src/`: the movement simulation and the gates that check it. Rust's standard library only.
- `trainer/`: the trainer without a window. It reaches the outside only through the traits in
  `trainer/src/ports.rs`.
- `game/`: the Bevy shell that draws, listens and plays sound, for the desktop and the browser.

### Reverse engineering and recording

Not needed to play or to run the tests.

- Decompiling (`tools/dec.sh`) needs Ghidra 12.x with a JDK 21 or later, and the oracle
  image: a full in-memory dump of R5Reloaded's `r5apex.exe`, build 5dba2a2f-02ae8471, at
  `dumps/current.bin`. The image is not distributed; `tools/sect.py` checks that a dump is
  complete and in the clear. `docs/ground-truth.md` lists the sources.
- Recording new traces needs R5Reloaded running in a Windows VM with the capture DLL injected
  (`docs/capture.md`). `docs/setup.md` describes the workstation it was built on.

## Definition of done

"1:1" is a number, not a feel. A recorded input stream replayed through our simulation
produces the same per-tick origin and velocity as the real engine, inside a stated
tolerance. Without a gate that checks it, no fidelity claim is made.

The oracle is the game's own code, not gameplay footage. R5Reloaded ships without
anti-cheat, so the movement function can be hooked in-process and called with synthetic
state, then diffed against ours. Build 5dba2a2f-02ae8471; `docs/ground-truth.md` lists
the sources.

## Fidelity reached

`cargo test` replays every recording two ways, and both must be bit-exact on origin,
velocity and all 146 modelled player fields:

- call by call, each call starting from the oracle's state;
- chained, the simulation carrying its own state from call to call for whole recordings.
  Where something outside movement changes the player between calls (a server update of
  the networked sprint timestamps, a restored fall speed), the chain takes those fields
  from the oracle and goes on.

Both pass again on the built-in pilot settings (`src/sim/pilot.rs`). A third run takes
nothing from the oracle but each command and the clock: a pilot spawned where the
recording starts, move data built from the command (`src/sim/setup.rs`). It is bit-exact
on origin and velocity for every recording, taking a mantle's animation root motion from
the recording as it takes collision.

Recordings: walking, turning, sliding and seeded random input over World's Edge terrain;
wall climbs there (walking, sprinting, ducking off, releasing, jumping off); on
mp_rr_arena_empty jumps, sprint jumps, bunny hops, lurch, tap strafe, air turning, crouch,
crouch jump, air duck, slide, slide hop, slide jump, mantles (sprinting at a chest-high
wall, and at the end of a wall climb); and seeded random input (`tools/fuzz.py`). The
camera's lag behind a step up or ground snap is ported and exact. Out of the mantle
animation's root motion, only types 3 and 5 are recorded (`src/sim/rootmotion.rs`).
Ziplines are ported from the image but not recorded, so unverified.

Melee: the push a punch on the ground gives with no target (`0x826540`) is ported from the
image, and the shell starts the attack on the attack button with the fists out and plays the
melee weapon's attack activity (`docs/oracle.md`, Melee). No recording holds a punch: the gates
only check the push stays zero, and the lunge's fields cleared, without one. The lunge toward a
target, the blow's trace and the knockback it gives are ported but not recorded.

Camera: what the movement call keeps for the view (sprint tilt, view punch springs, fall
speed, sprint transition times, eye height through a duck) is among those fields, and so
is what the view setup updates once a frame between calls (slide tilt, FOV ease, the blend
onto the climbing arms), checked from each call's output to the next call's input. View kicks draw from the command's
random seed, which the recordings lack; the replay checks the kick lands on the same call
and takes the oracle's punch. `docs/camera.md`.

Sound and animation: the fields include the footstep timer, landing and sprint-blend
bookkeeping, a mantle's gun flag, and the climbing arms with their view-offset entity, whose
wall ray is matched against each recording's trace log. The cues movement raises
(footsteps, jumps, landings, crouch, slide boost, sprint end, and the zipline callbacks once a
zipline is recorded) must fall on the calls where the oracle acted. The layers built on them
run outside movement and are not checked against the oracle: the sound names, played through
the game's own Miles, the fists' viewmodel (weapon logic, sequence transitions, overlay
layers, bone setup in the studio library's float forms), and the first-person proxy's arms
through a mantle and a wall climb with the view they carry, all read from the user's
R5Reloaded install at run time with the arms' textures (`docs/assets.md`). The body has no
sequences loaded yet. `docs/feedback.md`.

Collision: `src/world.rs` sweeps the hull against triangles (in memory, or a HAVM `.mesh`).
The hull is an upright capsule as wide as its box, as in Apex Legends' own engine: every hull
ray recorded from the R5Reloaded build says so.
Every mp_rr_arena_empty recording also replays chained with our own collision against its
floor, exact to `TOL`, and the sweeps that end on two straight edges of
mp_rr_desertlands_64k_x_64k end in the same place against an edge of ours (to 0.002 units on
a prop's edge, 0.02 on the terrain's). No mesh exists for any R5Reloaded map, so collision
beyond a flat floor and those edges is unverified. `tests/testmap.rs` drives a pilot over the test map's steps, ramps,
walls and hill and holds it to the limits its settings set (no fidelity claim). The test
map's props lane (loot bin, cargo containers, the Thunderdome barrier, rocks, a fence) is
read from the install and collides with its drawn triangles, not the models' own collision.

## Approach

The engine is Source-derived, so the base layer is known ground: trace-and-clip player
move, a bump loop with velocity clipping, step-up, the 2-unit ground snap. That layer is
written from the published Source behaviour. Ground and air acceleration are not Source's,
and neither are the Respawn additions (lurch, slide, traversal, wall climb); those are
recovered from the binary.

Collision is a swept hull against level geometry, not a rigid-body solver. A constraint
solver smears exactly the artefacts that make the movement feel the way it does.

One movement step per usercmd, with dt taken from that usercmd's frametime: there is no
fixed movement tick (`docs/oracle.md`). Deterministic, f32 to match the game. Input
arrives as a usercmd with per-command button edges, not polled held state: a scroll-wheel
tap strafe is a press and release inside one command, which is what caps the tap rate.

The lurch crate stays headless: no renderer, no engine, no window. The game shell in `game/`
(Bevy) drives it, one command per rendered frame, and makes no fidelity claim of its own.

The first-person arms, their animation and the movement sounds are the game's own, read
from the user's R5Reloaded install when the shell starts; none of it is kept in this
repository (`docs/assets.md`).

The game's own UI is being brought in the same way: the HUD, the crosshairs and the
settings menu, run from the install's RUI assets and the compiled RUI code in `ui.dll`
(`docs/ui.md` holds the plan and its progress).

Not goals: rendering beyond a flat-shaded map, the first-person arms, the heirloom melee
viewmodels (`--heirloom`, `docs/assets.md`) and the UI; weapons beyond the fists, abilities, legends' kits; other Apex models and game assets; map loading
beyond collision; game modes, menus other than settings, anything that is not practising
movement. Deferred, not refused: multiplayer and our own models
(`docs/game-shell-plan.md` section 8).

## Layout

    src/              the lurch crate: trace parser, movement step, replay, test map, sound,
                      animation
    src/assets/       the game's files, read from an R5Reloaded install (docs/assets.md)
    src/sim/          movement, one function per oracle function (docs/oracle.md)
    src/bin/          replay, chain, call, fields, inspect, cues, traces, ltrconv, rootmotion
                      (mantle root motion out of recordings, into src/sim/rootmotion.rs),
                      assets (what an install holds), unzstd
    tests/oracle.rs   the replay gates; tests/frame.rs and tests/testmap.rs the camera
                      and the test map
    trainer/          the trainer's lessons, coach and rewind, without a shell; its own workspace
    trainer/course/   the lessons, chains and yards, as data
    game/web/         the web page: its build, its start and a launcher for Chrome
    game/             the Bevy game shell; its own workspace, root cargo test never builds it
    traces/           recorded oracle traces (lurchtr4); `cargo test` gates on them
    traces/local/     recordings kept off git (none now); gated when present
    traces/pending/   recordings of mechanics not ported yet; `cargo test -- --ignored`
    capture/          lurchcap3.dll + inject.exe (guest, mingw), drain and drive (host); `make`
    dumps/            where the oracle image goes (dumps/current.bin, gitignored)
    ref/              HAVM's extracted convar values and datamap offsets, retail build
    tools/            see below
    docs/oracle.md    recovered entry points, layouts and settings for the oracle build
    docs/feedback.md  how the oracle answers movement with sound and animation
    docs/assets.md    the game's files the shell reads from an install, and how
    docs/camera.md    the camera's answer to movement, recovered; what is ported and gated
    docs/game-shell-plan.md  the Bevy game shell plan (roadmap item 2) and its status
    docs/game-shell-milestones.md  its milestones, step by step
    docs/ui-elements.md, docs/ui-menus.md  what is recovered about the HUD and the menus
    docs/ground-truth.md  where the ground truth comes from
    docs/setup.md     where sessions run, and setting up a cloud session
    docs/capture.md   recording on the guest
    docs/maps.md      getting R5Reloaded map collision into a mesh
    docs/roadmap.md   order of work
    CLAUDE.md         rules for Claude; .claude/rules/ adds rules by area
    .claude/settings.json  the SessionStart hook and the project's plugins

Tools run from the repo root:

    tools/dump.sh         dump the running game into dumps/current.bin (workstation)
    tools/sect.py         is a dump complete and in the clear?
    tools/rtti.py         resolve a class name to its vtable and vfunc RVAs
    tools/dec.sh          decompile oracle functions by RVA (Ghidra headless)
    tools/decomp.sh       the same with Ghidra's decompiler built from source, no install
    tools/annotate.py     name ConVars, settings and constants in dec.sh output
    tools/settings.py     name the player-settings offset globals
    tools/tables.py       the activity, animation event and activity modifier tables
    tools/record.sh       record one scripted scenario (drive + drain) into traces/
    tools/fuzz.py         seeded random drive script, for record.sh
    tools/session-start.sh  the SessionStart hook: unpacks a compressed oracle image
    tools/cloud-setup.sh  a cloud environment's setup script (docs/setup.md)
    tools/bevy-deps.sh    system packages for building game/ in a cloud session
    tools/arms.py         makes our own arm's skin from a free sculpt, in Blender
    tools/held.py         models our own knife, rifle and shotgun, in Blender
    tools/grips.py        closes our own hands on them, in Blender

`rtti.py` with no class names lists the movement-related RTTI names in the image. With
names, it prints each vtable and its function RVAs. It recovers the image base from the
locator pointers, so no base has to be passed in. A vfunc count that reports "hit cap,
unterminated" ran past the end of the vtable: the walk stops at the first slot outside
.text and has no other terminator.

## Legal

Decompiler output is derivative. Recovered constants and a clean reimplementation written
from a behavioural spec are the defensible shape, so the source holds no lifted bytes and no
game file. The oracle image used for reverse engineering is not distributed, and the game's
files are read from your own install at run time. `traces/` holds movement state recorded
from R5Reloaded; `ref/` holds ConVar values and datamap field names and offsets extracted
from a retail build.

## License

MIT (`LICENSE`), for lurch's own code and documentation, copyright its contributors. It does not cover
the game's files lurch reads from an install. The arms shown without an install are made from
Blender Studio's [Human Base Meshes](https://www.blender.org/download/demo-files/), which are CC0.
