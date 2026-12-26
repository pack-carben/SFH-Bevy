use super::*;
#[derive(Component)]
pub struct Piece(usize, usize);
#[derive(Component)]
pub struct Label(usize);

pub const INK: u32 = 0x101b29;
pub const CYAN: u32 = 0x4ce5ed;

pub const GOLD: u32 = 0xffcc64;
pub const WHITE: u32 = 0xf5f6ed;
pub fn rgb(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn image(
    c: &mut Commands,
    server: &AssetServer,
    name: &'static str,
    w: f32,
    h: f32,
    y: f32,
    z: f32,
    alpha: f32,
) {
    let mut s = Sprite::from_image(server.load(name));
    s.custom_size = Some(Vec2::new(w, h));
    s.color = Color::srgba(1., 1., 1., alpha);
    c.spawn((s, Transform::from_xyz(0., y, z)));
}
pub fn setup(mut c: Commands, assets: Res<AssetServer>) {
    c.spawn((
        Camera2d,
        OrthographicProjection {
            scaling_mode: bevy::render::camera::ScalingMode::AutoMin {
                min_width: 1060.,
                min_height: 596.,
            },
            ..OrthographicProjection::default_2d()
        },
    ));
    c.spawn((world::Scroll, Transform::default(), Visibility::Inherited));
    for i in 0..120 {
        let t = i as f32 / 120.;
        c.spawn((
            Sprite::from_color(
                Color::srgb(0.17 + 0.83 * t, 0.33 + 0.43 * t, 0.46 + 0.03 * t),
                Vec2::new(1060., 6.),
            ),
            Transform::from_xyz(0., 298. - 5. * i as f32, -20.),
        ));
    }
    image(&mut c, &assets, "clouds.png", 1160., 700., -20., -18., 0.55);
    rig::spawn(&mut c, &assets);
    doll::setup(&mut c);
    for i in 0..MAX_PLAYERS {
        for k in 1..3 {
            let size = [(43., 6.), (41., 4.)][k - 1];
            c.spawn((
                Moving,
                Piece(i, k),
                Sprite::from_color(rgb(INK), Vec2::new(size.0, size.1)),
                Transform::from_xyz(0., 0., 4. + k as f32 * 0.2),
            ));
        }
    }
    for i in 0..12 {
        c.spawn((Badge(i), Sprite::default(), Visibility::Hidden));
    }
    for k in 0..3 {
        c.spawn((
            Letter(k),
            Text2d::new(["A", "B", "C"][k]),
            TextFont {
                font: assets.load("title.ttf"),
                font_size: 14.,
                ..default()
            },
            TextColor(rgb(WHITE)),
            Visibility::Hidden,
        ));
    }
    for (id, x, y, font) in [(4, 0., 140., 21.), (5, 0., 176., 14.)] {
        c.spawn((
            Label(id),
            Text2d::new(""),
            TextFont {
                font: assets.load("title.ttf"),
                font_size: font * 0.85,
                ..default()
            },
            TextColor(rgb(if id == 0 {
                CYAN
            } else if id == 4 || id == 3 {
                GOLD
            } else {
                WHITE
            })),
            Transform::from_xyz(x, y, 12.),
        ));
    }
}
#[derive(Component)]
pub struct ArenaArt;
pub fn sync(
    mut c: Commands,
    assets: Res<AssetServer>,
    game: Res<Match>,
    mut last: Local<Option<usize>>,
    old: Query<Entity, With<ArenaArt>>,
    mut q: Query<(&Piece, &mut Transform, &mut Visibility, &mut Sprite)>,
) {
    let g = &*game;
    let map = g.cfg.map;
    let art_id = map;
    if *last != Some(art_id) {
        *last = Some(art_id);
        for e in &old {
            c.entity(e).despawn();
        }
        let arena = Arena::new(map);
        if let Some(ids) = motion::layers(map) {
            motion::background(&mut c, &assets, map, ids);
        } else {
            let bg = match map {
                0 | 1 => 1188,
                6 | 7 => 845,
                8 | 9 | 10 => 844,
                _ => 828,
            };
            let mut back = Sprite::from_image(assets.load(format!("maps/{bg}.png")));
            back.custom_size = Some(Vec2::new(1150., 600.));
            c.spawn((ArenaArt, back, Transform::from_xyz(0., 0., -17.)));
        }
        let mut sprite = Sprite::from_image(assets.load(if map <= 1 {
            "world/foundry.png".to_string()
        } else if map == 10 {
            "world/entry.png".to_string()
        } else {
            format!("world/{}.png", arena.id)
        }));
        sprite.custom_size = Some(arena.size);
        if [1, 3, 7, 9, 13].contains(&map) {
            sprite.color = Color::srgb(0.6, 0.69, 0.9);
        }
        c.spawn((
            Moving,
            ArenaArt,
            sprite,
            Transform::from_xyz(arena.size.x * 0.5, -arena.size.y * 0.5, -12.),
        ));
    }
    for (p, mut tr, mut vis, mut sprite) in &mut q {
        let Piece(i, k) = *p;
        *vis = Visibility::Hidden;
        if i >= g.actors.len() {
            continue;
        }
        let a = &g.actors[i];
        let s = &g.stats[i];
        if !g.fighting(i) || a.hp <= 0 || s.hidden && i != 0 {
            continue;
        }
        let team = g.bar_color(i);
        let mut pos = a.pos
            + Vec2::Y
                * if a.crouch {
                    60.0_f32.max(a.head().y - a.pos.y + 22.)
                } else {
                    81.
                };
        sprite.color = rgb(match k {
            1 => INK,
            2 if s.safe > 0. && g.cfg.mode != 1 => WHITE,
            _ => team,
        });
        let boss = g.cfg.mode == 1 && g.jug == i;
        let width = if boss { 1.45 } else { 1. };
        tr.scale = Vec3::new(width, if boss { 1.5 } else { 1. }, 1.);
        if k == 2 {
            let fraction = a.hp as f32 / s.max as f32;
            tr.scale.x *= fraction;
            pos.x -= 20. * width * (1. - fraction);
        }
        tr.translation.x = pos.x;
        tr.translation.y = pos.y;
        *vis = Visibility::Visible;
    }
}
pub fn labels(g: Res<Match>, mut q: Query<(&Label, &mut Text2d)>) {
    let p = &g.actors[0];
    let s = &g.stats[0];
    for (id, mut t) in &mut q {
        let v = match id.0 {
            4 if !g.fighting(0) => String::new(),
            4 => {
                if p.hp <= 0 {
                    format!("RESPAWN   {:.1}", s.dead)
                } else if g.flag[g.stats[0].team] == Some(0) {
                    "RETURN TO YOUR BASE".into()
                } else {
                    String::new()
                }
            }
            5 if !g.fighting(0) => g.entry_hint().into(),
            5 => match g.cfg.mode {
                4 => (0..3)
                    .map(|k| {
                        format!(
                            "{}  {}  {}%",
                            ["A", "B", "C"][k],
                            if g.control[k] < 0 {
                                "OPEN"
                            } else {
                                NAMES[g.cfg.dyes[g.control[k] as usize]]
                            },
                            (g.progress[k].abs() * 100.) as i32
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("        "),
                1 => format!("JUGGERNAUT   #{}", g.jug + 1),
                _ => String::new(),
            },
            6 => MODES[g.cfg.mode].into(),
            _ => MAPS[g.cfg.map].into(),
        };
        if t.0 != v {
            t.0 = v;
        }
    }
}
// A short moving pulse. All segments are clipped to the unobstructed muzzle-to-hit interval.
#[derive(Component)]
pub struct Trail {
    origin: Vec2,
    dir: Vec2,
    distance: f32,
    age: f32,
    speed: f32,
    length: f32,
    dashed: bool,
    index: u8,
}
impl Trail {
    fn span(&self) -> (f32, f32) {
        let head = self.age * self.speed;
        let k = (self.index % 12) as f32;
        let unit = self.length / 12.;
        let clip = |x: f32| x.clamp(0., self.distance);
        (clip(head - (k + 1.) * unit), clip(head - k * unit))
    }
}
#[derive(Component)]
pub struct Vapor {
    a: Vec2,
    b: Vec2,
    lift: Vec2,
    alpha: f32,
    age: f32,
}
#[derive(Component)]
pub struct Impact {
    age: f32,
    delay: f32,
}
pub fn spark(c: &mut Commands, pos: Vec2, slot: usize) {
    let delay = if OPTICS[slot].kind == Kind::Smoke {
        0.
    } else {
        0.035
    };
    let scale = if ARMS[slot].kind == "Sniper" {
        1.25
    } else {
        0.85
    };
    c.spawn((
        Moving,
        Impact { age: 0., delay },
        Sprite::default(),
        Transform::from_translation(pos.extend(6.4)).with_scale(Vec3::splat(scale)),
        Visibility::Hidden,
    ));
}
fn smoke(c: &mut Commands, p: Vec2, dir: Vec2, len: f32, fx: Optics) {
    let seed = (p.x * 31. + p.y * 7. + len * 3.).abs() as usize;
    let lift = |i| 0.2 + 0.3 * weather::hash(seed + i);
    for i in 0..(len / 30.).ceil() as usize {
        let a = p + dir * (i as f32 * 30.);
        let b = p + dir * ((i + 1) as f32 * 30.).min(len);
        for j in 0..2 {
            let noise = weather::hash(seed + i * 23 + j);
            let at = a.lerp(b, noise);
            let size = 0.75 + noise * 1.9;
            let drift = weather::hash(seed + i * 71 + j * 17);
            let at = at + dir.perp() * (drift - 0.5) * 5.;
            c.spawn((
                Moving,
                Vapor {
                    a: at,
                    b: at + Vec2::from_angle(drift * 4.).rotate(dir) * size,
                    lift: Vec2::splat(lift(i) + drift * 1.25 - 0.48),
                    alpha: 0.75,
                    age: 0.,
                },
                Sprite::from_color(
                    rgb(if j == 0 { 0xeceadd } else { 0x706d62 }),
                    Vec2::new(1., size * 0.5),
                ),
                Transform::from_translation(at.extend(6.3)),
            ));
        }
        for (layer, (w, col, alpha)) in fx.layers.into_iter().enumerate() {
            c.spawn((
                Moving,
                Vapor {
                    a,
                    b,
                    lift: Vec2::new(lift(i), lift(i + 1)),
                    alpha,
                    age: 0.,
                },
                Sprite::from_color(rgb(col).with_alpha(alpha), Vec2::new(1., w)),
                Transform::from_translation(((a + b) * 0.5).extend(6. + layer as f32 * 0.1)),
            ));
        }
    }
}
pub fn shot(c: &mut Commands, start: Vec2, end: Vec2, slot: usize) {
    let d = end - start;
    let distance = d.length();
    if distance < 1. {
        return;
    }
    let fx = OPTICS[slot];
    if fx.kind == Kind::None {
        return;
    }
    if fx.kind == Kind::Smoke {
        smoke(c, start, d / distance, distance, fx);
        return;
    }
    let speed: f32 = match ARMS[slot].kind {
        "Sniper" => 5200.,
        "Explosive" => 2200.,
        "Assault Rifle" => 4300.,
        _ => 3500.,
    };
    let length =
        (speed * if fx.kind == Kind::Solid { 0.09 } else { 0.042 }).min(distance * 0.8 + 20.);
    for index in 0..24 {
        let glow = index >= 12;
        let k = (index % 12) as f32 / 12.;
        let (width, col, opacity) = fx.layers[if glow { 0 } else { 1 }];
        let alpha = opacity * (1. - k).powf(if fx.kind == Kind::Solid { 0.35 } else { 1.2 });
        let color = rgb(col).with_alpha(alpha);
        c.spawn((
            Moving,
            Trail {
                origin: start,
                dir: d / distance,
                distance,
                age: 0.,
                speed,
                length,
                dashed: fx.kind == Kind::Dash,
                index,
            },
            Sprite::from_color(color, Vec2::new(1., width)),
            Transform::from_xyz(start.x, start.y, if glow { 6. } else { 6.1 })
                .with_rotation(Quat::from_rotation_z(d.to_angle())),
        ));
    }
}
pub fn advance_trails(
    mut c: Commands,
    time: Res<Time>,
    g: Res<Match>,
    ui: Res<menu::Hub>,
    assets: Res<AssetServer>,
    mut vapor: Query<(Entity, &mut Vapor, &mut Transform, &mut Sprite), Without<Trail>>,
    mut impacts: Query<(Entity, &mut Impact, &mut Sprite, &mut Visibility), Without<Vapor>>,
    mut q: Query<(Entity, &mut Trail, &mut Transform)>,
) {
    let clear = ui.page != 100 || ui.just_started;
    let freeze = g.paused;
    let dt = if freeze {
        0.
    } else {
        time.delta_secs().min(0.05)
    };
    for (e, mut v, mut tr, mut s) in &mut vapor {
        v.age = if ui.preview && !ui.demo {
            0.35
        } else {
            v.age + dt
        };
        let f = v.age * 30.;
        let alpha = 1. - 0.03 * f;
        if clear || alpha <= 0. {
            c.entity(e).despawn();
            continue;
        }

        let a = v.a + Vec2::Y * v.lift.x * f;
        let b = v.b + Vec2::Y * v.lift.y * f;
        let z = tr.translation.z;
        tr.translation = ((a + b) * 0.5).extend(z);
        tr.rotation = Quat::from_rotation_z((b - a).to_angle());
        tr.scale.x = (b - a).length() + 0.35;
        if z > 6.2 {
            let jitter = weather::hash((v.a.x.abs() * 31. + v.a.y.abs()) as usize);
            tr.translation.x += (jitter - 0.5) * f * 0.72;
            tr.rotation *= Quat::from_rotation_z(f * (jitter - 0.5) * 0.36);
            if jitter < 0.35 {
                let n = (f as usize).min(34);
                s.image = assets.load(format!("fx/r1934_{n}.png"));
                tr.scale.x = 12. + f * 0.58;
                tr.scale.y = tr.scale.x;
                s.color = Color::WHITE.with_alpha(alpha * 0.43);
                continue;
            }
        }
        s.color.set_alpha(alpha * v.alpha);
    }
    for (e, mut hit, mut s, mut vis) in &mut impacts {
        hit.age = if ui.preview && !ui.demo {
            0.12
        } else {
            hit.age + dt
        };
        let n = ((hit.age - hit.delay) * 30.) as usize;
        if clear || n >= 21 {
            c.entity(e).despawn();
            continue;
        }
        if hit.age >= hit.delay {
            *vis = Visibility::Visible;
            s.image = assets.load(format!("world/f1991_{n}.png"));
        }
    }
    for (e, mut trail, mut tr) in &mut q {
        if ui.page != 100 || ui.just_started {
            c.entity(e).despawn();
            continue;
        }
        if g.paused {
            continue;
        }
        let t = &mut *trail;
        let old = t.age * t.speed;
        if ui.preview && !ui.demo {
            t.age = 0.068;
        } else if old == 0. {
            t.age = time.delta_secs().min(0.016).min(t.distance / t.speed);
        } else {
            t.age += time.delta_secs().min(0.05);
        }
        let (back, front) = t.span();
        if back >= t.distance {
            c.entity(e).despawn();
            continue;
        }
        let p = t.origin + t.dir * ((front + back) * 0.5);
        tr.translation.x = p.x;
        tr.translation.y = p.y;
        let space = (front + back) * 0.5;
        let phase = (space + t.origin.x.abs() * 0.7 + t.origin.y.abs()).rem_euclid(159.);
        tr.scale.x = if t.dashed && t.distance > 145. && phase > 103. && t.index % 12 > 1 {
            0.
        } else {
            (front - back).max(0.)
        };
    }
}
#[test]
fn tracer_moves_then_retracts() {
    let mut t = Trail {
        origin: Vec2::ZERO,
        dir: Vec2::X,
        distance: 350.,
        age: 0.01,
        speed: 4000.,
        length: 120.,
        dashed: false,
        index: 0,
    };
    assert_eq!(t.span(), (30., 40.));
    t.age = 0.05;
    assert_eq!(t.span(), (190., 200.));
    t.age = 0.1;
    assert_eq!(t.span(), (350., 350.));
    t.index = 11;
    assert_eq!(t.span(), (280., 290.));
    t.age = 0.12;
    assert_eq!(t.span(), (350., 350.));
}
#[derive(Component)]
pub struct Badge(usize);
#[derive(Component)]
pub struct Letter(usize);
pub fn badges(
    g: Res<Match>,
    assets: Res<AssetServer>,
    mut q: Query<(&Badge, &mut Transform, &mut Sprite, &mut Visibility)>,
    mut letters: Query<(&Letter, &mut Transform, &mut Visibility), Without<Badge>>,
) {
    let dom = g.cfg.mode == 4;
    let ctf = g.cfg.mode == 3;
    for (id, mut tr, mut vis) in &mut letters {
        *vis = if dom && g.fighting(0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        tr.translation = (g.zones[id.0] - g.camera + Vec2::new(-24., 83.)).extend(5.);
    }
    for (id, mut tr, mut s, mut vis) in &mut q {
        *vis = Visibility::Hidden;
        let n = id.0;
        let mut z = 7.;
        let (p, size, path, color) = if n < 12 {
            let k = n / 4;
            let item = n % 4;
            if !g.fighting(0) || !dom && (!ctf || k >= 2) {
                continue;
            }
            let owner = if dom { g.control[k] } else { k as i8 };
            let tint = if owner < 0 {
                WHITE
            } else {
                COLORS[g.cfg.dyes[owner as usize]]
            };
            let base = if dom { g.zones[k] } else { g.bases[k] } - g.camera;
            let progress = if dom {
                g.progress[k].abs()
            } else {
                g.progress[1 - k]
            };
            let bar = base + Vec2::Y * 114.;
            let team = if dom {
                if owner < 0 {
                    (g.progress[k] < 0.) as usize
                } else {
                    1 - owner as usize
                }
            } else {
                1 - k
            };
            match item {
                0 => {
                    z = -2.;
                    (
                        base + Vec2::Y * 42.,
                        Vec2::new(112., 115.),
                        Some(String::from("ui/obj1240.png")),
                        tint,
                    )
                }
                1 if !dom => {
                    let pos = if let Some(i) = g.flag[1 - k] {
                        g.actors[i].pos - g.camera + Vec2::Y * 109.
                    } else {
                        base + Vec2::Y * 82.
                    };
                    (pos, Vec2::splat(35.), Some("ui/obj1221.png".into()), tint)
                }
                2 => {
                    z = 6.5;
                    (bar, Vec2::new(84., 8.), None, INK)
                }
                3 if progress > 0. => {
                    let w = 80. * progress;
                    (
                        bar + Vec2::X * (w - 80.) * 0.5,
                        Vec2::new(w, 5.),
                        None,
                        COLORS[g.cfg.dyes[team]],
                    )
                }
                _ => continue,
            }
        } else {
            continue;
        };
        *vis = Visibility::Visible;
        tr.translation = p.extend(z);
        *s = if let Some(name) = path {
            Sprite {
                image: assets.load(name),
                custom_size: Some(size),
                color: rgb(color),
                ..default()
            }
        } else {
            Sprite::from_color(rgb(color), size)
        };
    }
}

#[derive(Component)]
pub struct Incoming(usize, i32);
pub fn setup_feedback(mut c: Commands, assets: Res<AssetServer>) {
    let mut screen = Sprite::from_image(assets.load("world/bloodyscreen.png"));
    screen.custom_size = Some(Vec2::new(1060., 596.));
    c.spawn((
        Incoming(8, 0),
        screen,
        Transform::from_xyz(0., 0., 14.),
        Visibility::Hidden,
    ));
    for sector in 0..8 {
        for j in -6i32..=6 {
            let d =
                Vec2::from_angle(sector as f32 * std::f32::consts::FRAC_PI_4 + j as f32 * 0.045);
            let size = Vec2::new(9. - j.abs() as f32, 6.);
            c.spawn((
                Incoming(sector, j),
                Sprite::from_color(Color::NONE, size),
                Transform::from_translation((d * 109.).extend(15.))
                    .with_rotation(Quat::from_rotation_z(d.to_angle())),
                Visibility::Hidden,
            ));
        }
    }
}
// Status.as updates the original fixed blood bitmap through health, not an animation loop.
pub fn blood_alpha(g: &Match) -> f32 {
    let player = &g.actors[0];
    if player.hp <= 0 {
        return 1.;
    }
    let status = &g.stats[0];
    let ratio = (player.hp as f32 + status.regen) / status.max.max(1) as f32;
    if ratio <= 0.5 {
        1. - 1.8 * ratio
    } else {
        0.
    }
}
pub fn feedback(
    g: Res<Match>,
    h: Res<menu::Hub>,
    mut q: Query<(&Incoming, &mut Sprite, &mut Visibility)>,
    mut cameras: Query<&mut Msaa, With<Camera2d>>,
) {
    for mut msaa in &mut cameras {
        let target = if h.quality { Msaa::Sample4 } else { Msaa::Off };
        if *msaa != target {
            *msaa = target;
        }
    }
    for (mark, mut sprite, mut vis) in &mut q {
        if mark.0 == 8 {
            let alpha = blood_alpha(&g);
            *vis = if h.feedback && h.page == 100 && !g.paused && alpha > 0. {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            sprite.flip_x = g.blood_flip & 1 != 0;
            sprite.flip_y = g.blood_flip & 2 != 0;
            sprite.color = Color::WHITE.with_alpha(alpha);
            continue;
        }
        let strength = g.hits[mark.0] / 0.55;
        if !h.feedback || h.page != 100 || g.paused || strength <= 0. || g.actors[0].hp <= 0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let hot = (strength - 0.78).max(0.) * 2.;
        sprite.color = Color::srgba(
            1.,
            0.08 + hot,
            0.04 + hot,
            strength.sqrt() * (1. - mark.1.abs() as f32 / 8.),
        );
    }
}
