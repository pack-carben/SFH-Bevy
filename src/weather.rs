use super::*;

#[derive(Component)]
pub struct Weather(usize);

const STRIPS: usize = 346;
const RAIN: usize = 840;
const JETS: usize = 160;
const DROPS: usize = STRIPS * 3 + RAIN + JETS;

pub fn setup(mut c: Commands) {
    for i in 0..DROPS + 128 {
        c.spawn((
            Moving,
            Weather(i),
            Sprite::from_color(Color::WHITE, Vec2::ONE),
            Visibility::Hidden,
        ));
    }
}

pub fn hash(i: usize) -> f32 {
    let mut n = (i as u32).wrapping_mul(2654435761);
    n = (n ^ (n >> 16)).wrapping_mul(2246822519);
    (n >> 8) as f32 / 16777216.
}
fn waterline(x: f32, t: f32, level: f32, g: &Match) -> f32 {
    let mut y = level + 2.2 * (x * 0.037 + t * 2.5).sin() + 1.2 * (x * 0.091 - t * 3.4).sin();
    for a in &g.actors {
        let d = (a.pos.x - x).abs();
        if d < 104. && (a.pos.y - level).abs() < 72. && a.hp > 0 {
            let power = (a.v.length() / 230.).min(1.5);
            y += power * 5. * (1. - d / 104.) * (d * 0.13 - t * 10.).sin();
        }
    }
    y
}
#[derive(Default)]
pub struct Cover {
    id: usize,
    roofs: Vec<f32>,
}
pub fn draw(
    g: Res<Match>,
    h: Res<menu::Hub>,
    mut cache: Local<Cover>,
    mut q: Query<(&Weather, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let map = g.cfg.map;
    if !(6..=9).contains(&map) || h.page != 100 {
        if cache.id != 0 {
            for (_, _, _, mut v) in &mut q {
                *v = Visibility::Hidden;
            }
            cache.id = 0;
        }
        return;
    }
    let arena = Arena::new(map);
    let cave = map >= 8;
    let night = map % 2 == 1;
    let level = if cave { -1154.7 } else { -1115.7 };
    let t = g.time;
    let sources = if cave {
        [(652., -1071.), (2150., -1073.)]
    } else {
        [(1045., -946.), (1844., -951.)]
    };
    if cache.id != arena.id {
        cache.id = arena.id;
        cache.roofs = (0..STRIPS)
            .map(|k| {
                let x = k as f32 * 8. + 4.;
                (70..(-level as i32))
                    .step_by(3)
                    .find(|&y| arena.solid(Vec2::new(x, -(y as f32))))
                    .map_or(level, |y| -(y as f32))
            })
            .collect();
    }
    let tint = match map {
        6 => 0x307381,
        7 => 0x1b405e,
        8 => 0x226993,
        _ => 0x303d70,
    };
    let light = if night { 0x84bada } else { 0xb6ecf0 };
    let mut waves = [0.; STRIPS + 1];
    for (k, y) in waves.iter_mut().enumerate() {
        *y = waterline(k as f32 * 8., t, level, &g);
    }
    for (Weather(i), mut s, mut tr, mut vis) in &mut q {
        let i = *i;
        *vis = Visibility::Hidden;
        let (x, y, z, w, height, angle, color, alpha) = if i < STRIPS * 3 {
            let k = i / 3;
            let x = k as f32 * 8. + 4.;
            if (x - g.camera.x).abs() > 548. {
                continue;
            }
            let top = (waves[k] + waves[k + 1]) * 0.5;
            let bottom = -arena.size.y;
            match i % 3 {
                0 => (
                    x,
                    (top + bottom) * 0.5,
                    5.,
                    8.,
                    top - bottom,
                    0.,
                    tint,
                    0.56,
                ),
                1 => (
                    x,
                    top,
                    5.1,
                    8.4,
                    1.7,
                    ((waves[k + 1] - waves[k]) / 8.).atan(),
                    light,
                    0.81,
                ),
                _ => {
                    let a = (x * 0.079 + t * 2.8).sin().max(0.);
                    (
                        x,
                        top - 4. - hash(k) * 19.,
                        5.2,
                        8. + a * 10.,
                        1.1,
                        0.,
                        light,
                        0.32 * a,
                    )
                }
            }
        } else if i < STRIPS * 3 + RAIN {
            if !h.quality && i % 2 == 0 {
                continue;
            }
            let speed = 570. + hash(i + 71) * 340.;
            let depth = (hash(i + 1) * 1190. + speed * t) % 1190.;
            let x = (hash(i) * arena.size.x - depth * 0.16).rem_euclid(arena.size.x);
            if (x - g.camera.x).abs() > 548. {
                continue;
            }
            let y = -depth;
            let roof = cache.roofs[(x / 8.) as usize];
            let distant = i % 3 == 1;
            if y < roof && (!distant || y < level) {
                continue;
            }
            let len = 9. + hash(i + 17) * 14.;
            if distant {
                (x, y, -13., 1., len * 0.74, 0.159, 0xd1f2ff, 0.33)
            } else if y - roof < 12. {
                (x, roof + 1., 4., 7., 1.6, 0., light, 0.58)
            } else {
                (
                    x,
                    y,
                    4.,
                    1.05,
                    len,
                    0.159,
                    0xd1f2ff,
                    if night { 0.46 } else { 0.34 },
                )
            }
        } else if i < DROPS {
            let (ox, oy) = sources[i % 2];
            if i % 8 < 2 {
                let f = (t * 1.7 + hash(i)).fract();
                let x = ox + (hash(i + 5) - 0.5) * 14.;
                (
                    x,
                    oy + (level - oy) * f * f,
                    3.,
                    2.,
                    3. + 6. * f,
                    0.,
                    light,
                    0.63,
                )
            } else {
                let u = (t * (1.1 + hash(i) * 0.4) + hash(i + 3)).fract();
                let dx = (hash(i + 18) - 0.5) * 112.;
                let height = 12. + hash(i + 22) * 41.;
                let x = ox + dx * u;
                let y = level + 4. * height * u * (1. - u);
                (
                    x,
                    y,
                    5.3,
                    1.8,
                    3.6,
                    (-dx).atan2(4. * height * (1. - 2. * u)),
                    light,
                    0.76 - u * 0.38,
                )
            }
        } else {
            let j = (i - DROPS) % g.actors.len();
            let a = &g.actors[j];
            if a.hp <= 0 || (a.pos.y - level).abs() > 62. || a.v.length() < 55. {
                continue;
            }
            let u = (hash(i) + t * 3.2).fract();
            let x = a.pos.x - a.v.x * 0.13 * u + (hash(i + 2) - 0.5) * 31.;
            (
                x,
                level + u * (1. - u) * (45. + hash(i) * 62.),
                5.4,
                2.6,
                3.,
                0.,
                light,
                0.81 * (1. - u),
            )
        };
        if (x - g.camera.x).abs() > 555. || (y - g.camera.y).abs() > 380. {
            continue;
        }
        tr.translation = Vec3::new(x, y, z);
        tr.rotation = Quat::from_rotation_z(angle);
        s.custom_size = Some(Vec2::new(w, height));
        s.color = view::rgb(color).with_alpha(alpha);
        *vis = Visibility::Visible;
    }
}
