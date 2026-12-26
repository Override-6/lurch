//! A gun's numbers: from the install's weapon scripts, or from this project's own `.gun` files
//! (`assets/guns/`), which hold the same ones for the guns `OWN` names.

use std::collections::HashMap;
use std::path::Path;

use bevy::log::info;

/// The guns whose numbers come with the game, by weapon class.
pub const OWN: [(&str, &str); 2] = [
    ("mp_weapon_vinson", include_str!("../../assets/guns/flatline.gun")),
    ("mp_weapon_energy_shotgun", include_str!("../../assets/guns/peacekeeper.gun")),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub k: f32,
    pub d: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    pub auto: bool,
    pub interval: f32,
    pub clip: u32,
    pub reload: f32,
    pub reload_empty: f32,
    pub rechamber: f32,
    pub zoom_fov: f32,
    pub deploy: f32,
    pub zoom_in: f32,
    pub zoom_out: f32,
    pub ads_speed: f32,
    pub move_speed: f32,
    pub speed: f32,
    pub gravity: f32,
    pub pattern: Vec<[f32; 4]>,
    pub pellets: Vec<[f32; 2]>,
    pub blast_scale: f32,
    pub blast_zero: f32,
    pub base: [f32; 2],
    pub random: [f32; 2],
    pub yaw_exclude: f32,
    pub hard: [f32; 2],
    pub soft: [f32; 2],
    pub scale_hip: [f32; 3],
    pub scale_ads: [f32; 3],
    pub lerp: [f32; 2],
    pub spring_hip: [Spring; 2],
    pub spring_ads: [Spring; 2],
    pub spread_hip: f32,
    pub spread_run: f32,
    pub spread_air: f32,
    pub spread_crouch: f32,
    pub spread_ads: f32,
}

fn num(s: &HashMap<String, String>, k: &str, d: f32) -> f32 {
    s.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d)
}

/// A `"name" { "key" "value" ... }` block of a script file, as key-value pairs.
fn block(text: &str, name: &str) -> Vec<(String, String)> {
    let want = |l: &str| l.trim().trim_matches('"') == name;
    let mut lines = text.lines().skip_while(|l| !want(l)).skip(1);
    let mut out = Vec::new();
    let mut depth = 0;
    for l in lines.by_ref() {
        let l = l.split("//").next().unwrap_or("").trim();
        if l.starts_with('{') {
            depth += 1;
            continue;
        }
        if l.starts_with('}') {
            break;
        }
        if depth == 1 {
            let words: Vec<&str> = l.split('"').map(str::trim).filter(|w| !w.is_empty()).collect();
            if let [k, v] = words.as_slice() {
                out.push((k.to_string(), v.to_string()));
            }
        }
    }
    out
}

fn bullets(text: &str, name: &str) -> Vec<[f32; 4]> {
    let mut rows: Vec<(usize, [f32; 4])> = block(text, name)
        .into_iter()
        .filter_map(|(k, v)| {
            let i = k.strip_prefix("bullet_")?.parse().ok()?;
            let f: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            Some((i, [*f.first()?, *f.get(1)?, f.get(2).copied().unwrap_or(0.0), f.get(3).copied().unwrap_or(0.0)]))
        })
        .collect();
    rows.sort_by_key(|r| r.0);
    rows.into_iter().map(|r| r.1).collect()
}

fn springs(text: &str, name: &str) -> ([Spring; 2], [Spring; 2]) {
    let kv: HashMap<String, String> = block(text, name).into_iter().collect();
    let s = |p: &str, a: &str| Spring { k: num(&kv, &format!("{p}_{a}_springConstant"), 60.0), d: num(&kv, &format!("{p}_{a}_damping"), 15.0) };
    ([s("hipfire", "pitch"), s("hipfire", "yaw")], [s("ADS", "pitch"), s("ADS", "yaw")])
}

/// From the install's weapon scripts.
pub fn load_spec(install: &Path, weapon: &str) -> Option<Spec> {
    let s = lurch::assets::script::weapon(install, weapon).ok()?;
    if !s.contains_key("fire_mode") || num(&s, "ammo_clip_size", 0.0) < 1.0 || s.get("weapon_class").is_some_and(|c| c.contains("melee")) || weapon.contains("melee") {
        return None;
    }
    let dir = install.join("platform/scripts/weapons");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
    let pattern = s.get("viewkick_pattern").map(|p| bullets(&read("viewkick_patterns.txt"), p)).unwrap_or_default();
    let pellets = s.get("blast_pattern").map(|p| bullets(&read("blast_patterns.txt"), p).into_iter().map(|b| [b[0], b[1]]).collect()).unwrap_or_default();
    let (spring_hip, spring_ads) = springs(&read("springs.txt"), s.get("viewkick_spring").map_or("", String::as_str));
    let rate = num(&s, "fire_rate", 10.0).max(0.1);
    let spec = Spec {
        auto: s.get("fire_mode").is_some_and(|m| m.contains("auto")),
        interval: 1.0 / rate,
        clip: num(&s, "ammo_clip_size", 20.0) as u32,
        reload: num(&s, "reload_time", 2.0),
        reload_empty: num(&s, "reloadempty_time", 2.5),
        rechamber: num(&s, "rechamber_time", 0.0),
        zoom_fov: num(&s, "zoom_fov", 70.0),
        deploy: num(&s, "deploy_time", 0.5),
        zoom_in: num(&s, "zoom_time_in", 0.25).max(0.01),
        zoom_out: num(&s, "zoom_time_out", 0.2).max(0.01),
        ads_speed: num(&s, "ads_move_speed_scale", 0.5),
        move_speed: num(&s, "move_speed_modifier", 1.0),
        speed: num(&s, "projectile_launch_speed", 20000.0),
        gravity: num(&s, "projectile_gravity_scale", 1.0) * (s.get("bolt_gravity_enabled").is_some_and(|v| v.trim() == "1") as u8 as f32),
        pattern,
        pellets,
        blast_scale: num(&s, "blast_pattern_default_scale", 1.0),
        blast_zero: num(&s, "blast_pattern_zero_distance", 512.0),
        base: [num(&s, "viewkick_pitch_base", 0.0), num(&s, "viewkick_yaw_base", 0.0)],
        random: [num(&s, "viewkick_pitch_random", 0.0), num(&s, "viewkick_yaw_random", 0.0)],
        yaw_exclude: num(&s, "viewkick_yaw_random_innerexclude", 0.0),
        hard: [num(&s, "viewkick_pitch_hardscale", 1.0), num(&s, "viewkick_yaw_hardscale", 1.0)],
        soft: [num(&s, "viewkick_pitch_softscale", 0.0), num(&s, "viewkick_yaw_softscale", 0.0)],
        scale_hip: [num(&s, "viewkick_scale_firstshot_hipfire", 1.0), num(&s, "viewkick_scale_min_hipfire", 1.0), num(&s, "viewkick_scale_max_hipfire", 1.0)],
        scale_ads: [num(&s, "viewkick_scale_firstshot_ads", 1.0), num(&s, "viewkick_scale_min_ads", 1.0), num(&s, "viewkick_scale_max_ads", 1.0)],
        lerp: [num(&s, "viewkick_scale_pitch_valuelerpstart", 0.0), num(&s, "viewkick_scale_pitch_valuelerpend", 1.0)],
        spring_hip,
        spring_ads,
        spread_hip: num(&s, "spread_stand_hip", 0.0),
        spread_run: num(&s, "spread_stand_hip_run", 0.0),
        spread_air: num(&s, "spread_air_hip", 0.0),
        spread_crouch: num(&s, "spread_crouch_hip", 0.0),
        spread_ads: num(&s, "spread_stand_ads", 0.0),
    };
    info!(
        "{weapon}: clip {} rate {:.1}/s reload {}/{} s zoom {} pattern {} bullets, {} pellets",
        spec.clip,
        rate,
        spec.reload,
        spec.reload_empty,
        spec.zoom_fov,
        spec.pattern.len(),
        spec.pellets.len()
    );
    Some(spec)
}


/// From the project's own file, if the weapon has one.
pub fn own_spec(weapon: &str) -> Option<Spec> {
    let text = OWN.iter().find(|o| o.0 == weapon)?.1;
    parse(text).map_err(|e| bevy::log::warn!("{weapon}: {e}")).ok()
}

/// A `.gun` file: a name and its numbers on each line. Times are in seconds, angles in degrees,
/// speeds in units a second; where a line holds two of a kind they are pitch then yaw.
pub fn parse(text: &str) -> Result<Spec, String> {
    let mut s = Spec::default();
    for (n, line) in text.lines().enumerate() {
        let mut w = line.split('#').next().unwrap_or("").split_whitespace();
        let Some(name) = w.next() else { continue };
        let wrong = || format!("line {}: {name}", n + 1);
        if name == "trigger" {
            s.auto = w.next() == Some("auto");
            continue;
        }
        let v: Vec<f32> = w.map(str::parse).collect::<Result<_, _>>().map_err(|_| wrong())?;
        match (name, &v[..]) {
            ("shots_per_second", &[r]) if r > 0.0 => s.interval = 1.0 / r,
            ("rounds", &[r]) => s.clip = r as u32,
            // With rounds left, and with none.
            ("reload", &[a, b]) => (s.reload, s.reload_empty) = (a, b),
            ("rechamber", &[a]) => s.rechamber = a,
            ("draw", &[a]) => s.deploy = a,
            // How long to raise and to lower the sights, and the field of view through them.
            ("aim", &[a, b, fov]) => (s.zoom_in, s.zoom_out, s.zoom_fov) = (a.max(0.01), b.max(0.01), fov),
            // The player's speed with it in hand, and what is left of it while aiming.
            ("walk", &[a, b]) => (s.move_speed, s.ads_speed) = (a, b),
            ("bullet", &[speed, gravity]) => (s.speed, s.gravity) = (speed, gravity),
            // Standing, moving, in the air, crouched, aiming.
            ("spread", &[a, b, c, d, e]) => (s.spread_hip, s.spread_run, s.spread_air, s.spread_crouch, s.spread_ads) = (a, b, c, d, e),
            ("kick", &[p, y]) => s.base = [p, y],
            ("kick_random", &[p, y, out]) => (s.random, s.yaw_exclude) = ([p, y], out),
            // The share of a kick that moves the aim for good, and the one the view springs back from.
            ("kick_aim", &[p, y]) => s.hard = [p, y],
            ("kick_view", &[p, y]) => s.soft = [p, y],
            // The first shot's scale, then from the least to the most between the two shots of `kick_grows`.
            ("kick_hip", &[a, b, c]) => s.scale_hip = [a, b, c],
            ("kick_ads", &[a, b, c]) => s.scale_ads = [a, b, c],
            ("kick_grows", &[a, b]) => s.lerp = [a, b],
            ("spring_hip", &[a, b, c, d]) => s.spring_hip = [Spring { k: a, d: b }, Spring { k: c, d }],
            ("spring_ads", &[a, b, c, d]) => s.spring_ads = [Spring { k: a, d: b }, Spring { k: c, d }],
            // Each shot of the pattern: yaw, pitch, and how much of each is random.
            ("shot", &[a, b, c, d]) => s.pattern.push([a, b, c, d]),
            ("blast", &[scale, zero]) => (s.blast_scale, s.blast_zero) = (scale, zero),
            ("pellet", &[x, y]) => s.pellets.push([x, y]),
            _ => return Err(wrong()),
        }
    }
    if s.interval <= 0.0 || s.clip == 0 {
        return Err("no shots_per_second or no rounds".into());
    }
    if s.blast_zero == 0.0 {
        (s.blast_scale, s.blast_zero) = (1.0, 512.0);
    }
    Ok(s)
}
