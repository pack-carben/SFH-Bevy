use super::*;
use std::f32::consts::PI;
#[derive(Clone)]
struct Link {
    a: usize,
    b: usize,
    ra: Vec2,
    rb: Vec2,
    rest: f32,
    lo: f32,
    hi: f32,
}
#[derive(Clone)]
pub struct Doll {
    pub p: [Vec2; 15],
    v: [Vec2; 15],
    pub angle: [f32; 15],
    spin: [f32; 15],
    links: Vec<Link>,
    pub age: f32,
    airborne: bool,
    train_kick: bool,
    acc: f32,
    pub face: f32,
    pub skin: usize,
}
fn rand(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
// Linear kick, lift and angular velocity for the chosen weapon.
fn impulse(slot: usize) -> (f32, f32, f32) {
    let Some(w) = ARMS.get(slot) else {
        return (210., 225., 17.);
    };
    let (k, l, s) = match w.kind {
        "Melee" => (83., 103., 18.),
        "Sniper" => (184., 30., 8.),
        "Shotgun" => (169., 83., 14.),
        "Explosive" => (181., 174., 17.),
        "Machine Gun" => (95., 38., 10.),
        "Magnum" => (114., 44., 11.),
        "Assault Rifle" => (85., 30., 9.),
        "SMG" | "Machine-Pistol" => (56., 23., 7.),
        _ => (46., 19., 6.),
    };
    let weight = (w.force / 3.).sqrt().clamp(1., 5.);
    (k * (0.76 + 0.24 * weight), l * (0.8 + weight * 0.2), s)
}
impl Doll {
    pub fn new(
        a: &Soldier,
        dir: Vec2,
        cfg: Config,
        weapon: usize,
        head: bool,
        blood: u8,
        seed: &mut u32,
    ) -> Self {
        let f = a.face();
        let origin = a.pos + Vec2::Y * 40.;
        let point = |x: f32, y: f32| origin + Vec2::new(x * f, -y);
        let mut d = Self {
            p: [origin; 15],
            v: [Vec2::ZERO; 15],
            angle: [0.; 15],
            spin: [0.; 15],
            links: vec![],
            age: 0.,
            airborne: false,
            train_kick: false,
            acc: 0.,
            face: f,
            skin: a.skin + a.dye * 4,
        };
        let (kick, lift, spin) = impulse(weapon);
        let force = kick * if cfg.modifier == 1 { 3. } else { 1. };
        for (k, x, y, r) in [
            (6, 0., 0., 0.1),
            (7, 5., -14., 0.05),
            (2, -2., 17., 0.),
            (5, -2., 17., 0.),
            (1, -2., 28., 0.),
            (4, -2., 28., 0.),
            (0, -2., 34., 0.),
            (3, -2., 34., 0.),
            (9, 1., 1., -0.2),
            (14, 1., 1., -0.2),
            (8, 11., 8., -0.5),
            (13, 11., 8., -0.5),
            (11, 19., 8., 0.),
            (12, 19., 8., 0.),
        ] {
            d.p[k] = point(x, y);
            d.angle[k] = -f * r * PI;
            let mass = match k {
                7 if head => 1.67,
                6 => 1.12,
                0..=5 => 0.67,
                _ => 1.,
            };
            d.v[k] = a.v * 0.54
                + dir * force * mass * (0.86 + rand(seed) * 0.28)
                + Vec2::new((rand(seed) - 0.5) * 35., lift * (0.72 + rand(seed) * 0.55));
            if matches!(cfg.map, 4 | 5 | 11..=13) {
                d.v[k] += Vec2::new(-4., 1.5) * 30.;
            }
            d.spin[k] = (rand(seed) - 0.5) * spin + if head && k == 7 { -dir.x * 5. } else { 0. };
        }
        let chance = ARMS.get(weapon).map_or(0.2, |w| w.split);
        for (a, b, x, y, min, max) in [
            (6, 7, 2., 0., -0.1, 0.03),
            (6, 2, -1., 10., -0.5, 0.2),
            (6, 5, -1., 10., -0.5, 0.2),
            (2, 1, -2., 20., 0., 0.5),
            (5, 4, -2., 20., 0., 0.5),
            (1, 0, -3., 34., -0.1, 0.2),
            (4, 3, -3., 34., -0.1, 0.2),
            (6, 9, -1., -4., 0., 0.),
            (6, 14, -1., -4., 0., 0.),
            (9, 8, 7., 8., -0.4, 0.3),
            (14, 13, 7., 8., -0.4, 0.3),
            (8, 11, 17., 8., -0.2, 0.2),
            (13, 12, 17., 8., -0.2, 0.2),
        ] {
            if cfg.modifier == 5 || blood == 2 && rand(seed) < chance {
                continue;
            }
            let local = |k: usize| Vec2::from_angle(-d.angle[k]).rotate(point(x, y) - d.p[k]);
            let (lo, hi) = if min == max {
                (-1e5, 1e5)
            } else if f > 0. {
                (-max * PI, -min * PI)
            } else {
                (min * PI, max * PI)
            };
            d.links.push(Link {
                a,
                b,
                ra: local(a),
                rb: local(b),
                rest: d.angle[b] - d.angle[a],
                lo,
                hi,
            });
        }
        d
    }
    pub fn bullet(&mut self, start: Vec2, dir: Vec2, limit: f32, slot: usize) -> Option<Vec2> {
        let (k, dist) = (0..15)
            .filter(|&k| k != 10)
            .filter_map(|k| {
                let delta = self.p[k] - start;
                let d = delta.dot(dir);
                (d > 0.
                    && d < limit
                    && delta.perp_dot(dir).abs() < if k == 6 || k == 7 { 11. } else { 5. })
                .then_some((k, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let (kick, lift, spin) = impulse(slot);
        let scale = if ARMS[slot].kind == "Shotgun" {
            0.35
        } else {
            1.
        };
        self.v[k] += (dir * kick * 1.55 + Vec2::Y * lift) * scale;
        self.spin[k] -= dir.x * spin * scale * 0.6;
        Some(start + dir * dist)
    }
    pub fn blast(&mut self, at: Vec2, radius: f32, slot: usize) {
        let (kick, lift, spin) = impulse(slot);
        for k in 0..15 {
            let d = self.p[k] - at;
            let factor = (1. - d.length() / radius).max(0.);
            self.v[k] += (d.normalize_or(Vec2::Y) * kick + Vec2::Y * lift) * factor;
            self.spin[k] += d.x.signum() * factor * spin;
        }
    }
    pub fn fall(&mut self, v: Vec2) {
        self.airborne = true;
        for part in &mut self.v {
            *part += Vec2::new(-110., v.y.min(-280.));
        }
    }
    pub fn step(&mut self, dt: f32, map: usize) {
        let arena = Arena::new(map);
        self.age += dt;
        if !self.airborne && arena.fatal(self.p[6]) {
            self.airborne = true;
        }
        if self.airborne && self.p[6].y < -arena.size.y - 120. {
            return;
        }
        let wind = match map {
            2 => 850.,
            4 | 5 | 11..=13 => 1080.,
            _ => 0.,
        };
        if wind > 0. && !self.train_kick && (self.airborne || self.age > 0.12) {
            self.train_kick = true;
            for v in &mut self.v {
                v.x = v.x.min(-wind * 0.67);
                v.y += if self.airborne { -85. } else { 125. };
            }
        }
        self.acc += dt.min(0.1);
        const H: f32 = 1. / 120.;
        const R: [f32; 15] = [5., 5., 6., 5., 5., 6., 11., 12., 5., 6., 0., 4., 4., 5., 6.];
        while self.acc >= H {
            self.acc -= H;
            let old = self.p;
            let angles = self.angle;
            for k in 0..15 {
                if k == 10 {
                    continue;
                }
                self.v[k].y -= 300. * H;
                if self.train_kick {
                    self.v[k].x += (-wind - self.v[k].x) * H * 8.;
                }
                self.p[k] += self.v[k] * H;
                self.angle[k] += self.spin[k] * H;
            }
            let mut contact = [Vec2::ZERO; 15];
            for _ in 0..7 {
                for j in &self.links {
                    let (a, b) = (j.a, j.b);
                    let ra = Vec2::from_angle(self.angle[a]).rotate(j.ra);
                    let rb = Vec2::from_angle(self.angle[b]).rotate(j.rb);
                    let diff = self.p[b] + rb - self.p[a] - ra;
                    let n = diff.normalize_or_zero();
                    let ca = ra.perp_dot(n);
                    let cb = rb.perp_dot(n);
                    let wa = 1. / R[a];
                    let wb = 1. / R[b];
                    let ia = wa / (R[a] * R[a]);
                    let ib = wb / (R[b] * R[b]);
                    let lambda = diff.length() / (wa + wb + ca * ca * ia + cb * cb * ib);
                    self.p[a] += n * lambda * wa;
                    self.p[b] -= n * lambda * wb;
                    self.angle[a] += lambda * ca * ia;
                    self.angle[b] -= lambda * cb * ib;
                    let angle = self.angle[b] - self.angle[a] - j.rest;
                    let error = (angle - angle.clamp(j.lo, j.hi)) / (ia + ib);
                    self.angle[a] += error * ia;
                    self.angle[b] -= error * ib;
                }
                if self.airborne || self.train_kick {
                    continue;
                }
                for k in 0..15 {
                    if k == 10 {
                        continue;
                    }
                    for n in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X] {
                        let edge = self.p[k] - n * R[k];
                        if arena.solid(edge) && !arena.solid(self.p[k]) {
                            contact[k] = n;
                            for _ in 0..12 {
                                self.p[k] += n * 0.5;
                                if !arena.solid(self.p[k] - n * R[k]) {
                                    break;
                                }
                            }
                        }
                    }
                    if arena.solid(self.p[k]) {
                        self.p[k] = old[k];
                    }
                }
            }
            for k in 0..15 {
                let n = contact[k];
                let impact = self.v[k].dot(n).min(0.);
                let mut v = (self.p[k] - old[k]) / H;
                self.spin[k] = ((self.angle[k] - angles[k]) / H).clamp(-22., 22.) * 0.989;
                if n != Vec2::ZERO {
                    v = (v - n * v.dot(n)) * 0.75 - n * impact * 0.2;
                    self.spin[k] *= 0.8;
                }
                self.v[k] = v.clamp_length_max(if self.train_kick { 1250. } else { 550. }) * 0.997;
            }
        }
    }
}
pub struct DropFx {
    p: Vec2,
    v: Vec2,
    age: f32,
    mist: bool,
}
pub fn spray(fx: &mut Vec<DropFx>, p: Vec2, dir: Vec2, blood: u8, seed: &mut u32) {
    if blood == 0 {
        return;
    }
    fx.push(DropFx {
        p,
        v: dir * 25.,
        age: 0.,
        mist: true,
    });
    if blood == 2 {
        for _ in 0..9 {
            let v = Vec2::from_angle((rand(seed) - 0.5) * 2.4).rotate(dir)
                * (60. + rand(seed) * 170.)
                + Vec2::Y * 45.;
            fx.push(DropFx {
                p,
                v,
                age: 0.,
                mist: false,
            });
        }
    }
    if fx.len() > 256 {
        fx.drain(..fx.len() - 256);
    }
}
pub fn tick(fx: &mut Vec<DropFx>, arena: Arena, dt: f32) {
    fx.retain_mut(|d| {
        d.age += dt;
        if d.mist {
            d.p += d.v * dt;
            return d.age < 26. / 30.;
        }
        if d.v != Vec2::ZERO {
            d.v.y -= 470. * dt;
            let len = d.v.length() * dt;
            let dir = d.v.normalize_or_zero();
            let t = arena.trace(d.p, dir, len);
            d.p += dir * t;
            if t < len {
                d.v = Vec2::ZERO;
            }
        }
        d.age < 4.
    });
}
#[derive(Component)]
pub struct Particle(usize);
pub fn setup(c: &mut Commands) {
    for i in 0..256 {
        c.spawn((Moving, Particle(i), Sprite::default(), Visibility::Hidden));
    }
}
pub fn render(
    g: Res<Match>,
    assets: Res<AssetServer>,
    mut q: Query<(&Particle, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    for (id, mut s, mut tr, mut vis) in &mut q {
        let Some(d) = g.fx.get(id.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Visible;
        tr.translation = d.p.extend(if d.mist { 5. } else { -5. });
        if d.mist {
            *s = Sprite::from_image(assets.load("mist.png"));
            let x = (d.age * 30.).floor() * 128.;
            s.rect = Some(Rect::new(x, 0., x + 128., 128.));
            s.custom_size = Some(Vec2::new(190., 143.));
            tr.rotation = Quat::from_rotation_z(d.v.to_angle());
        } else {
            let landed = d.v == Vec2::ZERO;
            *s = Sprite::from_color(
                Color::srgba(0.53, 0.025, 0.02, (4. - d.age).min(1.)),
                if landed {
                    Vec2::new(6., 2.)
                } else {
                    Vec2::new(3., 2.)
                },
            );
            tr.rotation = Quat::from_rotation_z(d.v.to_angle());
        }
    }
}
#[test]
fn break_rules() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let a = Soldier::new(false, &r);
    let mut seed = 15;
    for (weapon, blood, modifier, count) in [(2, 2, 0, 13), (6, 1, 0, 13), (2, 2, 5, 0)] {
        let d = Doll::new(
            &a,
            Vec2::X,
            Config {
                modifier,
                ..default()
            },
            weapon,
            false,
            blood,
            &mut seed,
        );
        assert_eq!(d.links.len(), count);
    }
}
