mod deploy;
mod events;
mod mix;
mod motion;
mod nav;
mod projectile;
mod transition;
mod weather;
mod world;
use world::{Arena, Moving};
mod battle;
mod doll;
mod menu;
mod play;
use battle::*;
mod combat;
mod rig;
mod view;
use bevy::audio::AddAudioSource;
use bevy::{prelude::*, window::PrimaryWindow};
use combat::*;

fn main() {
    let root = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("assets");
    let assets = if root.is_dir() {
        root
    } else {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
    };
    let read = |name: &str| std::fs::read_to_string(assets.join(name)).expect("Missing game data");
    let rules = Rules::with_speeds(
        &read("weapons.csv"),
        &read("movement.txt"),
        &read("weapon_speed.csv"),
    );
    let mut hub = menu::Hub::new();
    let mut game = Match::new(&rules, hub.cfg);
    let check = std::env::args().any(|s| s == "--preview");
    if check {
        hub.audio = false;
        hub.preview = true;
        hub.page = match std::env::args().nth(2).as_deref() {
            Some("tanktest" | "tanklow" | "sighttest" | "backtest" | "headtest") => {
                let key = std::env::args().nth(2).unwrap();
                let shield = key.starts_with("tank");
                let id = |name: &str| rules.guns.iter().position(|a| a.name == name).unwrap();
                let k = id(if shield { "Riot" } else { "AWP" });
                hub.cfg.primary = k;
                hub.cfg.slot = k;
                hub.cfg.secondary = id(if shield || key == "backtest" {
                    "Cyclone"
                } else {
                    "USP"
                });
                hub.cfg.skin = ARMS[k].class;
                hub.cfg.skills = true;
                hub.cfg.skill = 2;
                game = Match::new(&rules, hub.cfg);
                let p = &mut game.actors[0];
                p.pos = Vec2::new(952., -1634.);
                p.crouch = key == "tanklow";
                p.anim_time = 0.36;
                p.aim = Vec2::NEG_X;
                if key == "backtest" {
                    p.slot = p.secondary;
                }
                game.camera = Vec2::new(952., -1590.);
                let target = p.shoulder() + p.aim * 201.;
                game.events.pointer = Some(target - game.camera);
                if key == "headtest" {
                    game.actors[3].pos = Vec2::new(616., -1659.);
                    game.actors[3].aim = Vec2::X;
                    let target = game.actors[3].head();
                    game.actors[0].aim = (target - game.actors[0].shoulder()).normalize();
                    game.events.pointer = Some(target - game.camera);
                    game.stats[3].safe = 0.;
                    let damage = (rules.guns[k].damage as f32
                        * play::Hit::Head.multiplier(false, true, k))
                    .round() as i32;
                    game.impact(0, 3, damage, false, true);
                    game.events.mark_hit(target, play::Hit::Head, false, damage);
                }
                100
            }
            Some("lava" | "omar" | "minigun" | "chute" | "airduel") => {
                let key = std::env::args().nth(2).unwrap();
                hub.cfg.map = if matches!(key.as_str(), "chute" | "airduel") {
                    11
                } else {
                    0
                };
                if key == "airduel" {
                    hub.cfg.difficulty = 3;
                    hub.demo = true;
                }
                hub.cfg.slot = if key == "omar" { 64 } else { 52 };
                hub.cfg.primary = hub.cfg.slot;
                hub.cfg.skin = ARMS[hub.cfg.slot].class;
                game = Match::new(&rules, hub.cfg);
                if key == "airduel" {
                    game.cfg.goal = 100;
                } else if key == "chute" {
                    for _ in 0..185 {
                        game.time += 1. / 30.;
                        for i in 0..game.actors.len() {
                            if i == 0 {
                                game.actors[i].walk(&rules, 1. / 30., 0., false, false);
                            } else {
                                nav::control(&mut game, &rules, i, 1. / 30.);
                            }
                        }
                    }
                    game.camera = Vec2::new(1440., -955.);
                } else {
                    game.actors[0].pos = Vec2::new(1100., -680.);
                    game.actors[0].flash = 0.06;
                    game.actors[0].has_fired = true;
                    game.time = 1.24;
                    game.camera = Vec2::new(1300., -500.);
                }
                100
            }
            Some("flow") => 0,
            Some("quick" | "hover") => 9,
            Some("night") => {
                hub.cfg.map = 7;
                9
            }
            Some("fullscreen") => 9,
            Some("victory" | "defeat" | "ranked") => {
                for i in 6..if std::env::args().nth(2).as_deref() == Some("bench") {
                    MAX_PLAYERS
                } else {
                    50
                } {
                    hub.cfg.add_bot(i % 2);
                }
                game = Match::new(&rules, hub.cfg);
                for i in 0..50 {
                    game.stats[i].kills = (i % 7) as u8;
                    game.personal[i] = (i % 7) as i32;
                    game.deaths[i] = (i % 5) as u16;
                }
                if std::env::args().nth(2).as_deref() != Some("ranked") {
                    let w = if std::env::args().nth(2).as_deref() == Some("victory") {
                        game.cfg.side
                    } else {
                        1 - game.cfg.side
                    };
                    game.winner = Some(w);
                    game.score[w] = game.cfg.goal;
                    game.ending = 1.;
                }
                100
            }
            Some("mass" | "crowd" | "bench") => {
                for i in 6..if std::env::args().nth(2).as_deref() == Some("bench") {
                    MAX_PLAYERS
                } else {
                    50
                } {
                    hub.cfg.add_bot(i % 2);
                }
                game = Match::new(&rules, hub.cfg);
                if matches!(std::env::args().nth(2).as_deref(), Some("crowd" | "bench")) {
                    game.cfg.goal = 250;
                    game.seed = 914;
                    if std::env::args().nth(2).as_deref() == Some("bench") {
                        game.cfg.difficulty = 3;
                        hub.audio = true;
                    }
                    hub.demo = true;
                    100
                } else {
                    9
                }
            }
            Some("fire" | "lip" | "crawl" | "lift" | "med" | "gate" | "closed" | "half") => {
                hub.cfg.map = 10;
                hub.cfg.dyes = [2, 1];
                game = Match::new(&rules, hub.cfg);
                game.deploy(4.36);
                let (x, y, phase) = match std::env::args().nth(2).as_deref() {
                    Some("crawl") => (1200., 789., deploy::Phase::Crawl),
                    Some("lip") => (985., 721., deploy::Phase::Crawl),
                    Some("lift") => (2360., 699., deploy::Phase::Lift),
                    Some("med") => (2465., 1460., deploy::Phase::Debris),
                    Some("gate") => (1260., 699., deploy::Phase::Lab),
                    Some("closed" | "half") => (1150., 699., deploy::Phase::Lab),
                    _ => (900., 620., deploy::Phase::Lab),
                };
                game.actors[0].pos = Vec2::new(x, -y);
                game.actors[0].crouch = phase == deploy::Phase::Crawl;
                game.entry.phase = phase;
                game.entry.doors[0] = match std::env::args().nth(2).as_deref() {
                    Some("closed" | "fire") => 0.,
                    Some("half") => 4. / 11.,
                    _ => 1.,
                };
                game.camera = Arena::new(10).camera(game.actors[0].center());
                100
            }
            Some("prefs") => 39,
            Some("tips") => 74,
            Some("career") => 44,
            Some("radar" | "boss" | "jam" | "mantle") => {
                let key = std::env::args().nth(2).unwrap();
                hub.cfg.mode = if key == "boss" { 1 } else { 2 };
                if key == "mantle" {
                    hub.cfg.map = 4;
                }
                game = Match::new(&rules, hub.cfg);
                if key == "mantle" {
                    let a = &mut game.actors[0];
                    a.pos = Vec2::new(724., -900.);
                    a.v = Vec2::new(260., 138.);
                    a.ground = false;
                    for _ in 0..30 {
                        a.walk(&rules, 1. / 60., 1., false, false);
                        if a.mantle > 0. && a.mantle < 0.29 {
                            break;
                        }
                    }
                    println!("GEAR {:?} frame {}", a.pos, a.body_frame());
                    game.camera = Arena::new(4).camera(a.pos);
                } else {
                    for (i, n) in [0, 2, 3, 4, 5, 6].into_iter().enumerate() {
                        game.actors[i].pos = Arena::new(2).node(0, n);
                        game.stats[i].safe = 0.;
                    }
                    game.camera = Vec2::new(780., -1520.);
                    game.time = 1.;
                    if key == "radar" || key == "jam" {
                        game.scan_until[0] = 11.;
                    }
                    if key == "jam" {
                        game.jam_until[0] = 4.;
                    }
                }
                100
            }
            Some("options") => {
                hub.settings = true;
                100
            }
            Some("rain" | "rainnight" | "cave" | "dusk") => {
                hub.cfg.map = match std::env::args().nth(2).as_deref() {
                    Some("rain") => 6,
                    Some("rainnight") => 7,
                    Some("cave") => 8,
                    _ => 9,
                };
                game = Match::new(&rules, hub.cfg);
                game.time = 2.4;
                game.camera = Arena::new(hub.cfg.map).camera(Vec2::new(
                    if hub.cfg.map < 8 { 1110. } else { 840. },
                    -1030.,
                ));
                100
            }
            Some("train" | "train2" | "plane" | "sunrise" | "ship" | "nuke" | "jet") => {
                let key = std::env::args().nth(2).unwrap();
                hub.cfg.map = match key.as_str() {
                    "train" | "train2" => 2,
                    "plane" => 4,
                    "sunrise" => 5,
                    "ship" => 11,
                    "nuke" => 12,
                    _ => 8,
                };
                game = Match::new(&rules, hub.cfg);
                game.time = if key == "train2" { 3.9 } else { 2.35 };
                game.camera = Arena::new(hub.cfg.map).camera(match hub.cfg.map {
                    2 => Vec2::new(940., -1580.),
                    4 | 5 => Vec2::new(1520., -745.),
                    8 => Vec2::new(1380., -1050.),
                    _ => game.actors[0].pos,
                });
                100
            }
            Some("roof") => {
                hub.cfg.map = 10;
                hub.cfg.side = 1;
                game = Match::new(&rules, hub.cfg);
                game.deploy(5.2);
                game.entry.phase = deploy::Phase::Roof;
                game.actors[0].pos = Vec2::new(1570., -389.);
                game.camera = Arena::new(10).camera(game.actors[0].center());
                100
            }
            Some("hit" | "hurt" | "heal" | "dead") => {
                game.actors[0].hp = game.stats[0].max / 5;
                game.stats[0].since_hit = 0.;
                match std::env::args().nth(2).as_deref() {
                    Some("dead") => game.actors[0].hp = 0,
                    Some("hurt") => {
                        for _ in 0..300 {
                            game.update(&rules, 1. / 30.);
                        }
                    }
                    Some("heal") => {
                        for _ in 0..510 {
                            game.update(&rules, 1. / 30.);
                        }
                    }
                    _ => {}
                }
                if std::env::args().nth(2).as_deref() == Some("hit") {
                    game.hits[1] = 0.48;
                }
                100
            }
            Some("drop" | "hall" | "lab" | "base" | "white" | "exitdoor") => {
                let name = std::env::args().nth(2).unwrap();
                hub.cfg.map = 10;
                hub.cfg.dyes = [2, 1];
                hub.cfg.side = if matches!(name.as_str(), "lab" | "white" | "exitdoor") {
                    0
                } else {
                    1
                };
                game = Match::new(&rules, hub.cfg);
                game.deploy(match name.as_str() {
                    "drop" => 2.48,
                    "lab" => 4.8,
                    "white" => 7.05,
                    "exitdoor" => 7.9,
                    "hall" => 8.61,
                    _ => deploy::END,
                });
                100
            }
            Some("teams") => {
                hub.cfg.mode = 3;
                for _ in 0..6 {
                    hub.cfg.add_bot(1);
                }
                9
            }
            Some("skills") => 29,
            Some("streak") => 34,
            Some("ctf" | "dom") => {
                let dom = std::env::args().nth(2).as_deref() == Some("dom");
                hub.cfg.mode = if dom { 4 } else { 3 };
                game = Match::new(&rules, hub.cfg);
                game.actors[0].pos = if dom { game.zones[1] } else { game.bases[1] };
                game.camera = Arena::new(2).camera(game.actors[0].pos);
                game.update(&rules, 0.52);
                100
            }

            Some("ordnance") => {
                let a = &mut game.actors[0];
                let slot = rules.guns.iter().position(|g| g.name == "RPG").unwrap();
                a.pos = Vec2::new(1285., -1295.);
                a.slot = slot;
                a.primary = slot;
                a.aim = Vec2::X;
                game.camera = play::look_at(a, Vec2::X * 400.);
                game.stats[0].reward = 2;
                game.stats[0].ready = true;
                game.activate(0);
                let a = &game.actors[0];
                game.rockets.push(projectile::Rocket::new(
                    0,
                    slot,
                    &rules.guns[slot],
                    a.muzzle(),
                    a.aim,
                ));
                for _ in 0..10 {
                    game.update(&rules, 1. / 60.);
                }
                100
            }
            Some("campaign") => 49,
            Some("surge" | "regen" | "supply" | "slope" | "passage") => {
                let name = std::env::args().nth(2).unwrap();
                if matches!(name.as_str(), "slope" | "passage") {
                    hub.cfg.map = 10;
                    game = Match::new(&rules, hub.cfg);
                    game.deploy(13.95);
                    game.entry.phase = deploy::Phase::Debris;
                    game.entry.elevator = 18.;
                    game.entry.gate = 13.;
                    game.entry.healed = name == "passage";
                    game.actors[0].pos = if name == "slope" {
                        Vec2::new(2640., -1362.)
                    } else {
                        Vec2::new(1720., -1347.)
                    };
                    game.actors[1].pos = Vec2::new(1430., -1200.);
                    game.actors[4].pos = Vec2::new(1190., -1468.);
                    game.actors[1].flash = 0.1;
                    game.actors[1].aim = Vec2::NEG_X;
                    game.camera = play::look_at(&game.actors[0], Vec2::new(-330., 0.));
                } else {
                    game.actors[0].pos = Vec2::new(1080., -1473.);
                    game.camera = Arena::new(2).camera(game.actors[0].pos);
                    if name != "supply" {
                        if name == "regen" {
                            game.actors[0].skin = 1;
                            game.stats[0].reward = 2;
                        }
                        game.stats[0].ready = true;
                        game.activate(0);
                        game.update(&rules, 0.52);
                    }
                }
                100
            }
            Some("live") => {
                hub.demo = true;
                100
            }
            Some("awp") => {
                game.actors[0].choose(0, &rules);
                game.actors[0].slot = 41;
                game.actors[0].pos = Vec2::new(1285., -1295.);
                game.actors[0].aim = Vec2::X;
                game.camera = play::look_at(&game.actors[0], Vec2::new(410., 0.));
                100
            }
            Some("game" | "routes" | "pause" | "tracer") => 100,
            Some("ragdoll" | "tin") => {
                game.actors[3].pos = game.actors[0].pos + Vec2::X * 105.;
                game.stats[3].safe = 0.;
                game.stats[3].skill = 0;
                game.actors[1].pos.x = 240.;
                game.actors[2].pos.x = 320.;
                game.actors[0].slot = 2;
                if std::env::args().nth(2).as_deref() == Some("tin") {
                    game.cfg.modifier = 5;
                }
                game.impact(0, 3, 1000, false, true);
                assert_eq!(game.corpses.len(), 1);
                for _ in 0..30 {
                    game.update(&rules, 1. / 60.);
                }
                100
            }
            Some("soldier") => 14,
            Some("primary") => 19,
            Some("secondary") => {
                hub.inspect = 0;
                24
            }
            _ => 0,
        };
        game.paused =
            hub.settings || matches!(std::env::args().nth(2).as_deref(), Some("pause" | "ranked"));
    }

    let mut app = App::new();
    if std::env::args().any(|s| s == "--preview") {
        app.add_systems(Update, preview);
        if std::env::args().nth(2).as_deref() == Some("flow") {
            app.add_systems(Update, preview_flow.before(menu::input));
        }
        if matches!(std::env::args().nth(2).as_deref(), Some("tracer" | "awp")) {
            app.add_systems(Startup, |mut c: Commands, g: Res<Match>| {
                let a = &g.actors[0];
                let p = a.muzzle();
                view::shot(
                    &mut c,
                    p,
                    p + Vec2::X * Arena::new(a.map).trace(p, Vec2::X, 900.),
                    a.slot,
                );
            });
        }
        if std::env::args().nth(2).as_deref() == Some("routes") {
            app.add_systems(Startup, nav::route_preview);
        }
    }
    app.insert_resource(mix::Bus::load(&assets))
        .insert_resource(hub)
        .insert_resource(game)
        .insert_resource(rules)
        .insert_resource(ClearColor(Color::srgb_u8(17, 30, 43)))
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets.to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Strike Force Heroes   |   Bevy".into(),
                        resolution: (1060_f32, 596_f32).into(),
                        resizable: true,
                        mode: if std::env::args().nth(2).as_deref() == Some("fullscreen") {
                            bevy::window::WindowMode::BorderlessFullscreen(
                                bevy::window::MonitorSelection::Primary,
                            )
                        } else {
                            default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_audio_source::<mix::Bus>()
        .add_systems(
            Startup,
            (
                mix::setup,
                view::setup,
                events::setup,
                deploy::setup,
                view::setup_feedback,
                weather::setup,
                motion::setup,
                transition::prepare,
            ),
        )
        .add_systems(
            Update,
            (
                window_keys,
                menu::input,
                transition::update,
                (play::play, mix::submit).chain(),
                (menu::draw, menu::reveal).chain(),
                rig::animate,
                rig::portrait_motion,
                view::sync,
                deploy::draw,
                (motion::pan, motion::draw, weather::draw).chain(),
                view::feedback,
                view::badges,
                (view::labels, events::draw).chain(),
                doll::render,
                view::advance_trails,
                world::scroll,
            )
                .chain(),
        )
        .run();
}

// Capture a frame of this game only, then close the preview window.
fn preview(
    mut commands: Commands,
    mut frames: Local<u32>,
    mut exit: EventWriter<AppExit>,
    time: Res<Time<Real>>,
    bus: Res<mix::Bus>,
    mut samples: Local<Vec<f32>>,
    game: Res<Match>,
) {
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    *frames += 1;
    if std::env::args().nth(2).as_deref() == Some("bench") {
        if *frames > 120 {
            samples.push(time.delta_secs() * 1000.);
        }
        if *frames == 480 {
            bus.stats();
            samples.sort_by(f32::total_cmp);
            println!("BENCH actors={} total_kills={} samples={} fps={:.1} p50_ms={:.2} p95_ms={:.2} p99_ms={:.2}",game.actors.len(),game.stats.iter().map(|s|s.kills as u32).sum::<u32>(),samples.len(),360000./samples.iter().sum::<f32>(),samples[180],samples[342],samples[356]);
            exit.send(AppExit::Success);
        }
        return;
    }
    let snap = if matches!(
        std::env::args().nth(2).as_deref(),
        Some("live" | "flow" | "airduel")
    ) {
        119
    } else {
        45
    };
    if *frames == snap && std::env::args().nth(2).as_deref() == Some("airduel") {
        println!(
            "AIR actors still gliding {}, kills {}, shots fired by {:?}",
            game.actors.iter().filter(|a| a.chute && a.hp > 0).count(),
            game.stats.iter().map(|s| s.kills as usize).sum::<usize>(),
            game.actors
                .iter()
                .enumerate()
                .filter_map(|(i, a)| a.has_fired.then_some(i))
                .collect::<Vec<_>>()
        );
    }
    if *frames == snap {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!(
                "preview-{}.png",
                std::env::args()
                    .nth(2)
                    .filter(|n| [
                        "headtest",
                        "tanktest",
                        "tanklow",
                        "sighttest",
                        "backtest",
                        "lava",
                        "omar",
                        "minigun",
                        "chute",
                        "airduel",
                        "ordnance",
                        "victory",
                        "defeat",
                        "ranked",
                        "bench",
                        "surge",
                        "regen",
                        "supply",
                        "slope",
                        "passage",
                        "train",
                        "train2",
                        "plane",
                        "sunrise",
                        "ship",
                        "nuke",
                        "jet",
                        "rain",
                        "rainnight",
                        "roof",
                        "cave",
                        "dusk",
                        "hurt",
                        "heal",
                        "dead",
                        "fire",
                        "gate",
                        "closed",
                        "half",
                        "crawl",
                        "lift",
                        "med",
                        "mass",
                        "crowd",
                        "drop",
                        "hall",
                        "lab",
                        "white",
                        "exitdoor",
                        "base",
                        "teams",
                        "skills",
                        "streak",
                        "ctf",
                        "dom",
                        "pause",
                        "hit",
                        "prefs",
                        "tips",
                        "career",
                        "boss",
                        "radar",
                        "jam",
                        "mantle",
                        "options",
                        "awp",
                        "lip",
                        "tracer",
                        "routes",
                        "live",
                        "flow",
                        "quick",
                        "hover",
                        "night",
                        "fullscreen",
                        "game",
                        "ragdoll",
                        "tin",
                        "campaign",
                        "soldier",
                        "primary",
                        "secondary"
                    ]
                    .contains(&n.as_str()))
                    .unwrap_or("home".into())
            )));
    }
    if *frames >= snap + 40 {
        exit.send(AppExit::Success);
    }
}
#[cfg(test)]
mod integration;

fn logical_pointer(size: Vec2, p: Vec2) -> Vec2 {
    let scale = (size.x / 1060.).min(size.y / 596.).max(0.001);
    (p - size * 0.5) / scale
}
fn cursor_offset(w: &Window) -> Option<Vec2> {
    w.cursor_position()
        .map(|p| logical_pointer(Vec2::new(w.width(), w.height()), p))
}
fn window_keys(
    h: Res<menu::Hub>,
    g: Res<Match>,
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    use bevy::window::{MonitorSelection, WindowMode};
    if let Ok(mut w) = windows.get_single_mut() {
        w.cursor_options.visible = h.page != 100 || g.paused || g.actors[0].hp <= 0 || !w.focused;
    }
    if keys.just_pressed(KeyCode::F11)
        || keys.just_pressed(KeyCode::Enter)
            && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
    {
        if let Ok(mut w) = windows.get_single_mut() {
            w.mode = if w.mode == WindowMode::Windowed {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                WindowMode::Windowed
            };
        }
    }
}

fn preview_flow(
    mut h: ResMut<menu::Hub>,
    mut g: ResMut<Match>,
    r: Res<Rules>,
    mut frame: Local<u32>,
) {
    *frame += 1;
    let action = match *frame {
        12 => 4,
        20 => 14,
        28 => 39,
        36 => 4,
        44 => 9,
        60 => 101,
        118 => {
            assert!(h.page == 100 && !h.waiting);
            return;
        }
        _ => return,
    };
    if action == 9 {
        h.cfg.map = 10;
        h.cfg.dyes = [2, 1];
    }
    h.act(action, &mut g, &r);
}
