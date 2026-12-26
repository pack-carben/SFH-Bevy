use super::*;
fn rules() -> Rules {
    Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    )
}
#[test]
fn home_quick_play_pause_return() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    assert_eq!(h.page, 0);
    for a in [4, 9, 203, 211, 213, 223, 227, 101] {
        h.act(a, &mut g, &r);
    }
    assert_eq!(
        (
            h.page,
            g.cfg.mode,
            g.cfg.map,
            g.cfg.goal,
            g.cfg.count,
            g.cfg.difficulty
        ),
        (100, 3, 3, 5, 6, 2)
    );
    h.act(104, &mut g, &r);
    assert!(g.paused);
    h.act(103, &mut g, &r);
    assert_eq!(h.page, 9);
    assert_eq!(h.cfg, g.cfg);
    h.act(0, &mut g, &r);
    assert_eq!(h.page, 0);
}
#[test]
fn every_mode_and_map() {
    let r = rules();
    for mode in 0..5 {
        for map in 0..14 {
            let mut g = Match::new(
                &r,
                Config {
                    mode,
                    map,
                    count: 12,
                    allies: 5,
                    goal: 1,
                    skills: false,
                    ..default()
                },
            );
            assert_eq!(g.actors.len(), 12);
            if g.deploying() {
                g.deploy(deploy::END);
            }
            for a in &mut g.actors {
                a.pos = Vec2::new(100., -100.);
            }
            g.update(&r, 0.9);
            for i in 0..12 {
                g.actors[i].walk(&r, 0.02, 1., true, false);
            }
            match mode {
                0 => g.damage(0, 1, 10000, false),
                1 => {
                    g.damage(0, 1, 10000, false);
                    assert_eq!(g.jug, 0);
                    g.damage(0, 2, 10000, false);
                }
                2 => g.damage(0, 6, 10000, false),
                3 => {
                    g.actors[0].pos = g.bases[1];
                    g.update(&r, 0.1);
                    assert_eq!(g.flag[0], None);
                    g.update(&r, 0.71);
                    assert_eq!(g.flag[0], Some(0));
                    g.actors[0].pos = g.bases[0];
                    g.update(&r, 0.01);
                }
                _ => {
                    g.actors[0].pos = g.zones[1];
                    g.update(&r, 1.);
                    assert_eq!(g.control[1], -1);
                    g.update(&r, 1.);
                }
            }
            assert_eq!(g.winner, Some(0), "mode {mode} map {map}");
        }
    }
}
#[test]
fn all_missions_have_content() {
    let r = rules();
    for n in 0..15 {
        let cfg = Config::default().mission(n);
        let g = Match::new(&r, cfg);
        assert!(g.stats.iter().any(|s| s.team != 0));
        assert_eq!(cfg.goal, STAGES[n].goal);
        for id in STAGES[n].pre.iter().chain(STAGES[n].post) {
            assert!(std::path::Path::new(&format!("assets/ui/scene{id}.png")).exists());
        }
        assert!(std::path::Path::new(&format!("assets/maps/card{}.png", cfg.map)).exists());
    }
}
#[test]
fn revival_and_joint_stability() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 3,
            skin: 1,
            skill: 4,
            ..default()
        },
    );
    g.update(&r, 1.);
    g.damage(3, 0, 400, false);
    assert_eq!(g.actors[0].hp, 42);
    g.damage(3, 0, 400, false);
    assert_eq!(g.actors[0].hp, 0);
    for _ in 0..120 {
        g.update(&r, 1. / 60.);
        let p = g.corpses[0].p;
        assert!(p.iter().all(|v| v.is_finite() && v.y >= -2014.));
        assert!(p[7].distance(p[6]) < 25.);
    }
    for _ in 0..30 {
        g.update(&r, 1. / 60.);
    }
    assert_eq!(g.actors[0].hp, 85);
    assert_eq!(g.corpses.len(), 1);
    for _ in 0..160 {
        g.update(&r, 1. / 60.);
    }
    assert!(g.corpses.is_empty());
}
#[test]
fn player_counts_are_valid() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    for id in [223, 225, 222, 224, 211, 210, 213, 212] {
        for _ in 0..19 {
            h.act(id, &mut g, &r);
            assert!((2..=12).contains(&h.cfg.count));
            assert!(h.cfg.allies < h.cfg.count && h.cfg.limit >= h.cfg.count);
        }
    }
}

#[test]
fn train_exit_and_spawn_clearance() {
    let r = rules();
    for map in 0..14 {
        let arena = Arena::new(map);
        for k in 0..=4 {
            for n in 0..[14, 10, 10, 2, 3][k] {
                let p = arena.node(k as u8, n);
                assert!(
                    arena.clear(p, false),
                    "map {map}, kind {k}, index {n}, {p:?}"
                );
            }
        }
    }
    let mut a = Soldier::new(false, &r);
    for _ in 0..100 {
        a.walk(&r, 1. / 60., 1., false, false);
    }
    assert!(a.pos.x > 800., "blocked at {:?}", a.pos);
}

#[test]
fn blood_feedback() {
    let r = rules();
    for level in 0..=2 {
        let mut g = Match::new(&r, Config::default());
        g.blood = level;
        g.stats[3].safe = 0.;
        g.stats[3].shield = true;
        g.actors[3].crouch = true;
        g.actors[3].aim = (g.actors[0].center() - g.actors[3].center()).normalize_or_zero();
        g.damage(0, 3, 5, false);
        assert!(g.fx.is_empty());
        g.stats[3].shield = false;
        g.damage(0, 3, 5, false);
        assert_eq!(g.fx.len(), [0, 1, 10][level as usize]);
        for _ in 0..250 {
            g.update(&r, 1. / 60.);
        }
        assert!(g.fx.is_empty());
    }
}
#[test]
fn weapon_shop_and_match() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    for id in [14, 321, 19, 404] {
        h.act(id, &mut g, &r);
    }
    assert_eq!(h.cfg.primary, 3);
    for id in [352, 24, 351, 351, 351, 407, 352, 9, 101] {
        h.act(id, &mut g, &r);
    }
    assert_eq!(
        (g.cfg.primary, g.cfg.secondary, g.actors[0].slot),
        (4, 7, 7)
    );
    for k in 0..66 {
        assert!(std::path::Path::new(&format!("assets/ui/icon{k}.png")).exists());
    }
}
#[test]
fn air_jump_is_limited() {
    let r = rules();
    let mut a = Soldier::new(false, &r);
    a.pos = Arena::new(2).node(4, 1);
    for i in 0..31 {
        a.walk(&r, 1. / 60., 0., i == 0 || i == 30, false);
    }
    assert!(a.v.y < 50.);
    for _ in 0..14 {
        a.walk(&r, 1. / 60., 0., false, false);
    }
    let before = a.v.y;
    a.walk(&r, 1. / 60., 0., true, false);
    assert!(a.v.y < before);
}
#[test]
fn train_red_light_platform() {
    let r = rules();
    for map in [2, 3] {
        let arena = Arena::new(map);
        for x in [900., 940., 995., 1220., 1270.] {
            // Previously all five probes missed the slab at this height.
            assert!(!arena.clear(Vec2::new(x, -1683.), false));
            for dt in [1. / 144., 1. / 60., 1. / 30., 0.05] {
                let mut a = Soldier::new(false, &r);
                a.map = map;
                a.pos = Vec2::new(x, -1590.);
                a.v.y = -590.;
                a.ground = false;
                assert!(arena.clear(a.pos, false), "{x}");
                for f in 0..90 {
                    a.walk(&r, dt, 0., false, f % 3 == 1);
                    assert!(
                        a.pos.y > -1640. && arena.clear(a.pos, a.crouch),
                        "{x} {f} {:?}",
                        a.pos
                    );
                }
                assert!(a.ground);
            }
        }
    }
}
#[test]
fn pause_continue_preserves_round() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    h.act(101, &mut g, &r);
    g.time = 17.;
    g.actors[0].hp = 42;
    g.score[0] = 3;
    for id in [110, 104] {
        h.act(104, &mut g, &r);
        assert!(g.paused);
        h.act(id, &mut g, &r);
        assert!(!g.paused);
        assert_eq!(
            (h.page, g.time, g.actors[0].hp, g.score[0]),
            (100, 17., 42, 3)
        );
    }
    h.act(104, &mut g, &r);
    h.act(102, &mut g, &r);
    assert_eq!(g.time, 0.);
    assert_eq!(g.score[0], 0);
    assert!(!g.paused);
}

#[test]
fn facility_deployment_and_respawn() {
    let r = rules();
    let arena = Arena::new(10);
    for mode in 2..5 {
        for side in 0..2 {
            let cfg = Config {
                mode,
                map: 10,
                side,
                count: 12,
                allies: 10,
                dyes: [2, 1],
                ..default()
            };
            let mut g = Match::new(&r, cfg);
            assert!(g.deploying());
            let mut skip = Match::new(&r, cfg);
            skip.deploy(deploy::END);
            for _ in 0..920 {
                if !g.deploying() {
                    break;
                }
                g.deploy(1. / 60.);
            }
            assert!(!g.deploying());
            assert_eq!(g.time, 0.);
            for (i, a) in g.actors.iter().enumerate() {
                assert_eq!(a.pos, skip.actors[i].pos);
                assert!(
                    a.pos.y < -1080. && arena.clear(a.pos, false),
                    "{i}: {:?}",
                    a.pos
                );
                assert_eq!(a.pos.x > 910., cfg.team(i) == 0);
            }
            let mut last = g.actors[0].pos;
            let mut changed = false;
            for _ in 0..20 {
                g.spawn(0, &r);
                let p = g.actors[0].pos;
                assert!(
                    p.y < -1080. && (0..8).any(|n| arena.node(2 - side as u8, n) == p),
                    "{side} {p:?}"
                );
                changed |= p != last;
                last = p;
                assert!(!g.deploying());
            }
            assert!(changed);
        }
    }
}
#[test]
fn roster_preserves_classes() {
    let mut c = Config::default();
    c.bots[4] = 3;
    c.remove_bot(3);
    assert_eq!(c.role(3), 3);
    c.join(1);
    assert_eq!(c.role(1), 3);
    while c.add_bot(1) {}
    assert_eq!(c.count, c.limit);
    assert!(!c.add_bot(0));
    c.join(0);
    assert_eq!(c.role(c.allies + 1), 3);
}
#[test]
fn class_loadouts_and_streaks() {
    let r = rules();
    assert_eq!(weapons(9).len(), 18);
    for skin in 0..4 {
        assert_eq!(weapons(skin).len(), 12);
        for reward in 1..=4 {
            let mut g = Match::new(
                &r,
                Config {
                    skin,
                    reward,
                    skill: reward,
                    ..default()
                },
            );
            assert_eq!(ARMS[g.actors[0].primary].class, skin);
            g.stats[0].ready = true;
            g.activate(0);
            assert!(!g.stats[0].ready);
            g.update(&r, 0.02);
        }
    }
}

#[test]
fn user_controls_facility_entry() {
    let r = rules();
    for side in 0..2 {
        let mut g = Match::new(
            &r,
            Config {
                map: 10,
                side,
                dyes: [2, 1],
                ..default()
            },
        );
        let mut keys = ButtonInput::<KeyCode>::default();
        let step =
            |g: &mut Match, k: &ButtonInput<KeyCode>| g.steer_entry(&r, 1. / 60., k, Vec2::X);
        for _ in 0..210 {
            step(&mut g, &keys)
        }
        let idle = g.actors[0].pos;
        for _ in 0..790 {
            step(&mut g, &keys)
        }
        assert_eq!(idle, g.actors[0].pos);
        assert!(g.deploying());
        if side == 1 {
            keys.press(KeyCode::KeyA);
            for _ in 0..205 {
                step(&mut g, &keys)
            }
            keys.release(KeyCode::KeyA);
            keys.press(KeyCode::KeyS);
            for _ in 0..115 {
                step(&mut g, &keys)
            }
            keys.release(KeyCode::KeyS);
            assert!(matches!(g.entry.phase, deploy::Phase::Duct));
        }
        keys.press(KeyCode::KeyD);
        for _ in 0..400 {
            if side == 0 && g.actors[0].pos.x >= 705. && g.actors[0].pos.x < 714. {
                keys.press(KeyCode::Space);
            }
            step(&mut g, &keys);
            if side == 0 && (g.actors[0].pos.x - 1810.).abs() < 32. {
                keys.press(KeyCode::KeyE);
            }
            keys.clear_just_pressed(KeyCode::Space);
            if !g.deploying() {
                break;
            }
        }
        assert!(!g.deploying(), "{:?}", g.actors[0].pos);
        let a = &mut g.actors[0];
        for _ in 0..90 {
            a.walk(&r, 1. / 60., 0., false, false);
        }
        assert!(
            a.ground && a.pos.y < -1080. && Arena::new(10).clear(a.pos, false),
            "{side} {:?}",
            a.pos
        );
    }
}
#[test]
fn pause_controls_and_hit_bearing() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    h.act(101, &mut g, &r);
    g.stats[0].safe = 0.;
    g.actors[3].pos = g.actors[0].pos + Vec2::X * 120.;
    g.impact(3, 0, 10, false, false);
    assert!(g.hits[0] > 0.);
    for id in [104, 112, 113, 114, 115, 111, 112] {
        h.act(id, &mut g, &r);
    }
    assert!(g.paused && !h.feedback && !h.quality && !h.settings);
    assert_eq!(h.volume, 7);
    assert_eq!(h.blood, g.blood);
    h.act(110, &mut g, &r);
    assert!(!g.paused);
}
#[test]
fn respawns_cover_each_flank() {
    let r = rules();
    let arena = Arena::new(10);
    let mut g = Match::new(
        &r,
        Config {
            map: 10,
            ..default()
        },
    );
    g.deploy(deploy::END);
    g.seed = 73431;
    for i in 0..g.actors.len() {
        let mut seen = [false; 8];
        let mut last = None;
        for _ in 0..120 {
            g.spawn(i, &r);
            let p = g.actors[i].pos;
            let index = (0..8)
                .find(|&n| arena.node(2 - g.stats[i].team as u8, n) == p)
                .unwrap();
            assert_ne!(last, Some(index));
            last = Some(index);
            seen[index] = true;
        }
        assert!(seen.iter().all(|v| *v));
    }
}

#[test]
fn vent_lift_and_medkit() {
    use deploy::Phase::*;
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 10,
            ..default()
        },
    );
    let step = |g: &mut Match, code: KeyCode, count: usize| {
        let mut keys = ButtonInput::default();
        keys.press(code);
        for _ in 0..count {
            g.steer_entry(&r, 1. / 60., &keys, Vec2::new(330., 0.));
            keys.clear();
        }
    };
    step(&mut g, KeyCode::KeyD, 100);
    assert!(g.actors[0].pos.x < 762.);
    step(&mut g, KeyCode::Space, 15);
    step(&mut g, KeyCode::KeyD, 53);
    assert!(g.actors[0].pos.x >= 1010., "{:?}", g.actors[0].pos);
    step(&mut g, KeyCode::KeyS, 9);
    assert!(g.entry.phase == Lab);
    let mut enter = ButtonInput::default();
    enter.press(KeyCode::KeyS);
    enter.press(KeyCode::KeyA);
    for _ in 0..50 {
        g.steer_entry(&r, 1. / 60., &enter, Vec2::X);
    }
    assert!(g.actors[0].crouch && g.actors[0].pos.x < 1000.);
    assert!(g.entry.phase == Crawl);
    assert_eq!(g.actors[0].hp, g.stats[0].max - 5);
    step(&mut g, KeyCode::KeyD, 410);
    assert!(g.entry.phase == Crawl && g.actors[0].crouch);
    step(&mut g, KeyCode::Space, 65);
    assert!(g.entry.phase == Lift);
    step(&mut g, KeyCode::KeyA, 65);
    assert!(g.entry.phase == Hall);
    step(&mut g, KeyCode::KeyD, 190);
    assert!(g.entry.phase == Lift && g.actors[0].pos.x <= 2506.);
    g.actors[0].aim = Vec2::Y;
    assert!(!g.entry_shot());
    g.actors[0].aim = Vec2::X;
    assert!(g.entry_shot());
    step(&mut g, KeyCode::KeyS, 50);
    assert!(g.entry.phase == Lift);
    step(&mut g, KeyCode::Space, 8);
    assert!(g.actors[0].v.y > 0.);
    step(&mut g, KeyCode::KeyD, 180);
    assert!(g.entry.injured && g.entry.phase == Debris);
    assert_eq!(g.actors[0].hp, g.stats[0].max / 5);
    assert!(
        (-1398.0..=-1355.).contains(&g.actors[0].pos.y),
        "{:?}",
        g.actors[0].pos
    );
    step(&mut g, KeyCode::KeyA, 104);
    assert!(
        g.entry.healed && g.actors[0].hp == g.stats[0].max,
        "{:?}",
        g.actors[0].pos
    );
    step(&mut g, KeyCode::KeyA, 180);
    assert!(!g.deploying() && g.actors[0].slot == g.cfg.primary);
}
#[test]
fn many_players_and_scroll() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    for i in 6..50 {
        h.act(500 + i % 2, &mut g, &r);
    }
    assert_eq!(h.cfg.count, 50);
    assert_eq!(h.rows, [19, 19]);
    let old = h.cfg.role(49);
    h.act(569, &mut g, &r);
    assert_ne!(old, h.cfg.role(49));
    for mode in 0..5 {
        let mut game = Match::new(&r, Config { mode, ..h.cfg });
        assert_eq!(game.actors.len(), 50);
        game.update(&r, 0.02);
        for i in 1..50 {
            nav::control(&mut game, &r, i, 1. / 60.);
        }
    }
    h.act(649, &mut g, &r);
    assert_eq!(h.cfg.count, 49);
    assert_eq!(h.rows[1], 18);
}
#[test]
fn input_in_resized_windows() {
    for (w, h) in [
        (1060., 596.),
        (1920., 1080.),
        (2560., 1080.),
        (1280., 1024.),
        (1440., 900.),
    ] {
        let size = Vec2::new(w, h);
        let scale = (w / 1060.).min(h / 596.);
        for p in [Vec2::ZERO, Vec2::new(277., 220.), Vec2::new(-344., -172.)] {
            assert!(logical_pointer(size, size * 0.5 + p * scale).distance(p) < 0.01);
        }
    }
}

#[test]
fn blue_roof_to_white_room_and_early_combat() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 10,
            side: 1,
            ..default()
        },
    );
    let step = |g: &mut Match, keys: &[KeyCode], frames: usize| {
        let mut k = ButtonInput::default();
        for key in keys {
            k.press(*key);
        }
        for _ in 0..frames {
            g.steer_entry(&r, 1. / 60., &k, Vec2::X);
            k.clear();
        }
    };
    use KeyCode::*;
    step(&mut g, &[KeyD], 307);
    assert!(g.fighting(4) && !g.fighting(0));
    let before = g.actors[4].pos + Vec2::X * 57.;
    g.actors[4].pos = before;
    step(&mut g, &[KeyS], 65);
    assert!(g.entry.phase == deploy::Phase::Hall);
    step(&mut g, &[KeyD], 29);
    step(&mut g, &[KeyE], 18);
    assert!(g.fighting(0) && g.deploying() && g.enemy(0, 4));
    assert_eq!(g.actors[4].pos, before);
    assert!(!g.enemy(4, 1));
    g.stats[4].safe = 0.;
    g.damage(0, 4, 999, false);
    assert_eq!(g.actors[4].hp, 0);
    for _ in 0..170 {
        g.update(&r, 1. / 60.);
        g.steer_entry(&r, 1. / 60., &default(), Vec2::X);
    }
    assert!(g.actors[4].hp > 0 && g.actors[4].pos.y < -1080.);
}
#[test]
fn original_blood_screen_tracks_regeneration() {
    let r = rules();
    let mut g = Match::new(&r, default());
    g.stats[0].max = 100;
    g.stats[0].since_hit = 0.;
    for (hp, alpha) in [(100, 0.), (51, 0.), (50, 0.1), (20, 0.64), (0, 1.)] {
        g.actors[0].hp = hp;
        assert!((view::blood_alpha(&g) - alpha).abs() < 0.001);
    }
    g.actors[0].hp = 20;
    for _ in 0..89 {
        g.update(&r, 1. / 30.);
    }
    assert_eq!(g.actors[0].hp, 20);
    let mut alpha = view::blood_alpha(&g);
    for _ in 0..330 {
        g.update(&r, 1. / 30.);
        let next = view::blood_alpha(&g);
        assert!(next <= alpha + 0.0001);
        alpha = next;
    }
    assert_eq!(alpha, 0.);
}
#[test]
fn weapon_ground_ratios() {
    let r = rules();
    let speed = |name: &str| {
        let i = r.guns.iter().position(|x| x.name == name).unwrap();
        r.guns[i].pace() * 220.
    };
    for (name, v) in [
        ("Knife", 250.),
        ("USP", 240.),
        ("MP5", 235.),
        ("M4", 225.),
        ("AK 47", 215.),
        ("AWP", 200.),
        ("Mini Gun", 150.),
    ] {
        assert!((speed(name) - v).abs() < 0.01);
    }
}

#[test]
fn all_66_weapons_reach_configured_run_and_crouch_speed() {
    let r = rules();
    let arena = Arena::new(2);
    let start = arena.node(1, 0);
    let flat = (-320..320)
        .map(|k| start + Vec2::X * k as f32)
        .find(|&p| {
            (0..125).all(|dx| {
                let q = p + Vec2::X * dx as f32;
                arena.clear(q, false) && !arena.clear(q - Vec2::Y, false)
            })
        })
        .expect("flat train platform");
    for (i, gun) in r.guns.iter().enumerate() {
        for bot in [false, true] {
            for low in [false, true] {
                let mut a = Soldier::new(bot, &r);
                a.slot = i;
                a.pos = flat;
                for _ in 0..20 {
                    a.walk(&r, 1. / 60., 1., false, low);
                }
                let expected = if low { 120. } else { 285. } * gun.speed / 220.;
                assert!(
                    a.ground && (a.v.x - expected).abs() < 0.1,
                    "{} bot={bot} crouch={low} {} vs {expected}",
                    gun.name,
                    a.v.x
                );
            }
        }
    }
}

#[test]
fn all_team_spawns_and_no_repeat() {
    let r = rules();
    for map in 0..14 {
        let arena = Arena::new(map);
        let mut g = Match::new(
            &r,
            Config {
                map,
                mode: 2,
                allies: 0,
                count: 2,
                ..default()
            },
        );
        if g.deploying() {
            g.deploy(deploy::END);
        }
        let mut counts = [0; 2];
        for i in 0..2 {
            let side = g.cfg.flank(i);
            let kind = 1 + side as u8;
            let count = arena.spawn_count(kind);
            let mut seen = std::collections::HashSet::new();
            let mut last = None;
            for _ in 0..200 {
                g.spawn(i, &r);
                let p = g.actors[i].pos;
                assert!(arena.clear(p, false), "map {map} side {side} {p:?}");
                assert_ne!(last, Some(p), "map {map} repeated spawn");
                if map == 11 {
                    assert!(g.actors[i].chute && p.y > -1000. && (p.x < 1440.) == (side == 0));
                } else {
                    assert!((0..count).any(|n| arena.node(kind, n) == p));
                }
                last = Some(p);
                seen.insert((p.x as i32, p.y as i32));
            }
            assert_eq!(seen.len(), count, "map {map} side {side}");
            counts[side] = seen.len();
        }
        println!("map {map} {counts:?}");
    }
}
#[test]
fn jet_jump_and_sniper_pan() {
    let r = rules();
    for map in [8, 9] {
        let mut a = Soldier::new(false, &r);
        a.map = map;
        a.pos = Vec2::new(1384., -1094.);
        a.walk(&r, 1. / 60., 0., true, false);
        assert!(a.v.y > 680.);
        let mut apex = a.pos.y;
        for _ in 0..130 {
            a.walk(&r, 1. / 60., 0., false, false);
            apex = apex.max(a.pos.y);
        }
        assert!(apex > -760., "{apex}");
        let mouse = Vec2::X * 400.;
        a.slot = 41;
        assert_eq!(play::look_at(&a, mouse).x - a.pos.x, 400.);
        assert_eq!(play::look_at(&a, -mouse).x - a.pos.x, -400.);
        a.slot = 0;
        assert_eq!(play::look_at(&a, mouse).x - a.pos.x, 200.);
    }
}
#[test]
fn stealth_retains_crouch_walk_and_breaks_on_damage() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            skin: 0,
            skill: 3,
            primary: 41,
            slot: 41,
            ..default()
        },
    );
    g.actors[0].ground = true;
    g.actors[0].crouch = true;
    for _ in 0..170 {
        g.update(&r, 1. / 60.);
    }
    assert!(g.stats[0].hidden);
    g.actors[0].v.x = 90.;
    g.update(&r, 1. / 60.);
    assert!(g.stats[0].hidden);
    g.impact(3, 0, 10, false, false);
    assert!(!g.stats[0].hidden && g.stats[0].fade == 0.);
}

#[test]
fn gravity_in_both_roof_shafts() {
    use deploy::Phase::*;
    let r = rules();
    for right in [false, true] {
        let mut g = Match::new(
            &r,
            Config {
                map: 10,
                side: 1,
                ..default()
            },
        );
        g.deploy(3.);
        g.entry.phase = Roof;
        g.actors[0].ground = true;
        g.actors[0].pos = Vec2::new(if right { 1656. } else { 112. }, -389.);
        let mut keys = ButtonInput::default();
        keys.press(if right { KeyCode::KeyD } else { KeyCode::KeyA });
        g.steer_entry(&r, 1. / 60., &keys, Vec2::X);
        assert!(matches!(g.entry.phase, Shaft | RoofDuct));
        keys.reset_all();
        keys.press(KeyCode::KeyW);
        for _ in 0..23 {
            let old = g.actors[0].pos;
            g.steer_entry(&r, 1. / 60., &keys, Vec2::X);
            assert!(g.actors[0].crouch && g.actors[0].pos.y < old.y);
            assert!(old.distance(g.actors[0].pos) < 11.);
        }
        keys.reset_all();
        for _ in 0..56 {
            g.steer_entry(&r, 1. / 60., &keys, Vec2::X);
        }
        assert!(if right {
            g.entry.phase == Hall
        } else {
            g.entry.phase == Duct
        });
        assert!(g.actors[0].ground);
    }
}

#[test]
fn vent_exposure_and_unassisted_drop() {
    let r = rules();
    for hz in [30, 60, 120] {
        let mut g = Match::new(
            &r,
            Config {
                map: 10,
                ..default()
            },
        );
        let dt = 1. / hz as f32;
        g.entry.phase = deploy::Phase::Lab;
        g.actors[0].pos = Vec2::new(1018., -699.);
        g.actors[0].ground = true;
        let mut k = ButtonInput::default();
        k.press(KeyCode::KeyS);
        let start = g.actors[0].hp;
        for _ in 0..(hz * 3 / 2) {
            g.steer_entry(&r, dt, &k, Vec2::X);
        }
        assert_eq!(g.actors[0].hp, start - 15);
        assert!(g.entry.phase == deploy::Phase::Lab);
        k.press(KeyCode::KeyA);
        for _ in 0..hz {
            g.steer_entry(&r, dt, &k, Vec2::X);
            if !g.actors[0].ground {
                break;
            }
        }
        assert!(!g.actors[0].ground && g.actors[0].pos.x <= 998.);
        k.reset_all();
        let x = g.actors[0].pos.x;
        for n in 2..=hz / 3 {
            g.steer_entry(&r, dt, &k, Vec2::X);
            let a = &g.actors[0];
            assert!(a.crouch && a.pos.x == x && !a.ground);
            let expected = -699. - 0.5 * 765. * (n as f32 * dt).powi(2);
            assert!((a.pos.y - expected).abs() < 0.01, "{} {expected}", a.pos.y);
        }
        for _ in 0..hz {
            g.steer_entry(&r, dt, &k, Vec2::X);
        }
        assert_eq!(g.actors[0].pos.y, -789.);
        let hp = g.actors[0].hp;
        for _ in 0..hz {
            g.steer_entry(&r, dt, &k, Vec2::X);
        }
        assert_eq!(g.actors[0].hp, hp);
    }
}
#[test]
fn sight_by_difficulty() {
    for slot in 0..ARMS.len() {
        assert_eq!(nav::sight(slot, 0), 240.);
        assert_eq!(nav::sight(slot, 1), 300.);
        assert_eq!(nav::sight(slot, 2), 360.);
        assert_eq!(nav::sight(slot, 3), nav::sight(slot, 4));
    }
    assert_eq!(nav::sight(41, 3), 1020.);
    assert_eq!(nav::sight(3, 3), 795.);
}

#[test]
fn shaft_to_field_conserves_control() {
    let r = rules();
    for hz in [30, 60, 120] {
        let dt = 1. / hz as f32;
        for right in [false, true] {
            let mut g = Match::new(
                &r,
                Config {
                    map: 10,
                    ..default()
                },
            );
            g.deploy(13.95);
            g.entry.phase = deploy::Phase::Fall;
            g.entry.shot = true;
            g.entry.elevator = 18.;
            g.actors[0].pos = Vec2::new(2600., -720.);
            g.actors[0].v = Vec2::NEG_Y * 150.;
            g.actors[0].ground = false;
            let mut keys = ButtonInput::default();
            if right {
                keys.press(KeyCode::KeyD);
            }
            for _ in 0..hz * 3 {
                g.steer_entry(&r, dt, &keys, Vec2::NEG_X * 220.);
                if g.entry.injured {
                    break;
                }
            }
            let pos = g.actors[0].pos;
            assert!(
                g.entry.injured && (-1398.0..=-1355.).contains(&pos.y),
                "{hz} {right} {pos:?}"
            );
            assert!(Arena::new(10).clear(pos, false));
            keys.reset_all();
            keys.press(KeyCode::KeyA);
            for _ in 0..hz * 9 {
                let prev = g.actors[0].pos;
                g.steer_entry(&r, dt, &keys, Vec2::NEG_X * 220.);
                let now = g.actors[0].pos;
                assert!(
                    (now.x - prev.x).abs() <= dt * 320. + 0.1,
                    "{prev:?} {now:?}"
                );
                if g.fighting(0) {
                    assert!(now.x > 1617. && now.x <= 1630. && g.actors[0].v.x < 0.);
                    assert!(g.entry.healed);
                    break;
                }
            }
            assert!(g.fighting(0), "{hz} {right} {:?}", g.actors[0].pos);
        }
    }
}

#[test]
fn fatal_surfaces_and_safe_spawns() {
    let r = rules();
    for (map, x, y) in [
        (2, 80., 1885.),
        (3, 80., 1885.),
        (4, 150., 1242.),
        (5, 150., 1242.),
        (11, 900., 1355.),
        (12, 900., 1355.),
        (13, 900., 1355.),
    ] {
        let arena = Arena::new(map);
        for k in 0..=2 {
            for n in 0..arena.spawn_count(k) {
                let p = arena.node(k, n);
                assert!(!arena.fatal(p), "bad spawn {map} {p:?}");
            }
        }
        let mut g = Match::new(&r, Config { map, ..default() });
        g.actors[0].pos = Vec2::new(x, -y);
        g.flag[0] = Some(0);
        g.update(&r, 0.016);
        assert_eq!(g.actors[0].hp, 0, "{map}");
        assert_eq!(g.deaths[0], 1);
        assert!(g.flag[0].is_none());
        let before = g.corpses[0].p[6];
        for _ in 0..12 {
            g.update(&r, 1. / 60.);
        }
        assert!(g.corpses[0].p[6].x < before.x);
        for _ in 0..150 {
            g.update(&r, 1. / 60.);
        }
        assert!(g.actors[0].hp > 0);
        assert_eq!(g.deaths[0], 1);
    }
}
#[test]
fn bot_empty_guns_seek_ammo_and_switch() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 2,
            ..default()
        },
    );
    let a = &mut g.actors[1];
    let pri = 3;
    let sec = 0;
    a.primary = pri;
    a.secondary = sec;
    a.slot = pri;
    for k in [pri, sec] {
        a.mags[k] = Mag {
            rounds: 0,
            spare: 0,
        };
    }
    let target = g.supply_goal(1).unwrap();
    g.actors[1].pos = target;
    g.take_supplies(false);
    assert!(g.actors[1].mags[pri].spare > 0 && g.actors[1].mags[sec].spare > 0);
    g.actors[1].mags[pri].spare = 0;
    nav::control(&mut g, &r, 1, 1. / 60.);
    assert_eq!(g.actors[1].slot, sec);
    g.actors[1].hp = 1;
    let target = g.supply_goal(1).unwrap();
    g.actors[1].pos = target;
    g.take_supplies(false);
    assert!(g.actors[1].hp > 1);
}
#[test]
fn missile_travels_and_detonates() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            count: 2,
            allies: 0,
            ..default()
        },
    );
    let slot = r.guns.iter().position(|a| a.name == "RPG").unwrap();
    let p = Vec2::new(430., -1620.);
    g.actors[1].pos = p + Vec2::new(175., -34.);
    g.stats[1].safe = 0.;
    g.rockets
        .push(projectile::Rocket::new(0, slot, &r.guns[slot], p, Vec2::X));
    g.fly_rockets(1. / 60.);
    assert!(!g.rockets.is_empty());
    assert_eq!(g.actors[1].hp, g.stats[1].max);
    for _ in 0..12 {
        g.fly_rockets(1. / 60.);
    }
    assert!(g.rockets.is_empty() && g.actors[1].hp < g.stats[1].max);
}

#[test]
fn chute_approach_and_landing() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 11,
            count: 50,
            allies: 24,
            ..default()
        },
    );
    let arena = Arena::new(11);
    for _ in 0..360 {
        g.time += 1. / 30.;
        for i in 0..50 {
            if !g.actors[i].chute {
                continue;
            }
            if i == 0 {
                g.actors[i].walk(&r, 1. / 30., 0., false, false);
                assert_eq!(g.actors[i].pos.x, 1286.);
            } else {
                nav::control(&mut g, &r, i, 1. / 30.);
            }
            let a = &g.actors[i];
            assert!(
                arena.clear(a.pos, false) && !arena.fatal(a.pos) && a.v.y >= -120.01,
                "{i} {:?}",
                a.pos
            );
        }
    }
    for a in &g.actors {
        assert!(!a.chute && a.ground && a.pos.y > -1250., "{:?}", a.pos);
    }
}
#[test]
fn foundry_timing_and_timber_passage() {
    let r = rules();
    for map in [0, 1] {
        let mut g = Match::new(&r, Config { map, ..default() });
        g.actors[0].pos = Vec2::new(1300., -530.);
        g.stats[0].safe = 0.;
        g.time = 0.97;
        let h = g.actors[0].hp;
        g.update(&r, 0.01);
        assert_eq!(g.actors[0].hp, h);
        g.time = 1.1;
        g.update(&r, 0.01);
        assert_eq!(g.actors[0].hp, h - 20);
        g.actors[0].pos.y = -725.;
        g.update(&r, 0.01);
        assert_eq!(g.actors[0].hp, 0);
    }
    for map in [6, 7] {
        let arena = Arena::new(map);
        for (x, y, dir) in [(1336., -906., 1.), (1504., -923., -1.)] {
            let mut a = Soldier::new(false, &r);
            a.map = map;
            a.reset_launch(Vec2::new(x, y));
            for _ in 0..45 {
                a.walk(&r, 1. / 60., dir, false, false);
            }
            assert!(
                !a.crouch && a.ground && (a.pos.x - 1420.) * dir < -40.,
                "{map} {:?} standing",
                a.pos
            );
            let mut inside = false;
            for _ in 0..105 {
                a.walk(&r, 1. / 60., dir, false, !inside);
                if (a.pos.x - 1420.).abs() < 30. {
                    inside = true;
                    assert!(a.crouch && a.ground && !arena.clear(a.pos, false));
                }
                assert!(arena.clear(a.pos, a.crouch));
            }
            assert!(
                inside && !a.crouch && (a.pos.x - 1420.) * dir > 65.,
                "{map} {:?} exit",
                a.pos
            );
        }
    }
}
#[test]
fn leave_facility_edge() {
    let r = rules();
    for low in [false, true] {
        let mut a = Soldier::new(false, &r);
        a.map = 10;
        a.reset_launch(Vec2::new(760., -630.));
        a.walk(&r, 1. / 60., -1., false, low);
        assert!(!a.ground && a.v.y < 0.);
        let y = a.pos.y;
        for _ in 0..8 {
            a.walk(&r, 1. / 60., -1., false, low);
        }
        assert!(a.pos.y < y - 5. && !a.ground);
    }
}
#[test]
fn steady_slopes() {
    let r = rules();
    let mut failures = vec![];
    for (maps, left, right) in [
        (0..=1, (1432., -679.), (1576., -699.)),
        (2..=3, (544., -1532.), (688., -1480.)),
        (4..=5, (232., -581.), (592., -692.)),
        (6..=7, (328., -836.), (1024., -726.)),
        (8..=9, (1528., -774.), (2320., -942.)),
        (10..=10, (770., -628.), (874., -618.)),
        (11..=11, (1264., -1115.), (1624., -1220.)),
        (12..=13, (1624., -1242.), (1816., -1302.)),
    ] {
        for map in maps {
            let arena = Arena::new(map);
            for (from, to, dir) in [(left, right, 1.), (right, left, -1.)] {
                let mut start = Vec2::from(from);
                start.y += 15.;
                for _ in 0..35 {
                    if !arena.clear(start - Vec2::Y, false) {
                        break;
                    }
                    start.y -= 1.;
                }
                assert!(
                    arena.clear(start, false) && !arena.clear(start - Vec2::Y, false),
                    "{map} {start:?}"
                );
                for low in [false, true] {
                    for dt in [1. / 60., 1. / 144.] {
                        let mut a = Soldier::new(false, &r);
                        a.map = map;
                        a.reset_launch(start);
                        for _ in 0..1600 {
                            a.walk(&r, dt, dir, false, low);
                            if !a.ground
                                || a.crouch != low
                                || a.mantle > 0.
                                || !arena.clear(a.pos, low)
                                || a.v.x * dir <= 0.
                            {
                                failures.push((map, dir, low, dt, a.pos, a.v));
                                break;
                            }
                            if (a.pos.x - to.0) * dir >= 0. {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures {:?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
}
#[test]
fn strike_sweeps_bodies_and_spares_team() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            skills: false,
            ..default()
        },
    );
    for i in [1, 3] {
        g.actors[i].pos = Vec2::new(830., -1300.);
        g.stats[i].safe = 0.;
    }
    g.effects.push(Field {
        owner: 0,
        id: 43,
        life: 3.,
        pos: Vec2::new(830., -1170.),
        wait: 0.,
    });
    g.update(&r, 0.05);
    assert_eq!(g.actors[3].hp, 0);
    assert_eq!(g.actors[1].hp, g.stats[1].max);
    assert_eq!(g.stats[0].kills, 1);
}

#[test]
fn parachutes_allow_combat_and_manual_steering() {
    let r = rules();
    let mut g = Match::new(
        &r,
        Config {
            map: 11,
            count: 2,
            allies: 0,
            difficulty: 3,
            ..default()
        },
    );
    let mut fired = [false; 2];
    g.actors[1].primary = 3;
    g.actors[1].slot = 3;
    for _ in 0..150 {
        let dt = 1. / 60.;
        g.time += dt;
        let p = &mut g.actors[0];
        p.walk(&r, dt, 0., false, false);
        fired[0] |= p.trigger(&r, dt, true, false);
        let (shoot, reload, _) = nav::control(&mut g, &r, 1, dt);
        fired[1] |= g.actors[1].trigger(&r, dt, shoot, reload);
    }
    assert!(g.actors.iter().all(|a| a.chute));
    assert_eq!(fired, [true, true]);
    let p = &mut g.actors[0];
    let x = p.pos.x;
    for _ in 0..30 {
        p.walk(&r, 1. / 60., -1., false, false);
    }
    assert!(p.pos.x < x - 60.);
    for _ in 0..60 {
        p.walk(&r, 1. / 60., 1., false, false);
    }
    assert!(p.pos.x > x);
}

#[test]
fn options_volume_toggles_and_reset_preserve_match() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    for action in [101, 104, 112, 123, 117, 118, 111, 106, 114, 113] {
        h.act(action, &mut g, &r);
    }
    assert!(g.paused && h.settings && !h.voices && !h.radar && !h.dolls);
    assert_eq!(h.volume, 3);
    h.act(1050, &mut g, &r);
    assert!(h.audio && h.voices && h.radar && h.quality && h.dolls && h.feedback);
    assert_eq!((h.volume, g.blood), (8, 2));
    h.act(112, &mut g, &r);
    assert!(g.paused && !h.settings);
}

#[test]
fn large_rosters() {
    let r = rules();
    let mut h = menu::Hub::new();
    let mut g = Match::new(&r, h.cfg);
    for i in 6..128 {
        h.act(500 + i % 2, &mut g, &r);
    }
    assert_eq!(h.cfg.count, 128);
    let old = h.cfg.role(127);
    h.act(2127, &mut g, &r);
    assert_ne!(old, h.cfg.role(127));
    for mode in 0..5 {
        for map in 0..14 {
            let mut game = Match::new(&r, Config { mode, map, ..h.cfg });
            game.update(&r, 0.02);
            for i in 1..128 {
                if game.fighting(i) {
                    nav::control(&mut game, &r, i, 1. / 60.);
                }
            }
        }
    }
    h.act(2327, &mut g, &r);
    assert_eq!(h.cfg.count, 127);
}

#[test]
fn moving_maps_clear_corpses() {
    let r = rules();
    for map in [2, 4, 5, 11, 12, 13] {
        let mut g = Match::new(&r, Config { map, ..default() });
        g.stats[0].safe = 0.;
        g.actors[0].pos.x = 115.;
        g.damage(3, 0, 999, false);
        let d = &mut g.corpses[0];
        for _ in 0..40 {
            d.step(1. / 60., map)
        }
        assert!(d.p[6].x < -120., "{map} {:?}", d.p[6]);
    }
}
#[test]
fn village_spawn_walk() {
    let r = rules();
    let arena = Arena::new(6);
    for side in 1..=2 {
        for n in 0..arena.spawn_count(side) {
            let mut a = Soldier::new(false, &r);
            a.map = 6;
            a.reset_launch(arena.node(side, n));
            for _ in 0..160 {
                a.walk(&r, 1. / 60., if side == 1 { 1. } else { -1. }, false, false);
                assert!(
                    a.v.y <= 0. && a.mantle <= 0.,
                    "launch {side} {n} {:?} {:?}",
                    a.pos,
                    a.v
                );
            }
        }
    }
}
#[test]
fn cockpit_crawl() {
    let r = rules();
    for map in [4, 5] {
        for (x, y, d) in [(1984., -828., 1.), (2536., -723., -1.)] {
            let mut a = Soldier::new(false, &r);
            a.map = map;
            a.reset_launch(Vec2::new(x, y));
            for _ in 0..155 {
                a.walk(&r, 1. / 60., d, false, false);
            }
            assert!((a.pos.x - 2100.) * d < 0., "{map} {x} stand {:?}", a.pos);
            for _ in 0..330 {
                a.walk(&r, 1. / 60., d, false, true);
                if (a.pos.x - 2260.) * d > 260. {
                    break;
                }
            }
            assert!((a.pos.x - 2260.) * d > 260., "{map} {x} crawl {:?}", a.pos);
        }
    }
}

#[test]
fn all_machine_guns_use_belt() {
    let r = rules();
    let mut count = 0;
    for k in weapons(3) {
        if ARMS[k].kind != "Machine Gun" {
            continue;
        }
        count += 1;
        let mut g = Match::new(
            &r,
            Config {
                skin: 3,
                primary: k,
                slot: k,
                skill: 3,
                skills: true,
                ..default()
            },
        );
        let a = &mut g.actors[0];
        let total = a.mags[k].spare + a.mags[k].rounds;
        for shot in 0..total {
            assert!(
                a.fire_weapon(&r, 1.1, true, true, 3, 0),
                "{} {shot}",
                r.guns[k].name
            );
            assert_eq!(a.reload, 0.);
        }
        assert!(!a.fire_weapon(&r, 1.1, true, false, 3, 0));
        a.mags[k].spare = 7;
        assert!(a.fire_weapon(&r, 1.1, true, false, 3, 0));
        assert_eq!(a.mags[k].rounds + a.mags[k].spare, 6);
    }
    assert_eq!(count, 6);
}
#[test]
fn spread_and_location() {
    use play::Hit;
    let r = rules();
    let k = r.guns.iter().position(|g| g.name == "AWP").unwrap();
    let mut a = Soldier::new(false, &r);
    a.slot = k;
    let mag = load_mag(&r.guns[k], 0, 29, 0);
    assert_eq!((mag.rounds, mag.spare), (1, 6));
    let still = a.spread().1;
    a.crouch = true;
    assert!(a.spread().1 < still);
    a.crouch = false;
    a.ground = false;
    assert!(a.spread().1 > still);
    a.ground = true;
    assert!(a.trigger(&r, 0., true, false));
    assert!(a.spread().1 > still);
    assert_eq!(a.arm_frame(&r.guns[k]), 233);
    assert!(Hit::Head.multiplier(false, true, k) > 1.89);
    for (point, part) in [
        (a.head(), Hit::Head),
        (a.center(), Hit::Chest),
        (a.pos + Vec2::Y * 9., Hit::Leg),
    ] {
        assert_eq!(
            play::hit_zone(point - Vec2::X * 90., Vec2::X, &a, 100.)
                .unwrap()
                .1,
            part
        );
    }
}
#[test]
fn airborne_loadouts_engage() {
    let r = rules();
    for k in (0..66).filter(|&k| ARMS[k].class != 9) {
        let mut g = Match::new(
            &r,
            Config {
                map: 11,
                count: 2,
                allies: 0,
                difficulty: 3,
                ..default()
            },
        );
        let p = g.actors[0].pos;
        let a = &mut g.actors[1];
        a.pos = p + Vec2::new(185., -105.);
        a.aim = Vec2::X;
        a.primary = k;
        a.slot = k;
        a.secondary = 0;
        let mut shot = false;
        for _ in 0..60 {
            g.time += 1. / 60.;
            g.actors[0].walk(&r, 1. / 60., 0., false, false);
            shot |= nav::control(&mut g, &r, 1, 1. / 60.).0;
        }
        assert!(shot && g.actors[1].chute, "{}", r.guns[k].name);
    }
}
