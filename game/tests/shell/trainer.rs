use std::sync::Arc;

use lurch::sim::pilot;
use lurch_trainer::session::Rules;
use lurch_trainer::Course;
use lurch_game::binds::{Action, Input};
use lurch_trainer::drill::Drill;
use lurch_game::trainer::layout;
use lurch_trainer::lesson as l;
use lurch_game::trainer::prefs::Prefs;
use lurch_trainer::recorder::Recorder;
use lurch_game::cmd::Pace;
use lurch_game::Config;

fn drill(gaps: &[f32], shift: f32) -> Drill {
    let steps = Course::built_in().lessons[0].lead(false);
    let mut d = Drill::new(0, false, &steps, gaps, 1.0, 0.01, 1.0);
    d.feed(l::W, 0, 1.0);
    d.feed(l::W | l::DUCK, l::W, 1.1);
    let t = 1.1 + gaps[2] - gaps[1] + shift;
    d.feed(l::W | l::DUCK, l::W | l::DUCK, 1.15);
    d.feed(l::W | l::DUCK | l::JUMP, l::W | l::DUCK, t);
    d
}

#[test]
fn the_drill_passes_the_ideal_rhythm_and_fails_a_late_one() {
    let at = [0.0, 1.5, 1.7];
    assert!(drill(&at, 0.0).passed());
    let late = drill(&at, 0.15);
    assert!(late.over() && !late.passed());
    let mut wrong = Drill::new(0, false, &Course::built_in().lessons[0].lead(false), &at, 1.0, 0.01, 1.0);
    wrong.feed(l::W | l::DUCK, 0, 1.0);
    wrong.feed(l::W | l::DUCK | l::D, l::W | l::DUCK, 1.1);
    assert!(wrong.wrong.is_some());
}

#[test]
fn slowed_time_keeps_the_frame_length_and_runs_fewer_commands() {
    let mut p = Pace::default();
    (p.scale, p.frametime) = (0.25, 0.01);
    let made: Vec<f32> = (0..400).flat_map(|_| p.take(0.01)).collect();
    assert!((99..=101).contains(&made.len()) && made.iter().all(|f| *f == 0.01), "{}", made.len());
    p.scale = 0.0;
    assert!((0..100).all(|_| p.take(0.01).is_empty()));
    p.steps = 1;
    assert_eq!((p.take(0.01).len(), p.take(0.01).len()), (1, 0));
    p.scale = 1.0;
    assert_eq!(p.take(0.0123), [0.0123]);
}

#[test]
fn the_recording_never_outgrows_two_minutes() {
    let s = pilot::settings();
    let mut r = Recorder { keep: 999.0, ..Recorder::default() };
    let p = lurch::sim::pilot::Pilot::new([0.0; 3]);
    let _ = &s;
    for _ in 0..2000 {
        r.push(lurch::sim::setup::UserCmd { frametime: 0.1, ..Default::default() }, p.clone(), 0.0, 0, Vec::new(), Vec::new());
    }
    let span = r.frames.back().unwrap().t - r.frames[0].t;
    assert!((119.0..=120.1).contains(&span), "{span}");
}

#[test]
fn settings_come_back_as_they_were_saved() {
    let mut cfg = Config { sens: 0.833, wheel_down: Some(l::W), wheel_up: Some(l::JUMP), ..Config::default() };
    cfg.binds.set(Input::Key(bevy::prelude::KeyCode::KeyC), Action::Bits(l::DUCK));
    let mut p = Prefs { rules: Rules { fps: 222, fail_fast: true, ..Rules::default() }, knife: false, ..Prefs::default() };
    p.hot[2].1 = Input::Mouse(bevy::prelude::MouseButton::Back);
    p.best.insert("Neo strafe/R".into(), 81.5);
    let text = p.text(&cfg);
    let (mut q, mut back) = (Prefs::default(), Config::default());
    q.read(&text, &mut back);
    assert_eq!((q.clone(), back.sens, back.wheel_down), (p, cfg.sens, cfg.wheel_down));
    assert_eq!(back.binds.get(Input::Key(bevy::prelude::KeyCode::KeyC)), Some(Action::Bits(l::DUCK)));
    assert_eq!(q.text(&back).lines().count(), text.lines().count());
}

#[test]
fn a_french_keymap_labels_the_keys_as_printed() {
    let map = "    key <AD01> {\n        type= \"FOUR_LEVEL\",\n        symbols[Group1]= [ a, A, ae, AE ]\n    };\n    key <AD02> {         [ z, Z ] };\n    key <AB07> { [ comma, question ] };\n    key <AC10> { [ m, M ] };";
    let l = layout::of_keymap(map);
    use bevy::prelude::KeyCode::*;
    assert_eq!([&l[&KeyQ], &l[&KeyW], &l[&KeyM], &l[&Semicolon]], ["A", "Z", ",", "M"]);
}

#[test]
fn the_map_is_drawn_in_pieces_that_hold_all_of_it() {
    use bevy::mesh::Mesh;
    let map = &Course::built_in().map(5);
    let extra = map.tris.len() - 2;
    let pieces = lurch_game::view::map_meshes(map);
    let n: usize = pieces.iter().map(|(m, _)| m.count_vertices()).sum();
    assert!(pieces.len() > 200, "{}", pieces.len());
    assert!(n / 3 >= 128 * 128 * 2 + extra);
    for (m, b) in &pieces {
        let p = m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        assert!(p.iter().all(|v| (0..3).all(|i| (v[i] - b.center[i]).abs() <= b.half_extents[i] + 1e-3)));
    }
}

mod played {
    //! The whole trainer, keys in and screens out, with a player that presses what it is asked.

    use std::time::Duration;

    use bevy::input::{ButtonState, InputPlugin};
    use bevy::prelude::*;
    use bevy::time::TimeUpdateStrategy;
    use lurch_game::sim::Sim;
    use lurch_game::trainer::play::{About, Act, Bindable, Do, Flag, Screen, Tab, Tape};
    use lurch_game::trainer::prefs::{Hot, Prefs};
    use lurch_trainer::session::{Mode, Rules};
    use lurch_game::trainer::{Trainer, TrainerPlugin};
    use lurch_game::{CmdPlugin, Config, SimPlugin};

    use crate::input::key;
    use super::{l, Arc, Course};

    const FPS: u32 = 200;

    struct Player {
        app: App,
        held: u32,
        /// Frames between an input's moment and the key.
        slow: u32,
        since: u32,
    }

    fn code(bit: u32) -> KeyCode {
        [(l::W, KeyCode::KeyW), (l::A, KeyCode::KeyA), (l::S, KeyCode::KeyS), (l::D, KeyCode::KeyD), (l::JUMP, KeyCode::Space), (l::DUCK, KeyCode::ControlLeft), (l::USE, KeyCode::KeyE)].iter().find(|x| x.0 == bit).unwrap().1
    }

    impl Player {
        fn new(lesson: &str, prefs: Prefs, slow: u32) -> Player {
            let course = Course::built_in();
            let cfg = Config { headless: true, autosprint: true, spot: course.lessons[0].name.clone(), open: Some(lesson.into()), course: Some(Arc::new(course)), wheel_up: Some(l::JUMP), wheel_down: Some(l::W), ..Config::default() };
            let mut app = App::new();
            app.insert_resource(cfg).add_plugins((MinimalPlugins, InputPlugin, CmdPlugin, SimPlugin, TrainerPlugin(prefs))).insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / FPS as f64)));
            app.update();
            Player { app, held: 0, slow, since: 0 }
        }

        fn t(&self) -> &Trainer {
            self.app.world().resource::<Trainer>()
        }

        fn hold(&mut self, bits: u32) {
            for b in [l::W, l::A, l::S, l::D, l::JUMP, l::DUCK, l::USE] {
                if (self.held ^ bits) & b != 0 {
                    key(&mut self.app, code(b), if bits & b != 0 { ButtonState::Pressed } else { ButtonState::Released });
                }
            }
            self.held = bits;
        }

        fn frame(&mut self) {
            let (ready, step) = (self.t().coach.ready, self.t().coach.step().cloned());
            self.since = if ready { self.since + 1 } else { 0 };
            if let Some(s) = step.clone().filter(|_| self.slow < self.since) {
                let tap = if self.held & s.tap == 0 { s.tap } else { 0 };
                self.hold(s.keys | tap);
                if s.tap == 0 || s.count == 1 {
                    self.since = 0;
                }
            } else if let Some(s) = step {
                // A tapped key comes back up.
                self.hold(self.held & !(l::JUMP | l::USE | s.tap & !s.keys));
            }
            self.app.update();
        }

        fn play(&mut self) {
            for _ in 0..FPS * 20 {
                self.frame();
                if self.t().result.is_some() {
                    return;
                }
                // A loop goes on until the player stops.
                if self.t().coach.lap().is_some_and(|(_, best, asked)| asked <= best) {
                    self.hold(0);
                    // With time stopped it waits for the next key for good.
                    if self.app.world().resource::<Prefs>().mode == Mode::Freeze {
                        return;
                    }
                    for _ in 0..FPS * 6 {
                        self.app.update();
                        if self.t().result.is_some() {
                            return;
                        }
                    }
                    panic!("the loop does not end");
                }
            }
            panic!("no result: at {} of {}", self.t().coach.at, self.t().coach.steps.len());
        }

        fn say(&mut self, a: Act) {
            self.app.world_mut().write_message(Do(a));
            self.app.update();
        }

        fn remarks(&self) -> Vec<String> {
            self.app.world().resource::<Tape>().remarks.iter().map(|m| m.it.text.clone()).collect()
        }
    }

    fn prefs(mode: Mode) -> Prefs {
        Prefs { rules: Rules { fps: FPS, mode, auto_retry: false, ..Rules::default() }, ..Prefs::default() }
    }

    fn failing(mode: Mode) -> Prefs {
        let mut p = prefs(mode);
        p.fail_fast = true;
        p
    }

    #[test]
    fn a_player_on_time_passes_and_a_slow_one_is_told_so() {
        for name in ["Slide jump", "Superglide", "Neo strafe", "Wallbounce"] {
            let mut p = Player::new(name, prefs(Mode::Check), 0);
            p.play();
            let r = p.t().result.clone().unwrap();
            assert!(85.0 < r.score, "{name}: {r:?} {:?}", p.remarks());
        }
        let mut p = Player::new("Slide jump", prefs(Mode::Check), 50);
        p.play();
        assert!(p.t().result.as_ref().unwrap().score < 70.0);
        assert!(p.remarks().iter().any(|r| r.contains("late") || r.contains("too long in the slide")), "{:?}", p.remarks());
    }

    #[test]
    fn time_waits_for_the_right_key() {
        // However slow the fingers, no input is late: the simulation stood still.
        for name in ["Neo strafe", "Superglide", "Tap strafe 90"] {
            let mut p = Player::new(name, prefs(Mode::Freeze), 30);
            p.play();
            let done = p.t().result.as_ref().map_or(p.t().coach.done.clone(), |r| r.done.clone());
            assert!(3 < done.len() && done.iter().skip(1).all(|d| d.lost < 0.011), "{name}: {done:?}");
        }
        let mut p = Player::new("Slide jump", prefs(Mode::Freeze), 0);
        while !p.t().waiting {
            let step = p.t().coach.at;
            if step == 0 { p.hold(l::W) }
            p.app.update();
        }
        let at = p.app.world().resource::<Sim>().pilot.origin;
        for _ in 0..100 {
            p.app.update();
        }
        p.hold(l::W | l::D);
        p.app.update();
        p.hold(l::W);
        p.app.update();
        assert_eq!(p.app.world().resource::<Sim>().pilot.origin, at);
        assert!(p.remarks().iter().any(|r| r.contains("pressed RIGHT")), "{:?}", p.remarks());
        p.hold(l::W | l::DUCK);
        p.app.update();
        p.app.update();
        assert_ne!(p.app.world().resource::<Sim>().pilot.origin, at);
    }

    #[test]
    fn an_error_resets_the_run_when_asked_to() {
        let mut p = Player::new("Neo strafe", failing(Mode::Check), 0);
        while p.t().coach.at < 2 {
            p.frame();
        }
        let attempt = p.app.world().resource::<Tape>().attempt;
        p.hold(l::W | l::DUCK | l::USE);
        for _ in 0..FPS * 2 {
            p.app.update();
        }
        assert!(p.app.world().resource::<Tape>().attempt > attempt);
        assert!(p.app.world().resource::<Sim>().pilot.origin[0] < lurch_trainer::course::START[0] + 600.0);
    }

    #[test]
    fn the_rewind_shows_the_run_and_can_be_played_on_from() {
        let mut p = Player::new("Slide jump", prefs(Mode::Check), 0);
        p.play();
        p.hold(0);
        let end = p.app.world().resource::<Sim>().pilot.origin;
        p.say(Act::Rewind);
        assert_eq!(p.t().screen, Screen::Replay);
        p.say(Act::Play);
        let start = p.app.world().resource::<Sim>().pilot.origin;
        assert!(start[0] + 200.0 < end[0], "{start:?} {end:?}");
        let t = p.t().replay.t;
        p.say(Act::Frame(1));
        assert!(t < p.t().replay.t);
        p.say(Act::Seek(t + 1.0));
        // Down through nothing to backwards, and no faster than the game runs.
        for _ in 0..30 {
            p.say(Act::Time(-1));
        }
        assert_eq!((p.t().replay.speed, p.t().replay.playing), (-1.0, true));
        let from = p.app.world().resource::<Sim>().pilot.origin[0];
        for _ in 0..20 {
            p.app.update();
        }
        assert!(p.app.world().resource::<Sim>().pilot.origin[0] < from);
        for _ in 0..30 {
            p.say(Act::Time(1));
        }
        assert_eq!(p.t().replay.speed, 1.0);
        p.say(Act::Frame(0));
        p.say(Act::Seek(t + 1.0));
        let there = p.app.world().resource::<Sim>().pilot.clone();
        assert!(start[0] < there.origin[0]);
        p.say(Act::TakeOver);
        assert_eq!(p.t().screen, Screen::Play);
        assert_eq!((p.app.world().resource::<Sim>().pilot.origin, p.t().scale), (there.origin, 0.0));
        p.say(Act::Set(lurch_game::trainer::play::Knob::Time, 1.0));
        for _ in 0..20 {
            p.app.update();
        }
        assert_ne!(p.app.world().resource::<Sim>().pilot.origin, there.origin);
    }

    fn wheel(app: &mut App, y: f32) {
        use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
        app.world_mut().write_message(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y, window: Entity::PLACEHOLDER, phase: bevy::input::touch::TouchPhase::Moved });
    }

    #[test]
    fn a_loop_goes_on_past_what_is_asked_and_is_picked_up_after_a_mistake() {
        let mut p = Player::new("Neo strafe", prefs(Mode::Check), 0);
        let laps = |p: &Player| p.t().coach.lap().unwrap();
        while laps(&p).0 < 5 {
            p.frame();
        }
        assert!(p.t().result.is_none(), "asked for {}, still going", laps(&p).2);
        let attempt = p.app.world().resource::<Tape>().attempt;
        // Nothing pressed for half a second: they land, and the lap is lost.
        p.hold(0);
        for _ in 0..FPS / 2 {
            p.app.update();
        }
        assert_eq!(laps(&p).0, 0, "{:?}", p.remarks());
        assert!(!p.t().coach.over(), "still running, the loop is asked for again");
        let mut p = Player::new("Slide hop", prefs(Mode::Check), 0);
        while laps(&p).0 < 2 {
            p.frame();
        }
        assert_eq!(p.t().coach.step().unwrap().tap, l::JUMP);
        assert_eq!(attempt, 1);
    }

    #[test]
    fn stopped_time_with_reset_on_error_takes_no_wrong_key_nor_notch() {
        for wrong in ["crouch held on", "wheel", "use"] {
            let mut p = Player::new("Neo strafe", failing(Mode::Freeze), 100_000);
            // At the first lurch: left alone is asked for.
            for bits in [l::W, l::W | l::DUCK, l::DUCK, l::JUMP | l::DUCK] {
                while !(p.t().waiting || p.t().coach.at == 0) {
                    p.app.update();
                }
                p.hold(bits);
                p.app.update();
            }
            p.hold(0);
            while !p.t().waiting {
                p.app.update();
            }
            let attempt = p.app.world().resource::<Tape>().attempt;
            assert_eq!((p.t().coach.at, p.t().restart), (4, None), "{:?}", p.remarks());
            match wrong {
                "wheel" => wheel(&mut p.app, -1.0),
                "use" => p.hold(l::USE),
                _ => p.hold(l::DUCK),
            }
            p.app.update();
            assert!(p.t().restart.is_some(), "{wrong}: {:?}", p.remarks());
            for _ in 0..FPS * 2 {
                p.app.update();
            }
            assert!(p.app.world().resource::<Tape>().attempt > attempt, "{wrong}");
        }
    }

    #[test]
    fn an_explanation_opens_and_closes_and_does_not_follow_to_another_tab() {
        let mut p = Player::new("Slide jump", prefs(Mode::Check), 0);
        p.say(Act::Tab(Tab::Practice));
        p.say(Act::Explain(About::Strict));
        assert_eq!(p.t().about, Some(About::Strict));
        p.say(Act::Explain(About::Modes));
        assert_eq!(p.t().about, Some(About::Modes));
        p.say(Act::Explain(About::Modes));
        assert_eq!(p.t().about, None);
        p.say(Act::Explain(About::Strict));
        p.say(Act::Tab(Tab::Settings));
        assert_eq!(p.t().about, None);
    }

    #[test]
    fn a_side_button_can_be_bound_to_anything() {
        use bevy::input::mouse::MouseButtonInput;
        let mut p = Player::new("Slide jump", prefs(Mode::Check), 0);
        p.say(Act::Tab(Tab::Settings));
        let press = |p: &mut Player, button| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                p.app.world_mut().write_message(MouseButtonInput { button, state, window: Entity::PLACEHOLDER });
                p.app.update();
            }
        };
        p.say(Act::Bind(Bindable::Hot(Hot::Slower)));
        press(&mut p, MouseButton::Back);
        assert!(p.t().capture.is_none());
        p.say(Act::Bind(Bindable::Move(l::DUCK)));
        press(&mut p, MouseButton::Forward);
        let (prefs, cfg) = (p.app.world().resource::<Prefs>(), p.app.world().resource::<Config>());
        assert_eq!(prefs.hot(Hot::Slower), lurch_game::binds::Input::Mouse(MouseButton::Back));
        assert!(prefs.bound(cfg, l::DUCK).contains(&"Mouse 5".to_string()));
        p.say(Act::Start);
        press(&mut p, MouseButton::Back);
        assert!(p.t().scale < 1.0);
    }

    #[test]
    fn a_click_on_the_screen_does_not_reach_the_game() {
        use bevy::input::mouse::MouseButtonInput;
        use lurch_game::cmd::CmdBuilder;
        for clicked in [true, false] {
            let mut p = Player::new("Slide jump", prefs(Mode::Check), 0);
            p.app.world_mut().resource_mut::<CmdBuilder>().clicked = clicked;
            p.app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window: Entity::PLACEHOLDER });
            p.app.update();
            assert_eq!(p.app.world().resource::<CmdBuilder>().held.bits() == 0, clicked);
        }
    }

    #[test]
    fn the_heirloom_is_put_away_and_taken_back() {
        let mut p = Player::new("Slide jump", Prefs { blade: Some(&lurch::assets::HEIRLOOMS[0]), ..prefs(Mode::Check) }, 0);
        for held in [false, true] {
            p.say(Act::Toggle(Flag::Knife));
            assert_eq!(p.app.world().resource::<Config>().heirloom.is_some(), held);
        }
    }
}
