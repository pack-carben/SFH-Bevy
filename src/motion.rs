use super::*;
use crate::weather::hash;

// BgSky and Bg frame labels in Stats_Maps.as (zero based).
pub fn layers(map: usize) -> Option<[usize; 3]> {
    Some(match map {
        2 => [1, 6, 5],
        3 => [2, 8, 7],
        4 => [3, 10, 9],
        5 => [6, 6, 5],
        6 => [3, 16, 14],
        7 => [4, 15, 13],
        8 => [3, 19, 17],
        9 => [5, 20, 18],
        11 | 12 => [3, 12, 11],
        13 => [5, 12, 11],
        _ => return None,
    })
}
pub fn paths([sky, far, near]: [usize; 3]) -> [String; 3] {
    [
        format!("maps/sky{sky}.png"),
        format!("maps/layer{far}.png"),
        format!("maps/layer{near}.png"),
    ]
}
fn speeds(map: usize) -> [f32; 2] {
    match map {
        2 => [86., 660.],
        5 => [40., 185.],
        4 | 11..=13 => [42., 161.],
        _ => [0., 0.],
    }
}
pub fn shake(map: usize, t: f32) -> f32 {
    let (period, amp) = match map {
        2 => (60, 3.),
        4 | 5 | 11..=13 => (15, 2.),
        _ => return 0.,
    };
    let frame = (t * 30.) as usize;
    if frame < period {
        return 0.;
    }
    let left = (amp - 0.2 * (frame % period) as f32).max(0.);
    left * (hash(frame + 37) * 2. - 1.)
}

#[derive(Component)]
pub struct Layer {
    size: Vec2,
    speed: f32,
    tile: usize,
}

pub fn background(c: &mut Commands, assets: &AssetServer, map: usize, ids: [usize; 3]) {
    for (k, path) in paths(ids).into_iter().enumerate() {
        let size = match ids[k] {
            _ if k == 0 => Vec2::new(1070., 610.),
            5 | 7 => Vec2::new(1560., 700.),
            6 | 8 => Vec2::new(1230., 680.),
            9..=12 => Vec2::new(if k == 1 { 1260. } else { 1490. }, 760.),
            15 | 16 => Vec2::new(1330., 675.),
            _ => Vec2::new(2050., 725.),
        };
        let speed = if k == 0 { 0. } else { speeds(map)[k - 1] };
        for tile in 0..if speed > 0. { 2 } else { 1 } {
            let mut s = Sprite::from_image(assets.load(path.clone()));
            s.custom_size = Some(size + Vec2::X * 0.6);
            s.flip_x = tile == 1;
            if map == 7 && k > 0 {
                s.color = Color::srgb(0.49, 0.58, 0.79);
            }
            if map == 13 && k > 0 {
                s.color = Color::srgb(1., 0.78, 0.65);
            }
            c.spawn((
                view::ArenaArt,
                Layer { size, speed, tile },
                s,
                Transform::from_xyz(0., 0., -18. + k as f32),
            ));
        }
    }
}
pub fn pan(g: Res<Match>, mut q: Query<(&Layer, &mut Transform)>) {
    let view = Vec2::new(1060., 596.);
    let fraction = g.camera / (Arena::new(g.cfg.map).size - view) * Vec2::new(1., -1.)
        - view * 0.5 / (Arena::new(g.cfg.map).size - view);
    for (l, mut tr) in &mut q {
        let offset = (l.size - view) * (Vec2::splat(0.5) - fraction.clamp(Vec2::ZERO, Vec2::ONE));
        let w = l.size.x;
        let x = offset.x - l.speed * g.time + l.tile as f32 * w;
        tr.translation.x = (x + w).rem_euclid(w * 2.) - w;
        tr.translation.y = -offset.y;
    }
}
#[derive(Component)]
pub struct Air(usize);
pub fn setup(mut c: Commands) {
    for i in 0..230 {
        c.spawn((Moving, Air(i), Sprite::default(), Visibility::Hidden));
    }
}
pub fn draw(
    g: Res<Match>,
    h: Res<menu::Hub>,
    assets: Res<AssetServer>,
    mut q: Query<(&Air, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let map = g.cfg.map;
    let t = g.time;
    for (Air(i), mut s, mut tr, mut v) in &mut q {
        *v = Visibility::Hidden;
        if h.page != 100 {
            continue;
        }
        let i = *i;
        let (x, y, z, tex, n, size, alpha) = if matches!(map, 8 | 9) && i < 100 {
            // Two particles per Flash tick, gravity 0.5 px/frame².
            let frame = (30. * t + 0.5 * i as f32) % 50.;
            let speed = 10. + hash(i + 81) * 5.;
            let apex = speed * 2.;
            let tail = (frame - apex).max(0.);
            if tail >= 20. {
                continue;
            }
            let drift = hash(i + 43) * 2. - 1.;
            let x = 1380. + drift * (frame + tail * 2.8);
            let y = -1100. + speed * frame - 0.25 * frame * frame;
            (
                x,
                y,
                -1.,
                1947,
                if tail == 0. {
                    0
                } else {
                    1 + (tail / 10.) as usize
                },
                Vec2::splat(18. + hash(i) * 12.),
                0.69 * (1. - tail / 20.),
            )
        } else if !matches!(map, 2 | 4 | 5 | 11..=13) {
            continue;
        } else if i < 42 {
            let duration = 1.9;
            let age = (t + hash(i + 77) * duration) % duration;
            let seed = i + ((t / duration + hash(i + 77)).floor() as usize) * 43;
            let (top, bottom) = if map == 2 {
                (1100., 1900.)
            } else {
                (114., 1282.)
            };
            let x = 2900. - age * 1500.;
            let y = -(top + hash(seed + 331) * (bottom - top));
            let far = i % 3 != 0;
            (
                x,
                y,
                if far { -13. } else { 3. },
                1983,
                2,
                Vec2::new(96. + hash(i + 27) * 161., 7.),
                if far { 0.48 } else { 0.24 },
            )
        } else if i < 132 && map < 6 {
            let k = i - 42;
            let (x, y) = if map == 2 {
                if k >= 30 {
                    continue;
                }
                (250., -1760.)
            } else {
                [(1385., -816.), (1714., -520.), (2482., -774.)][k / 30]
            };
            let age = (t * 30. + (k % 30) as f32) % 30.;
            (
                x - age * 8.,
                y + age + (hash(k) - 0.5) * (10. + age),
                -1.,
                1907,
                age as usize,
                Vec2::splat(19. + age * 0.48),
                0.9 - age / 36.,
            )
        } else if i >= 132 && map < 6 {
            let k = (i - 132) / 7;
            let age = (t * 30. + hash(k + 81) * 49.) % 49.;
            if age > 14. || map == 2 && k > 3 {
                continue;
            }
            let (x, y) = if map == 2 {
                (1111., -1686.)
            } else {
                [(2403., -614.), (1769., -812.)][k % 2]
            };
            (
                x - age * (2. + hash(i) * 6.),
                y + (hash(i + 8) * 9. - 2.) * age - 0.36 * age * age,
                -0.5,
                0,
                0,
                Vec2::new(3., 2.),
                1. - age / 15.,
            )
        } else {
            continue;
        };
        if (g.camera.x - x).abs() > 690. || (g.camera.y - y).abs() > 335. {
            continue;
        }
        *s = if tex == 0 {
            Sprite::from_color(view::rgb(0xff8e40), size)
        } else {
            Sprite::from_image(assets.load(format!("world/f{tex}_{n}.png")))
        };
        s.custom_size = Some(size);
        s.color = match tex {
            1947 => view::rgb(0xa6dfff),
            1907 => view::rgb(0xffce88),
            _ => s.color,
        }
        .with_alpha(alpha);
        tr.translation = Vec3::new(x, y, z);
        *v = Visibility::Visible;
    }
}
