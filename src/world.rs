use super::*;
include!("nodes.rs");
const MASKS: [&[u8]; 9] = [
    include_bytes!("../assets/world/1.bin"),
    include_bytes!("../assets/world/2.bin"),
    include_bytes!("../assets/world/3.bin"),
    include_bytes!("../assets/world/4.bin"),
    include_bytes!("../assets/world/5.bin"),
    include_bytes!("../assets/world/6.bin"),
    include_bytes!("../assets/world/7.bin"),
    include_bytes!("../assets/world/8.bin"),
    include_bytes!("../assets/world/9.bin"),
];
#[derive(Clone, Copy)]
pub struct Arena {
    pub id: usize,
    pub size: Vec2,
    bits: &'static [u8],
}
impl Arena {
    pub fn new(map: usize) -> Self {
        let id = [1, 1, 2, 3, 4, 4, 5, 5, 6, 6, 7, 8, 9, 9][map];
        let m = MASKS[id - 1];
        Self {
            id,
            size: Vec2::new(
                u32::from_be_bytes(m[..4].try_into().unwrap()) as f32,
                u32::from_be_bytes(m[4..8].try_into().unwrap()) as f32,
            ),
            bits: &m[8..],
        }
    }
    pub fn camera(self, p: Vec2) -> Vec2 {
        p.clamp(
            Vec2::new(530., 298. - self.size.y),
            Vec2::new(self.size.x - 530., -298.),
        )
    }
    // Unit.as checks getPixel32(x,y+1), including translucent danger zones.
    pub fn fatal(self, feet: Vec2) -> bool {
        let bits: &[u8] = match self.id {
            1 => {
                return (1196.0..1418.).contains(&feet.x)
                    && -feet.y + 1. >= 719.
                    && !self.solid(feet)
            }
            2 | 3 => include_bytes!("../assets/world/death1308.bin"),
            4 => include_bytes!("../assets/world/death1323.bin"),
            8 => include_bytes!("../assets/world/death1406.bin"),
            9 => include_bytes!("../assets/world/death1411.bin"),
            _ => return false,
        };
        if feet.x < 0. || feet.x >= self.size.x || -feet.y >= self.size.y {
            return true;
        }
        let idx = ((-feet.y + 1.) as usize) * self.size.x as usize + feet.x as usize;
        bits.get(idx / 8).is_none_or(|b| b & (1 << (idx % 8)) != 0)
    }
    pub fn geyser(self, p: Vec2) -> bool {
        self.id == 6 && (1341.75..=1418.75).contains(&p.x) && (p.y + 1094.).abs() < 2.
    }
    pub fn solid(self, p: Vec2) -> bool {
        if p.x < 0. || p.y > 0. || p.x >= self.size.x || -p.y >= self.size.y {
            return true;
        }
        // Cockpit underside. Keep the deck intact and trim only the low lip.
        if self.id == 4 && (2020.0..2160.).contains(&p.x) && (776.0..799.).contains(&-p.y) {
            return false;
        }
        // Leave 50 px between the broken timber and the sloping bridge.
        // Original mask clearance is ~37 px, our crouched hull is 43 px.
        if self.id == 5
            && (1388.0..1452.0).contains(&p.x)
            && (863. + ((p.x.floor() - 1388.) * 0.1).floor()..887.).contains(&-p.y)
        {
            return false;
        }
        let j = (-p.y) as usize * self.size.x as usize + p.x as usize;
        self.bits[j / 8] & (1 << (j % 8)) != 0
    }
    // Navigation may use crouch-only samples here, never as jump launch points.
    pub fn low_passage(self, p: Vec2) -> bool {
        self.id == 4 && (2014.0..2510.).contains(&p.x) && (720.0..841.).contains(&-p.y)
            || self.id == 5 && (1372.0..1467.).contains(&p.x) && (900.0..933.).contains(&-p.y)
    }
    pub fn clear(self, p: Vec2, low: bool) -> bool {
        let h = if low { 43. } else { 65. };
        // Sample both soles and the full vertical span. The old torso gap
        // was wider than the train's red-light platform.
        for (y, w) in [
            (0., 6.),
            (6., 8.),
            (12., 11.),
            (18., 14.),
            (24., 14.),
            (30., 14.),
            (36., 14.),
            (h, 8.),
        ] {
            for x in [-w, 0., w] {
                if self.solid(p + Vec2::new(x, y)) {
                    return false;
                }
            }
        }
        if !low {
            for y in [42., 48., 54., 60.] {
                for x in [-13., 0., 13.] {
                    if self.solid(p + Vec2::new(x, y)) {
                        return false;
                    }
                }
            }
        }
        true
    }
    pub fn trace(self, start: Vec2, dir: Vec2, len: f32) -> f32 {
        for i in 0..=len as usize {
            if self.solid(start + dir * i as f32) {
                return i as f32;
            }
        }
        len
    }
    pub fn spawn_count(self, kind: u8) -> usize {
        match self.id {
            8 => {
                if kind == 0 {
                    5
                } else {
                    2
                }
            }
            9 => {
                if kind == 0 {
                    8
                } else {
                    3
                }
            }
            _ => NODES[self.id - 1]
                .iter()
                .filter(|a| a.0 == kind)
                .count()
                .max(1),
        }
    }
    pub fn node(self, kind: u8, n: usize) -> Vec2 {
        let points = NODES[self.id - 1];
        let group = |k| points.iter().filter(move |a| a.0 == k);
        let count = group(kind).count();
        let (_, x, y) = if self.id == 8 {
            let index = match kind {
                3 => n * 4,
                4 => n * 2,
                1 => n % 2,
                2 => 3 + n % 2,
                _ => n % 5,
            };
            (kind, 1270. + index as f32 * 78., -1020.)
        } else if self.id == 9 && kind != 4 {
            let i = match kind {
                3 => n * 7,
                1 => n % 3,
                2 => 7 - n % 3,
                _ => n % 8,
            };
            *group(0).nth(i).unwrap()
        } else {
            *group(kind).nth(n % count).unwrap()
        };
        let p = Vec2::new(x, y).round();
        for offset in [0., -16., 16., -32., 32., -64., 64., -100., 100.] {
            for dy in 0..100 {
                let mut q = p + Vec2::new(offset, dy as f32);
                if self.clear(q, false) {
                    for _ in 0..if self.id == 8 { 400 } else { 50 } {
                        if !self.clear(q - Vec2::Y, false) {
                            break;
                        }
                        q.y -= 1.;
                    }
                    return q;
                }
            }
        }
        p
    }
}
#[derive(Component)]
pub struct Moving;
#[derive(Component)]
pub struct Scroll;
pub fn scroll(
    mut c: Commands,
    g: Res<Match>,
    mut root: Query<(Entity, &mut Transform), With<Scroll>>,
    added: Query<Entity, Added<Moving>>,
) {
    let (e, mut tr) = root.single_mut();
    tr.translation =
        (-g.camera + g.events.kick() + Vec2::Y * motion::shake(g.cfg.map, g.time)).extend(0.);
    for child in &added {
        c.entity(e).add_child(child);
    }
}
