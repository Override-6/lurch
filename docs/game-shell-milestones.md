# Game shell milestones

Section 6 of `docs/game-shell-plan.md`, whose section numbers and labels are used here.

`$S` below is the session's scratchpad directory. Every milestone also meets the commit checks of section 0.

| | Delivers | Where | Status |
|---|---|---|---|
| M0 | Plan in the repo, pointers, CLAUDE.md non-goals | cloud | done |
| M1 | Client input path recovered from the oracle | cloud | done: Q1, Q3 settled; Q4 fallback (CL_Move is detoured into the SDK); Q2 not reached; clock rule recovered as a bonus |
| M2 | lurch API for a shell (section 3) | cloud | done: `cargo test --test frame` 11 tests, finished in 0.02 s; root suite green, `step` unchanged; values from M1, not provisional |
| M3 | `game/` scaffold, environment, CLAUDE.md rules | cloud (+ workstation smoke) | done in the cloud: cold build 11m36s (sharing CPUs), smoke test passes, xvfb `--shot 30` is exactly sky (140,178,217) everywhere, fresh-clone root `cargo test --offline` passes. Left: the workstation smoke (`vulkaninfo`, one `cargo run`) |
| M4 | Input to commands (`CmdPlugin`) | cloud | done: `input::` 21 tests pass headless (every case listed, plus the clamp); values asserted through `key_state` |
| M5 | Simulation loop (`SimPlugin`) | cloud | done: `sim::` 7 tests pass, shell equals a bare Pilot loop bit for bit over 599 frames with a slide and jumps; a mutation (view frame on the pre-step clock) fails it; grep rule prints nothing |
| M6 | Scripts and the headless binary | cloud | done: `script::` 5 tests pass; both scripts print one identical `final` line on two headless runs. `tour.txt` sprints, slides 3.3 s down the hill and slide-jumps; `tapstrafe.txt` bends a jump about 73° with wheel taps on alternate frames (taps on consecutive frames edge once, by design) |
| M7 | Map, camera and body rendering | cloud | done: `convert::` 3 tests pass; ignored `render::` passes on lavapipe (top-left (140,178,217), centre (209,178,151), bottom-centre (192,192,192)). xvfb shots at wall 128, ramp 30 and hill: level horizon, every face drawn, sun-facing-away faces shaded not black, checker visible, sky above |
| M8 | Playable core: flags, window, timing, cursor | cloud (+ workstation first play) | done in the cloud: `play::` 4 tests pass (every flag, both limiter timings); xvfb `--shot 30` exits 0 at 1600x900 and logs the llvmpipe adapter and `present mode AutoNoVsync (requested)`. Left: first real play on the workstation |
| M9 | HUD, spots, script run under xvfb | cloud | done: `play::` R, `[`/`]` with wrapping and F1 pass; `tapstrafe.txt` gives the same `final` line headless and windowed under xvfb with `--shot 400`; the PNG shows the HUD's five lines and the crosshair dot |
| M10 | Workstation verification and docs | workstation | not started: needs the workstation. Checklist and the Q1 recording are ready below, with M1's predicted values |

## M0. Plan in the repo (done)

- This file is committed as `docs/game-shell-plan.md`.
- `docs/roadmap.md` item 2 points to it and records that Bevy 0.19.1 is approved for a separate `game/` crate.
- The CLAUDE.md Layout section lists it, and CLAUDE.md's Non-goals mark multiplayer and our own models as deferred, not refused.
- The spawn FOV fix from section 3.5 is in.

## M1. Client input path from the oracle

- **Steps** (cloud, decompile, time-boxed to one session). Use `tools/decomp.sh` or `tools/dec.sh`, and `tools/annotate.py` to name ConVars. dec.sh runs without auto-analysis, so there is no xref database. Find references to an RVA with a scratch scan of `.text` for RIP-relative disp32 operands that resolve to it; keep that script in `$S`, not the repo.
  1. **kbutton.**
     - Find the `+forward` and `-forward` ConCommands: their name strings are in `.rdata`, each ConCommand points at its callback, and `in_forward`'s kbutton is at RVA `0xd4151a8` (`capture/drive.cpp`).
     - Decompile the callbacks to reach KeyDown and KeyUp, then KeyState (it reads state bits 1, 2 and 4 and returns a float) and the button-bit builder.
     - Record the KeyState table, whether the command bits are `state & 3`, and whether the bits are built before or after KeyState clears the impulses.
  2. **CreateMove `0x703a70`.**
     - How forward and side are formed from KeyState: any speed scale, any normalisation, any IN_WALK scaling.
     - Whether the frametime is clamped.
     - Where the angles come from.
  3. **RunCommand `0x718460`.** Any frametime clamp or negative-frametime check before `gpGlobals->frametime = ucmd+0x270` (`sv_clampPlayerFrameTime`, `player_disallow_negative_frametime`).
  4. **Mouse.** Through xrefs to the `mouse_sensitivity` ConVar: degrees per count, yaw and pitch signs, the pitch clamp, `m_invert_pitch`. The oracle image has no `m_yaw` or `m_pitch` ConVar (verified), so any factor is a literal in the mouse code.
  5. **Optional: projection.** Where `view_fov`'s value becomes a frustum, to settle whether it is 4:3 Hor+.
- **Output.** A "Client input" section in `docs/oracle.md`, written as behaviour and constants with RVAs. It must contain no decompiler output (CLAUDE.md, Legal). Under each of Q1 to Q4 in this file, write "settled (rva …)" or "fallback".
- **Fallbacks**, if a task does not resolve:
  - Source's KeyState table, with the bits taken before the impulse clear.
  - No frametime clamp in lurch; the clamp stays in the game crate.
  - Source's mouse convention.
  - M2 marks the dependent tests provisional.
- **Acceptance.** The section exists and Q1 to Q4 each say settled or fallback.

## M2. lurch API

- **Steps.** Section 3 in order: buttons and re-exports, `input.rs` (from M1's table), the setup.rs additions, the Pilot derives and `oldbuttons`/`with_oldbuttons`/`eye`/`Eye`/`Clock`, the `Player` helpers, then `tests/frame.rs`. The spawn FOV fix is already in.
- **Files.** `src/sim/{buttons.rs (new), input.rs (new), mod.rs, jump.rs, duck.rs, sprint.rs, setup.rs, pilot.rs}`, `tests/frame.rs` (new).
- **Acceptance (cloud).**
  - `cargo test` is green, with a time within noise of before (about 17 s).
  - For `cargo test --test frame`, libtest's `finished in` reads under 0.1 s.
  - `git diff --exit-code Cargo.toml Cargo.lock` prints nothing.
  - Before committing, in bash, `diff <(git show HEAD:src/sim/pilot.rs | sed -n '/pub fn step/,/^    }/p') <(sed -n '/pub fn step/,/^    }/p' src/sim/pilot.rs)` prints nothing.

## M3. Scaffold, environment, CLAUDE.md rules

- **Steps.**
  - Write `tools/bevy-deps.sh` (section 9) and run it.
  - Create `game/Cargo.toml` exactly as in section 2.
  - `src/lib.rs`: `Config`, `FrameIndex`, `Frame`, the shared messages, `common()`, and empty `CmdPlugin`, `SimPlugin`, `ViewPlugin`, `HudPlugin` and `LimiterPlugin`.
  - `src/args.rs` with `--spot` and `--shot` only.
  - `src/main.rs`: `DefaultPlugins` with the window settings, `Camera3d`, the clear colour, and synchronous pipeline compilation when `--shot` is given. For `--shot`, at frame N run `commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path)).observe(|_: On<ScreenshotCaptured>, mut e: MessageWriter<AppExit>| { e.write(AppExit::Success); })` (type-checked).
  - `game/tests/shell/main.rs` with `mod play;` and a smoke test: `MinimalPlugins + InputPlugin + CmdPlugin + SimPlugin`, three `update()`s.
  - Add `/game/target` to `.gitignore`.
  - CLAUDE.md edits (section 10): the dependency rule, the Approach line, the Layout entries for `game/` and `tools/bevy-deps.sh`, and the cloud-session line.
- **Acceptance (cloud).**
  - `cargo check --manifest-path game/Cargo.toml --tests` (about 3.5 min cold), then `cargo build --manifest-path game/Cargo.toml` (about 8 min cold).
  - `cargo test --manifest-path game/Cargo.toml` passes.
  - `xvfb-run -a -s "-screen 0 1280x720x24" game/target/debug/lurch-game --shot 30:$S/m3.png` exits 0, and the PNG, opened with Read, is the sky colour.
  - `CARGO_HOME=$S/empty-cargo cargo test --offline` passes at the root, which shows a fresh clone needs no crates.
  - The root `Cargo.lock` is unchanged, and `test $(wc -l < CLAUDE.md) -le 200` passes.
- **Workstation.** `vulkaninfo --summary`, and `cargo run --manifest-path game/Cargo.toml` once to see a window.

## M4. Input to commands

- **Steps.**
  - `binds.rs`: `Action`, the bind table in `Config`, `Held`, the wheel modes and accumulators.
  - `look.rs`.
  - `cmd.rs`: `CmdBuilder`, `CmdQueue`, `CmdLog`, `Paused`, `pause_input`, `read_input`, `apply_look_reset`, `make_cmd`, `clamp_frametime`. All of them go in the `Frame` sets.
- **Files.** `game/src/{binds.rs, look.rs, cmd.rs, lib.rs}`, `game/tests/shell/input.rs`.
- **Acceptance (cloud).** `cargo test --manifest-path game/Cargo.toml --test shell input::`. The tests are headless, with `TimeUpdateStrategy::ManualDuration`, `CmdLog` inserted, and messages written by `app.world_mut().write_message(..)` using `window: Entity::PLACEHOLDER` and `logical_key: Key::Unidentified(NativeKey::Unidentified)`. Move values are asserted through `key_state`. Cases:
  - **Numbering.**
    - The first update makes no command.
    - After that, exactly one command per update, numbered 1, 2, 3.
  - **Keys.**
    - Space pressed and released before one update gives IN_JUMP on exactly that command and not on the next.
    - W held: the first command's forward is `key_state(DOWN|IMPULSE_DOWN)`, later ones `key_state(DOWN)`. W and S together give `key_state(DOWN) - key_state(DOWN)`.
    - Repeat messages are ignored.
  - **Wheel, event mode.**
    - One `y: -1.0` Line message gives IN_FORWARD with forward `key_state(IMPULSE_DOWN|IMPULSE_UP)` on one command.
    - Two messages in one frame do the same.
    - Messages on two consecutive frames set the bit on both commands.
    - A wheel tap while W is held changes nothing.
  - **Wheel, other units.** `wheel_notch_mode_accumulates_fractional_lines_ours`: four `y: -0.25` messages on four frames give one tap, on the fourth. A direction flip resets the accumulator. 120 Pixel units give one tap in either mode.
  - **Focus.**
    - W held, then `KeyboardFocusLost` plus a synthetic `KeyboardInput { key_code: KeyW, state: Released }` before one update: no panic, and the next command has no IN_FORWARD.
    - With `Config` binding `MouseButton::Back` to IN_FORWARD: hold W and Back, lose focus (no mouse release arrives), then press and release W. The bit is clear on the command after.
  - **Pause.**
    - Escape pauses, and no commands are made.
    - A left click resumes.
    - `WindowFocused { window: Entity::PLACEHOLDER, focused: false }` pauses.
    - A key pressed while paused is not held after resuming.
  - **Look.**
    - `MouseMotion { delta: (100, 0) }` at sensitivity 5 gives yaw -11.0 (±1e-4).
    - Pitch stops at 89, and yaw wraps into (-180, 180].
  - **Command fields.** frametime has exactly the bits of `clamp_frametime(manual dt)`, and `random_seed == command_seed(n)`.
  - **Actions.** R, `[` and `]` write `Respawn::Spot(0)`, `Spot(-1)` and `Spot(1)`. Check through `SimPlugin` in M5 or by reading `Messages<Respawn>` with one cursor kept across updates (`get_cursor_current()` before the first): messages are double-buffered, so a fresh cursor also returns the previous frame's.

## M5. Simulation loop

- **Steps.** `sim.rs`: `Sim`, `Map`, `Spots`, `History`, `Snapshot`, `Respawn`, `without_view`, and the `apply_respawn`, `run_cmds` and `pose` systems (sections 4.6, 4.7). All resources are inserted in `build`.
- **Files.** `game/src/{sim.rs, lib.rs}`, `game/tests/shell/sim.rs`.
- **Acceptance (cloud).** `cargo test --manifest-path game/Cargo.toml --test shell sim::`. Each test is driven by input messages written per frame (W, Shift, Space, Ctrl, motion), with `ManualDuration` at `SCRIPT_FRAMETIME`:
  - **`shell_equals_pilot`.** About 600 frames of sprint, jump, slide and turning from `hill`.
    - Group `CmdLog` by frame index.
    - Reference loop: a fresh `Pilot::new(spot)`, `Clock::default()` and `World::from_tris(testmap::build().tris)`. For each frame, `step` each command and `advance`, then `view_frame(s, velocity, clock.now(), last.frametime)` once.
    - After every frame that ran a command, `format!("{:?}")` of the reference pilot must equal the shell's.
  - **`two_commands_in_one_frame_run_the_view_once`.** With `Paused(true)`, which stops `make_cmd` but not `run_cmds`, push two commands per update into `CmdQueue` during a slide.
    - The result must equal a reference that runs `step, step, view_frame`.
    - It must differ from one that runs `view_frame` per command; that second check proves the test is sensitive.
  - **`history_replays_bit_for_bit`.** Restore the oldest snapshot's pilot and clock, replay the remaining snapshots' commands with `step` only, and require `format!("{:?}", without_view(..))` equal to the live pilot's.
  - **`respawn_resets_clock_not_command_numbers`.**
  - **`held_jump_through_respawn_does_not_jump`.** Space held, then `Respawn::Spot(0)`: `velocity[2] == 0` after the first command following the respawn.
  - **`kill_plane_respawns`.**
    - Write `Respawn::At { origin: [20000.0, 0.0, 0.0], yaw: 0.0 }`, which is off the ±16384 floor, and run 700 updates. The fall to -2048 takes about 2.34 s, about 585 commands.
    - The pilot ends within 0.1 of the current spot's origin.
    - `history.len()` is the number of commands k since that respawn.
    - The clock equals `Clock::default()` advanced k times.
    - The last command number equals the number of commands made.
  - **`pose_before_the_first_command`.** `Pose` fov is 70 at `fov_scale` 1.0, and `view_now == Clock::START as f32`.
  - **Grep rule.** `grep -nE 'FixedUpdate|Time<(Fixed|Virtual)>|Res<Time>' game/src/{cmd,sim}.rs` prints nothing.

## M6. Scripts and the headless binary

- **Steps.**
  - `script.rs` parses lines of the form `FRAME ACTION ARGS`.
    - `#` starts a comment. Frames are non-decreasing. Frame F is the F-th update from 0. Frame 0 makes no command, so input on frame 0 first shows in command 1.
    - Actions: `down KEY`, `up KEY`, `tap KEY` (press and release in the same frame), `wheel N` (one `MouseWheel { unit: Line, x: 0.0, y: N, window, phase: TouchPhase::Moved }`; 0.19.1's `MouseWheel` has a `phase` field; negative is down), `look DX DY` (one `MouseMotion`), `spot NAME` (`Respawn::Named`), and `exit`.
    - KEY is one of `KeyW KeyA KeyS KeyD Space ControlLeft ShiftLeft KeyC KeyE KeyQ KeyR BracketLeft BracketRight F1`.
  - `ScriptPlugin(Script)`: `inject_script`, `ScriptFrametime`, `script_end`.
  - `script_end`, at the `exit` frame:
    - prints `script::final_line(&Sim, &CmdBuilder)`, which is `final cmd=N origin=[..] velocity=[..] clock=..` with Debug formatting (exact);
    - sets `Paused(true)`, so no further commands change the result;
    - writes `AppExit::Success` once no screenshot is pending.
  - `args.rs` gains `--script`, `--frametime` and `--headless`.
  - `--headless` runs `MinimalPlugins + InputPlugin + CmdPlugin + SimPlugin + ScriptPlugin` with `ManualDuration`. MinimalPlugins' runner loops without a window (likely; check the default `ScheduleRunnerPlugin` mode).
  - `scripts/tour.txt` sprints, slides down the hill and jumps. `scripts/tapstrafe.txt` sprints, jumps, then wheel-taps forward with the view turned 90° over several frames.
- **Files.** `game/src/{script.rs, main.rs, args.rs}`, `game/scripts/*.txt`, `game/tests/shell/script.rs`.
- **Acceptance (cloud).** `cargo test --manifest-path game/Cargo.toml --test shell script::`:
  - **`parser_rejects_bad_lines`.** Unknown key, unknown action, frames going backwards.
  - **`commands_match_the_script`.** A 12-frame script with a hand-written table of `(command_number, buttons, forward, side)`, using `key_state` constants for the move values. It covers a press, a hold, a tap, a release, two wheel taps in a row, and a sprint press with `IN_SPEED_PRESSED`. No second model of `Keys`.
  - **`same_script_same_result`.** Two runs of each script give identical final lines.
  - **`shell_equals_pilot_for_each_script`.** The M5 reference loop over `tour.txt` and `tapstrafe.txt`.
  - **`script_frametime_bits_are_exact`.** Every `CmdLog` frametime has `to_bits()` equal to the requested f32, for 0.004 and 0.0041666665.
  - **Binary.** `game/target/debug/lurch-game --headless --script game/scripts/tour.txt | grep '^final '` prints one line, the same on two runs.

## M7. Map, camera and body rendering

- **Steps.**
  - `convert.rs` (section 4.8).
  - `view.rs`: the map mesh with the floor checker and tints, the material, the light, the ambient, the clear colour, `MainCamera`, `sync_camera`, `Body` and `sync_body`, and `take_shots`.
  - `ViewPlugin` takes a target, `Window` or `Image { w, h }`, so a test can render offscreen. In 0.19 `RenderTarget` is its own component on the camera (verified).
  - The render test:
    - builds `DefaultPlugins` with `primary_window: None`, `exit_condition: ExitCondition::DontExit`, `WinitPlugin` disabled and `RenderPlugin { synchronous_pipeline_compilation: true, .. }`;
    - loops `tick_global_task_pools_on_main_thread()` while `plugins_state() == PluginsState::Adding`, then calls `finish()` and `cleanup()` (type-checked and run);
    - renders to `Image::new_target_texture(640, 360, TextureFormat::Rgba8UnormSrgb, None)` with `COPY_SRC` usage, and captures with `Screenshot::image`;
    - runs `CmdPlugin + SimPlugin + ViewPlugin`, without `HudPlugin`, using `Config { spot: "wall 1024", fov_scale: 1.0, .. }`.
- **Files.** `game/src/{convert.rs, view.rs}`, `game/tests/shell/{convert.rs, render.rs}`.
- **Acceptance (cloud).**
  - `cargo test --manifest-path game/Cargo.toml --test shell convert::`:
    - For 10,000 angles from a small LCG in the test (no rand crate), `rot(a) * Vec3::NEG_Z`, `* Vec3::X` and `* Vec3::Y` equal `dir(f)`, `dir(r)` and `dir(u)` from `lurch::sim::math::angle_vectors(a)` within 1e-5.
    - `(rot([0,0,10]) * Vec3::X).y < 0`: a positive roll lowers the right side.
    - `vfov(70.0)` and `vfov(90.0)` match 55.413° and 73.740° within 1e-4 rad.
  - `cargo test --manifest-path game/Cargo.toml --test shell -- --ignored render::` passes on lavapipe. The test prints the sampled values. If a relation fails while the PNG looks right, change the tint, not the check.
    - The top-left pixel is within 1 of (140,178,217), the sky.
    - The centre pixel is not sky and has r > b + 10 (the warm ±X face of wall 1024).
    - The bottom-centre pixel is not sky, with |r−g| ≤ 6 and |g−b| ≤ 6 (floor grey).
    - The geometry at 640x360 puts wall at the centre, sky at the top-left and floor at the bottom-centre (checked by a critic).
  - Run `xvfb-run -a -s "-screen 0 1280x720x24" game/target/debug/lurch-game --spot "wall 128" --shot 60:$S/wall.png`, and the same for `ramp 30` and `hill`. Read each PNG:
    - the horizon is level;
    - every wall face is drawn, none missing from culling, and faces away from the sun are not black;
    - the checker is visible;
    - the sky is above.

## M8. Playable core

- **Steps.**
  - The remaining flags in `args.rs`.
  - Window settings, `WinitSettings::continuous()`, `PipelinedRenderingPlugin` off unless `--pipelined`, and `--frame-latency`.
  - `limiter.rs`: `Limiter` and `LimiterPlugin` (section 5), off in script mode.
  - `apply_cursor`, and `Paused(true)` at windowed start without `--script`.
  - The startup log of present mode and adapter.
- **Files.** `game/src/{main.rs, args.rs, limiter.rs, view.rs}`, `game/tests/shell/play.rs`.
- **Acceptance (cloud).**
  - `--test shell play::`:
    - `args_parse` covers every flag, defaults and errors.
    - `limiter_holds_the_period`: a plain `Limiter` at 200 fps takes at least 0.245 s for 50 `wait()`s.
    - `limiter_plugin_headless`: `MinimalPlugins + LimiterPlugin` at `--fps-max 200` takes at least 0.24 s for 50 updates.
  - The xvfb `--shot 30` run still exits 0, and its log shows the adapter and the present mode.
- **Workstation.** First real play: `cargo run --manifest-path game/Cargo.toml -- --sens <yours> --fov-scale <yours>`.

## M9. HUD, spots, script run under xvfb

- **Steps.** `hud.rs` (text, crosshair, `HudVisible`), the spot keys through `Respawn`, and `take_shots` with pending-shot counting for script mode.
- **Files.** `game/src/{hud.rs, view.rs, cmd.rs, sim.rs}`, `game/tests/shell/play.rs`.
- **Acceptance (cloud).**
  - `--test shell play::`:
    - R respawns at the current spot.
    - `[` and `]` move to the previous and next spot, wrapping.
    - F1 flips `HudVisible`.
  - In bash: `diff <(game/target/debug/lurch-game --headless --script game/scripts/tapstrafe.txt | grep '^final ') <(xvfb-run -a -s "-screen 0 1280x720x24" game/target/debug/lurch-game --script game/scripts/tapstrafe.txt --shot 400:$S/hud.png | grep '^final ')` prints nothing.
    - xvfb-run merges stderr into stdout (measured), which is why both sides go through grep.
    - `tapstrafe.txt` must `exit` after frame 400.
  - The PNG shows the HUD text and the crosshair.
  - Root `cargo test` is still green.
  - Update roadmap item 2 to a status line pointing here, and add a note to item 4 (section 10).

## M10. Workstation verification and docs

- **Steps (the user plays; the session reads the results).** The checklist below, the Q1 recording, then the remaining doc edits in section 10. Set this plan's status column.
- **Play-test checklist:**
  - `vulkaninfo --summary`. If only llvmpipe answers, the GPU belongs to the guest, and frame times will not reflect play (Q7).
  - The cursor stays captured and turning never stops at the window edge (X11 Confined with raw motion, Q6). After alt-tab and a click, the grab comes back.
  - With vsync off, the HUD fps follows `--fps-max`. If it is locked to the refresh rate on Wayland, run under XWayland with `env -u WAYLAND_DISPLAY` and record which works (Q7).
  - Latency and fps: the default against `--pipelined`, and `--frame-latency 1` against unset. Keep the best default.
  - First real play (M8): `taskset -c 12-17 cargo run --manifest-path game/Cargo.toml -- --sens <yours> --fov-scale <yours>`. It starts paused; click to play, Escape to pause.
  - One mousepad 360 matches Apex at the same `mouse_sensitivity`. M1 settled the scale (0.022°/count, Q3), so this checks only that winit's raw counts on X11 or Wayland equal what the game reads on Windows for the same mouse.
  - The FOV looks the same as Apex at the same `cl_fovScale` and aspect (Q2).
  - Wheel mode: which default feels like Apex on this mouse (Q8).
  - Each of these behaves as in the game: sprint, slide, slide hop, bunny hop, a wheel tap strafe, a climb on wall 256.
- **Q1 recording.**
  1. In the guest console, run `bind mwheeldown +forward`.
  2. On the host, run `MAP=mp_rr_arena_empty tools/record.sh pending/realkeys -:20`. An idle drive step stamps nothing.
  3. During those 20 s in the guest, press and hold W, tap W quickly, and scroll the wheel.
  4. Run `cargo run --bin inspect traces/pending/realkeys.ltr`, which prints `btn` and `fwd` per command. Read the first command of each press and of each tap. M1 predicts: a press reads `fwd 0.5` on its first command, then 1; a release command reads 0 with bit `0x8` clear; a wheel notch reads `fwd 0.25` with bit `0x8` set on one command. A press that reads 1 on its first command, or a notch with no bit, means the SDK's frame loop runs ExtraMouseSample between commands (docs/oracle.md, Client input); then `key_state` stays and `Keys::fill` needs that loop's order.
  5. Move the recording to `traces/` only if `cargo test -- --ignored` passes on it.
- **Acceptance.** The results are written under section 10's questions. Root and game suites are green. `test $(wc -l < CLAUDE.md) -le 200` passes.
