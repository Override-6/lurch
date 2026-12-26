use lurch::sim::pilot;
use lurch_trainer::course::BUILT_IN;
use lurch_trainer::ports::CourseFiles;
use lurch_trainer::{ideal, Course};

const RATES: [f32; 6] = [30.0, 60.0, 100.0, 144.0, 180.0, 300.0];

struct Files(Vec<(&'static str, &'static str)>);

impl CourseFiles for Files {
    fn files(&self) -> Vec<(String, String)> {
        self.0.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
    }
}

/// Reads the built-in course with `files` over it.
fn with(files: &[(&'static str, &'static str)]) -> Result<Course, String> {
    Course::read(&[&lurch_trainer::course::BuiltIn, &Files(files.to_vec())])
}

#[test]
fn every_file_of_the_course_is_built_in() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("course");
    let mut on_disk = Vec::new();
    for sub in ["chains", "lessons", "yards"] {
        for f in std::fs::read_dir(dir.join(sub)).unwrap() {
            on_disk.push(format!("{sub}/{}", f.unwrap().file_name().into_string().unwrap()));
        }
    }
    on_disk.sort();
    let mut built: Vec<String> = BUILT_IN.iter().map(|f| f.0.to_string()).collect();
    built.sort();
    assert_eq!(on_disk, built);
}

#[test]
fn every_lesson_can_be_done_at_every_frame_rate() {
    let (s, course) = (pilot::settings(), Course::built_in());
    let mut bad = Vec::new();
    for (i, l) in course.lessons.iter().enumerate().filter(|(_, l)| !l.steps.is_empty()) {
        for fps in RATES {
            for mirror in [false, true] {
                let r = ideal::run(&course, i, mirror, fps, &s);
                let rep = r.report.as_ref();
                println!("{:24}{fps:4} {} {:?} score {:?} done {}/{} {:?}", l.name, if mirror { "R" } else { "L" }, rep.map(|r| r.outcome), rep.map(|r| r.score), rep.map_or(0, |r| r.done.len()), l.steps.len(), r.remarks.iter().map(|r| r.text.as_str()).collect::<Vec<_>>());
                if !rep.is_some_and(|r| r.passed) {
                    bad.push((l.name.clone(), fps, mirror));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn a_file_of_the_players_own_takes_the_built_in_ones_place_or_is_added() {
    let c = with(&[
        ("chains/neo-hook.chain", "step Left\n  hold left\n  due after 0.04\n  airborne\n"),
        ("lessons/99-mine.lesson", "# mine\nname Mine\nyard ledge\ndo slide\nstep Out\n  hold forward crouch\n  tap jump x2\n  due slide ready\n  within 0.2\n  look -30\n"),
    ])
    .unwrap();
    let (built, neo, mine) = (Course::built_in(), c.find("neo strafe").unwrap(), c.find("Mine").unwrap());
    assert_eq!(c.lessons[neo].cycle.len(), built.lessons[neo].cycle.len() - 3);
    assert_eq!((mine, c.lessons[mine].steps.len()), (built.lessons.len(), 3));
    let out = &c.lessons[mine].steps[2];
    assert_eq!((out.count, out.window, out.yaw, out.air), (2, 0.2, -30.0, false));
}

#[test]
fn a_mistake_in_a_file_is_told_with_its_line() {
    for (path, text, want) in [
        ("lessons/01-slide-jump.lesson", "name A\ngoal speed\n\nstep Go\n  hold forwards\n", "lessons/01-slide-jump.lesson:5: no key \"forwards\""),
        ("lessons/01-slide-jump.lesson", "name A\ndo nothing-known\n", "lessons/01-slide-jump.lesson:2: no chain \"nothing-known\""),
        ("lessons/01-slide-jump.lesson", "name A\nyard moon\ndo slide\n", "no yard \"moon\""),
        ("lessons/01-slide-jump.lesson", "name Superglide\ndo slide\n", "another lesson is named"),
        ("chains/slide.chain", "step Go\n  due soon\n", "chains/slide.chain:2: no moment \"soon\""),
        ("chains/slide.chain", "  hold left\n", "chains/slide.chain:1: \"hold\" before any step"),
        ("yards/wall.yard", "block 1 2 3 4 5\n", "yards/wall.yard:1: 6 numbers wanted, 5 given"),
        ("yards/wall.yard", "block 0 0 0 NaN 5 6\n", "is not a number"),
    ] {
        let e = with(&[(path, text)]).unwrap_err();
        assert!(e.contains(want), "{e:?} lacks {want:?}");
    }
}
