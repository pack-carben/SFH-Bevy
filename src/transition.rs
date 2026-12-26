use super::*;
#[derive(Resource, Default)]
pub struct Cache {
    common: Vec<Handle<Image>>,
    maps: Vec<Handle<Image>>,
    current: usize,
    delay: u16,
    fade: f32,
    _ui: Handle<bevy::asset::LoadedFolder>,
    _fx: Handle<bevy::asset::LoadedFolder>,
    _fonts: Vec<Handle<Font>>,
}
#[derive(Component)]
pub struct Curtain;
pub fn prepare(mut c: Commands, assets: Res<AssetServer>) {
    let mut cache = Cache {
        current: usize::MAX,
        _ui: assets.load_folder("ui"),
        _fx: assets.load_folder("fx"),
        _fonts: vec![assets.load("title.ttf"), assets.load("book.ttf")],
        ..default()
    };
    for name in [
        "maps/764.png",
        "maps/774.png",
        "ui/0.png",
        "ui/4.png",
        "ui/9.png",
        "ui/shop14.png",
        "roster.png",
        "world/weapons.png",
        "fallen.png",
        "mist.png",
    ] {
        cache.common.push(assets.load(name));
    }
    for n in [14, 19, 24, 29, 34, 39, 44, 49, 74] {
        let base = if matches!(n, 14 | 19 | 24) {
            "shop"
        } else {
            ""
        };
        cache.common.push(assets.load(format!("ui/{base}{n}.png")));
    }
    for n in 0..21 {
        cache
            .common
            .push(assets.load(format!("world/f1991_{n}.png")));
    }
    for n in 0..14 {
        cache.common.push(assets.load(format!("maps/card{n}.png")));
    }
    c.spawn((
        Curtain,
        Sprite::from_color(Color::NONE, Vec2::splat(8192.)),
        Transform::from_xyz(0., 0., 80.),
        Visibility::Hidden,
    ));
    c.insert_resource(cache);
}
pub fn update(
    mut cache: ResMut<Cache>,
    mut hub: ResMut<menu::Hub>,
    g: Res<Match>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut q: Query<(&mut Sprite, &mut Visibility), With<Curtain>>,
) {
    let map = if hub.page == 100 {
        g.cfg.map
    } else if hub.page == 49 {
        STAGES[hub.stage].map
    } else {
        hub.cfg.map
    };
    if map != cache.current {
        cache.current = map;
        cache.maps.clear();
        let id = Arena::new(map).id;
        if let Some(ids) = motion::layers(map) {
            for path in motion::paths(ids) {
                cache.maps.push(assets.load(path));
            }
            if matches!(map, 2 | 4 | 5 | 11..=13) {
                cache.maps.push(assets.load("world/f1983_2.png"));
            }
            if matches!(map, 2 | 4 | 5) {
                for n in 0..30 {
                    cache.maps.push(assets.load(format!("world/f1907_{n}.png")));
                }
            }
            if matches!(map, 8 | 9) {
                for n in 0..3 {
                    cache.maps.push(assets.load(format!("world/f1947_{n}.png")));
                }
            }
        } else {
            let bg = match map {
                0 | 1 => 1188,
                6 | 7 => 845,
                8..=10 => 844,
                _ => 828,
            };
            cache.maps.push(assets.load(format!("maps/{bg}.png")));
        }
        if map == 11 {
            cache.maps.push(assets.load("world/anim2063.png"));
        }
        if map <= 1 {
            for name in ["foundry", "anim1258", "anim1252", "anim1285"] {
                cache.maps.push(assets.load(format!("world/{name}.png")));
            }
            for n in 0..28 {
                cache.maps.push(assets.load(format!("world/f1907_{n}.png")));
            }
        } else if map == 10 {
            for path in ["world/drop.png", "world/entry.png"] {
                cache.maps.push(assets.load(path));
            }
            for n in 0..8 {
                cache.maps.push(assets.load(format!("world/heli{n}.png")));
            }
            for (id, count) in [(1361, 23), (1388, 19), (1907, 35)] {
                for f in 0..count {
                    cache.maps.push(assets.load(format!("world/f{id}_{f}.png")));
                }
            }
            cache.maps.push(assets.load("world/f1221_3.png"));
            cache.maps.push(assets.load("world/f1280_2.png"));
        } else {
            cache.maps.push(assets.load(format!("world/{id}.png")));
        }
    }
    let dt = time.delta_secs().min(0.05);
    if hub.waiting {
        cache.fade = (cache.fade + dt * 5.).min(1.);
        if cache.common.iter().chain(&cache.maps).all(|h| {
            matches!(
                assets.load_state(h.id()),
                bevy::asset::LoadState::Loaded | bevy::asset::LoadState::Failed(_)
            )
        }) {
            cache.delay += 1;
            if cache.delay >= 3 && cache.fade >= 0.7 {
                hub.waiting = false;
                hub.just_started = true;
                hub.dirty = true;
                cache.delay = 0;
            }
        }
    } else {
        cache.fade = (cache.fade - dt * 3.5).max(0.);
    }
    let (mut s, mut v) = q.single_mut();
    *v = if cache.fade > 0. {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    s.color = Color::srgba(0.035, 0.077, 0.11, cache.fade * 0.88);
}
