#[cfg(not(target_arch = "wasm32"))]
use bevy::input::InputPlugin;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::render::RenderPlugin;
use bevy::window::PresentMode;
use bevy::winit::WinitSettings;
#[cfg(not(target_arch = "wasm32"))]
use lurch_game::convar::{self, ConVarPlugin, ConVars};
#[cfg(not(target_arch = "wasm32"))]
use lurch_game::{args, install, script::ScriptPlugin, trainer::{disk, layout}, Paused};
use lurch_game::trainer::{prefs, TrainerPlugin};
#[cfg(not(target_arch = "wasm32"))]
use lurch_trainer::course::BuiltIn;
use lurch_trainer::Course;
use lurch_game::{CmdPlugin, DataPlugin, DevPlugin, HudPlugin, LimiterPlugin, SimPlugin, SingleThreadedPlugin, ViewPlugin, ViewmodelPlugin};

/// The game in a window, or on the page's canvas.
fn play(app: &mut App, cfg: &lurch_game::Config, saved: prefs::Prefs) {
    let window = Window {
        title: "lurch".into(),
        resolution: cfg.size.into(),
        present_mode: if cfg.vsync { PresentMode::Fifo } else { PresentMode::AutoNoVsync },
        desired_maximum_frame_latency: cfg.frame_latency,
        canvas: Some("#lurch".into()),
        fit_canvas_to_parent: true,
        ..default()
    };
    let sync = cfg.shot.is_some() || cfg.scripted;
    let plugins = DefaultPlugins
        .build()
        .set(WindowPlugin { primary_window: Some(window), ..default() })
        // The page has the files alone, without Bevy's notes on them.
        .set(AssetPlugin { meta_check: bevy::asset::AssetMetaCheck::Never, ..default() })
        .set(RenderPlugin { synchronous_pipeline_compilation: sync, ..default() });
    #[cfg(not(target_arch = "wasm32"))]
    let plugins = if cfg.pipelined { plugins } else { plugins.disable::<PipelinedRenderingPlugin>() };
    app.insert_resource(WinitSettings::continuous())
        .add_plugins(plugins)
        .add_plugins((CmdPlugin, SimPlugin, ViewPlugin::default(), DataPlugin, ViewmodelPlugin, HudPlugin, LimiterPlugin, DevPlugin))
        .add_plugins(lurch_game::ownarms::OwnArmsPlugin)
        .add_plugins(lurch_game::gun::GunPlugin)
        .add_plugins(lurch_game::thirdperson::ThirdPersonPlugin);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins((lurch_game::AudioPlugin, lurch_game::RuiPlugin));
    app.add_plugins(SingleThreadedPlugin);
    if cfg.course.is_some() {
        app.add_plugins(TrainerPlugin(saved));
    }
}

/// On a web page: the trainer with its built-in course, and nothing of the game's own files.
#[cfg(target_arch = "wasm32")]
fn main() {
    use lurch_game::web;
    let course = Course::built_in();
    let mut cfg = lurch_game::Config { spot: course.lessons[0].name.clone(), course: Some(course.into()), open: web::open(), ..Default::default() };
    let saved = prefs::Prefs::load(Some(std::sync::Arc::new(web::Local)), web::labels(), &mut cfg);
    let mut app = App::new();
    app.insert_resource(cfg.clone());
    play(&mut app, &cfg, saved);
    app.add_plugins(web::WebPlugin);
    app.run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let cfg_path = std::env::current_exe().ok().map(|p| p.with_file_name("lurch.cfg"));
    let file = cfg_path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let mut cfg = args::parse(args::file_args(&file).into_iter().chain(std::env::args().skip(1))).unwrap_or_else(|e| {
        eprintln!("{e}\n{}", args::USAGE);
        std::process::exit(2);
    });
    cfg.cli = std::env::args().skip(1).filter(|a| a.starts_with("--")).collect();
    if cfg.fps_max == 0 && cfg.cli.iter().any(|f| f == "--fps-max") {
        eprintln!("--fps-max 0: no fps cap; above 350 fps each command still counts 1/350 s, so movement runs fast");
    }
    if !cfg.headless {
        cfg.r5r = install::resolve(cfg.r5r.take(), !cfg.scripted, cfg_path.as_deref());
    }
    // A spot is one of the test map's.
    let mut notice = String::new();
    if !cfg.classic && cfg.spot == lurch_game::Config::default().spot && !cfg.scripted && !cfg.headless {
        let own = disk::Folder(disk::folder().unwrap_or_default().join("course"));
        let course = Course::read(&[&BuiltIn, &own]).unwrap_or_else(|e| {
            eprintln!("{}: {e}", own.0.display());
            notice = format!("Your course is left out: {e}");
            Course::built_in()
        });
        cfg.spot = course.lessons[0].name.clone();
        cfg.course = Some(course.into());
    }
    let spots: Vec<String> = lurch_game::map_of(&cfg).spots.into_iter().map(|s| s.name).collect();
    if !spots.contains(&cfg.spot) {
        eprintln!("no spot {:?}; spots: {}", cfg.spot, spots.join(", "));
        std::process::exit(2);
    }
    let mut app = App::new();
    app.insert_resource(cfg.clone());
    if cfg.headless {
        if cfg.shot.is_some() {
            eprintln!("--shot is ignored with --headless");
        }
        app.add_plugins((MinimalPlugins, InputPlugin, CmdPlugin, SimPlugin, LimiterPlugin, SingleThreadedPlugin));
    } else {
        let mut saved = prefs::Prefs::default();
        if cfg.course.is_none() && !cfg.scripted {
            app.insert_resource(Paused(true));
        }
        if let Some(dir) = cfg_path.as_ref().and_then(|p| p.parent()).filter(|_| !cfg.scripted) {
            let convars = ConVars::load(dir.to_path_buf(), convar::game_dir());
            convars.apply(&mut cfg);
            if cfg.course.is_none() {
                app.insert_resource(convars).add_plugins(ConVarPlugin);
            } else {
                saved = prefs::Prefs::load(disk::folder().map(|d| std::sync::Arc::new(disk::File(d.join("trainer.cfg"))) as _), layout::of_system(), &mut cfg);
                saved.notice = notice;
            }
            app.insert_resource(cfg.clone());
        }
        play(&mut app, &cfg, saved);
    }
    if let Some(script) = cfg.script.clone() {
        app.add_plugins(ScriptPlugin(script));
    }
    app.run();
}
