use bevy::prelude::*;
use std::collections::HashMap;
include!("weapon_frames.rs");
pub fn level(primary: usize, secondary: usize) -> u16 {
    FRAMES[primary].4.max(FRAMES[secondary].4).max(1)
}
pub fn load_mag(g: &Gun, skin: usize, level: u16, skill: usize) -> Mag {
    let base = [65u32, 90, 100, 130][skin];
    let growth = [65u32, 100, 130, 170][skin];
    let mastery = if skill == 1 { [0, 10, 0, 20][skin] } else { 0 };
    let pct = (base + mastery) * 49 + growth * (level - 1) as u32;
    let total = (g.cap as u32 * (1 + g.spare as u32) * pct).div_ceil(4900) as u16;
    Mag {
        rounds: g.cap,
        spare: total.saturating_sub(g.cap),
    }
}

#[derive(Clone)]
pub struct Gun {
    pub name: String,
    pub speed: f32,
    pub damage: i32,
    pub cap: u16,
    pub spare: u16,
    pub auto: bool,
    pub delay: f32,
    pub reload_time: f32,

    pub pose: String,
    pub index: usize,
}
#[derive(Resource)]
pub struct Rules {
    pub guns: Vec<Gun>,
    pub movement: HashMap<String, f32>,
}
impl Gun {
    pub fn pace(&self) -> f32 {
        self.speed / 220.
    }
}
impl Rules {
    #[cfg(test)]
    pub fn parse(csv: &str, physics: &str) -> Self {
        Self::with_speeds(csv, physics, include_str!("../assets/weapon_speed.csv"))
    }
    pub fn with_speeds(csv: &str, physics: &str, speeds: &str) -> Self {
        let mut table = HashMap::new();
        for row in speeds.lines().skip(1).filter(|l| !l.is_empty()) {
            let mut cells = row.split(',');
            let name = cells.next().unwrap();
            let kind = cells.next().unwrap();
            let speed = cells
                .next()
                .unwrap()
                .parse::<f32>()
                .expect("weapon_speed.csv speed");
            assert!(
                speed.is_finite() && speed > 0. && table.insert(name, (kind, speed)).is_none(),
                "Invalid or duplicate speed for {name}"
            );
        }
        let guns: Vec<_> = csv
            .lines()
            .skip(1)
            .filter(|l| !l.is_empty())
            .enumerate()
            .map(|(i, l)| {
                let a: Vec<_> = l.split(',').collect();
                let (kind, speed) = table
                    .remove(a[0])
                    .unwrap_or_else(|| panic!("Missing weapon speed for {}", a[0]));
                assert_eq!(kind, ARMS[i].kind, "Type mismatch for {}", a[0]);
                let weapon = Gun {
                    name: a[0].into(),
                    speed,
                    damage: a[1].parse().unwrap(),
                    cap: a[2].parse().unwrap(),
                    spare: a[3].parse().unwrap(),
                    auto: a[4].parse().unwrap(),
                    delay: a[5].parse().unwrap(),
                    index: i,
                    reload_time: (FRAMES[i].3 - FRAMES[i].2) as f32 / 30.,

                    pose: a[8].into(),
                };
                assert!(
                    weapon.reload_time > 0.
                        && weapon.cap > 0
                        && weapon.delay > 0.
                        && weapon.damage > 0
                );
                weapon
            })
            .collect();
        assert_eq!(guns.len(), ARMS.len());
        assert!(table.is_empty(), "Unexpected weapon speed entry");
        let movement = physics
            .lines()
            .map(|line| {
                let (k, v) = line.split_once('=').unwrap();
                (k.to_owned(), v.parse().unwrap())
            })
            .collect();
        Self { guns, movement }
    }
}
#[derive(Clone, Copy)]
pub struct Mag {
    pub rounds: u16,
    pub spare: u16,
}
#[derive(Clone)]
pub struct Soldier {
    pub map: usize,
    pub dye: usize,
    pub secondary: usize,
    pub primary: usize,
    pub pos: Vec2,
    pub v: Vec2,
    pub hp: i32,
    pub ground: bool,
    pub chute: bool,
    pub folding: f32,
    pub landing_x: f32,
    pub aim: Vec2,
    pub slot: usize,
    pub mags: Vec<Mag>,
    pub reserves: Vec<u16>,
    pub reload: f32,
    pub cooldown: f32,
    pub flash: f32,
    pub hit: f32,
    pub skin: usize,
    pub anim_time: f32,
    pub landing: f32,
    pub crouch: bool,
    pub has_fired: bool,
    pub recoil: f32,
    pub swap: f32,
    pub accuracy: f32,
    walking_off: bool,
    grace: f32,
    queued: f32,
    climb: f32,
    pub mantle: f32,
    pub big_step: bool,
}
impl Soldier {
    pub fn new(bot: bool, r: &Rules) -> Self {
        let mut actor = Self {
            map: 2,
            dye: 0,
            secondary: 0,
            primary: 3,
            pos: crate::Arena::new(2).node(if bot { 2 } else { 1 }, 0),
            v: Vec2::ZERO,
            hp: if bot { 85 } else { 100 },
            skin: if bot { 1 } else { 3 },
            anim_time: 0.,
            landing: 0.,
            crouch: false,
            has_fired: false,
            recoil: 0.,
            swap: 0.,
            accuracy: 0.7,
            walking_off: false,
            grace: 0.,
            queued: 0.,
            climb: 0.,
            mantle: 0.,
            big_step: false,
            ground: true,
            chute: false,
            folding: 0.,
            landing_x: 0.,
            aim: if bot { Vec2::NEG_X } else { Vec2::X },
            slot: if bot { 2 } else { 0 },
            mags: Vec::new(),
            reserves: Vec::new(),
            reload: 0.,
            cooldown: if bot { 1.5 } else { 0. },
            flash: 0.,
            hit: 0.,
        };
        actor.choose(actor.skin, r);
        actor
    }
    #[cfg(test)]
    pub fn reset_launch(&mut self, p: Vec2) {
        self.pos = p;
        self.ground = true;
        self.v = Vec2::ZERO;
        self.climb = 0.;
        self.walking_off = false;
        self.mantle = 0.;
        self.grace = 0.;
        self.queued = 0.;
        self.crouch = false;
    }
    pub fn glide(&self, t: f32, i: usize) -> f32 {
        let side = (self.landing_x - 1440.).signum();
        let depth = (self.landing_x - 1440.).abs();
        // Keep canopies apart until final approach. Swing dies away above the deck.
        let spread = ((1080. + self.pos.y) / 340.).clamp(0., 1.);
        let x = self.landing_x
            + spread * (side * depth * 2.25 + 16. * (t * 2.5 + i as f32 * 1.2).sin());
        let remaining = ((1110. + self.pos.y) / 120.).max(0.15);
        let limit = (if remaining < 2. { 0.86 } else { 0.62 }) as f32;
        ((x - self.pos.x) * 0.018).clamp(-limit, limit)
    }
    pub fn center(&self) -> Vec2 {
        self.pos + Vec2::Y * if self.crouch { 21. } else { 34. }
    }
    pub fn walk(&mut self, r: &Rules, dt: f32, axis: f32, jump: bool, drop: bool) {
        let m = &r.movement;
        let ground = self.ground;
        let arena = crate::Arena::new(self.map);
        if ground {
            self.grace = 0.09;
            self.climb = 0.;
        } else {
            self.grace -= dt;
        }
        self.queued = if jump { 0.115 } else { self.queued - dt };
        let was_low = self.crouch;
        self.crouch = drop && ground && self.queued <= 0. || !arena.clear(self.pos, false);
        if self.crouch != was_low {
            self.anim_time = 0.;
        }
        let rising = self.v.y > 0.;
        let running = self.v.x.abs() >= 5.;
        self.landing -= dt;
        self.folding -= dt;
        let rate = if axis == 0. {
            if self.ground {
                "xBrake"
            } else {
                "xAirBrake"
            }
        } else if self.ground {
            "xAcc"
        } else {
            "xAirAcc"
        };
        let rate = if self.crouch && axis == 0. {
            "xCrouchBrake"
        } else {
            rate
        };
        // Preserve the jump envelope used to bake platform links.
        if ground {
            self.walking_off = false;
        }
        let pace = if (ground || self.walking_off) && !jump && self.queued <= 0. {
            r.guns[self.slot].pace()
        } else {
            1.
        };
        let step = m[rate] * 900. * dt * pace;
        self.v.x += (axis * m[if self.crouch { "xCrouchMax" } else { "xMax" }] * 30. * pace
            - self.v.x)
            .clamp(-step, step);
        let takeoff = self.queued > 0. && self.grace > 0. && !self.crouch;
        if takeoff {
            self.walking_off = false;
            // Symbol 1349, cyan surface. Unit.as sets modJump to 1.8.
            let jet = ground && arena.geyser(self.pos);
            self.v.y = m["yJump"] * 30. * if jet { 1.8 } else { 1. };
            // A low train ceiling otherwise cancels all upward speed mid-arc.
            if matches!(self.map, 2 | 3)
                && (630.0..690.).contains(&self.pos.x)
                && (1651.0..1670.).contains(&-self.pos.y)
                && axis > 0.
            {
                self.v.y = 330.;
            }
            self.grace = 0.;
            self.queued = 0.;
        }
        self.climb -= dt;
        self.mantle -= dt;
        if takeoff || self.crouch {
            self.mantle = 0.;
        }
        if axis != 0.
            && !self.crouch
            && !takeoff
            && self.climb <= 0.
            && !(matches!(self.map, 6 | 7) && (ground || self.walking_off))
            && !(self.map == 10 && self.pos.x > 1740. && self.pos.y < -700.)
        {
            let side = Vec2::X * axis.signum() * 17.;
            let probe = |y: f32| arena.solid(self.pos + side + Vec2::Y * y);
            let high = matches!(self.map, 2..=5 | 12 | 13)
                && !ground
                && self.v.y >= -135.
                && probe(55.)
                && !probe(76.);
            let big = probe(40.);
            if (high || (big || probe(20.)) && !probe(55.))
                && arena.clear(self.pos + Vec2::Y * 3., false)
            {
                self.v.y = self.v.y.max(if high {
                    345.
                } else if big {
                    300.
                } else {
                    210.
                });
                if self.mantle <= 0. {
                    self.big_step = high || big;
                    self.mantle = if self.big_step { 12. / 30. } else { 5. / 30. };
                }
                self.climb = 0.24;
                self.grace = 0.;
                self.queued = 0.;
            }
        }
        let vy = self.v.y;
        let follow_floor = ground && vy == 0. && !takeoff && !self.chute;
        let gravity = if self.chute { 0.2 } else { 1. };
        self.v.y = (vy - m["yGrav"] * 900. * dt * gravity).max(-m["yMax"] * 30. * gravity);
        // Grounded movement follows the floor directly. Repeatedly integrating
        // gravity here lets the feet drift a fraction of a pixel each tick.
        let delta = Vec2::new(
            self.v.x,
            if follow_floor {
                0.
            } else {
                (vy + self.v.y) * 0.5
            },
        ) * dt
            + Vec2::Y * if takeoff { m["yJumpBoost"] } else { 0. };
        let steps = delta.abs().max_element().ceil().max(1.) as usize;
        let d = delta / steps as f32;
        self.ground = false;
        for _ in 0..steps {
            if self.v.x != 0. {
                let q = self.pos + Vec2::X * d.x;
                if arena.clear(q, self.crouch) {
                    self.pos = q
                } else {
                    let mut climbed = false;
                    if (ground && !takeoff || self.climb > 0.) && self.v.y <= 300. {
                        // The tutorial debris has 30–32 px risers between the bins.
                        let rise = if self.map == 10 && self.pos.x > 1740. && self.pos.y < -1300. {
                            34
                        } else {
                            22
                        };
                        for lift in 1..=rise {
                            let up = Vec2::Y * lift as f32;
                            if !arena.clear(self.pos + up, self.crouch) {
                                break;
                            }
                            if arena.clear(q + up, self.crouch) {
                                self.pos = q + up;
                                climbed = true;
                                break;
                            }
                        }
                    }
                    if !climbed {
                        // Preserve forward pressure against the undercarriage until the boot clears.
                        if self.mantle > 0. && matches!(self.map, 4 | 5) && axis * self.v.x > 0. {
                            self.v.x = self.v.x.clamp(-115., 115.);
                        } else {
                            self.v.x = 0.;
                        }
                    }
                }
            }
            if !follow_floor && self.v.y != 0. {
                let q = self.pos + Vec2::Y * d.y;
                if arena.clear(q, self.crouch) {
                    self.pos = q
                } else {
                    // Release a boot trapped by a pixel lip without crossing a ceiling.
                    if d.y > 0. && !arena.solid(q + Vec2::Y * if self.crouch { 43. } else { 65. }) {
                        if let Some(side) = [-1., 1., -2., 2., -3., 3.].into_iter().find(|dx| {
                            arena.clear(self.pos + Vec2::X * *dx, self.crouch)
                                && arena.clear(q + Vec2::X * *dx, self.crouch)
                        }) {
                            self.pos = q + Vec2::X * side;
                            continue;
                        }
                    }
                    self.ground = d.y < 0.;
                    self.v.y = 0.;
                }
            }
        }
        if follow_floor {
            // Only descend as far as a short continuous slope permits. Check
            // each pixel and never commit the descent over an open ledge.
            let reach = if delta.x == 0. {
                0
            } else {
                (delta.x.abs().ceil() as usize + 1).min(6)
            };
            self.ground = false;
            for depth in 0..=reach {
                let feet = self.pos - Vec2::Y * depth as f32;
                if !arena.clear(feet - Vec2::Y, self.crouch) {
                    self.pos = feet;
                    self.ground = true;
                    self.v.y = 0.;
                    break;
                }
            }
        } else if self.v.y <= 0. && !arena.clear(self.pos - Vec2::Y, self.crouch) {
            self.ground = true;
            self.v.y = 0.;
        }
        if follow_floor && !self.ground && matches!(self.map, 6 | 7) {
            self.walking_off = true;
        }
        if self.ground && !ground {
            if self.chute {
                self.folding = 0.2;
            }
            self.chute = false;
            self.landing = 0.5;
        }
        if self.ground != ground || rising != (self.v.y > 0.) || running != (self.v.x.abs() >= 5.) {
            self.anim_time = 0.;
        } else {
            self.anim_time += dt;
        }
    }
    pub fn firing_slot(&self) -> usize {
        if ARMS[self.slot].kind == "Shield" {
            self.secondary
        } else {
            self.slot
        }
    }
    pub fn spread(&self) -> (f32, f32) {
        let w = &ARMS[self.firing_slot()];
        if w.kind == "Melee" {
            return (0., 0.);
        }
        let base = (10. - w.accuracy * 0.1).max(0.) + self.recoil;
        let braced = self.crouch && ARMS[self.slot].kind == "Shield";
        let factor = if braced {
            2.
        } else if self.crouch {
            0.6
        } else if !self.ground {
            1.2
        } else if self.v.x.abs() > 1. {
            1.1
        } else {
            1.
        };
        (
            base.to_radians(),
            (base * factor * (2. - self.accuracy * if braced { 0.5 } else { 1. })).to_radians(),
        )
    }
    pub fn fire_weapon(
        &mut self,
        r: &Rules,
        dt: f32,
        pull: bool,
        reload: bool,
        skill: usize,
        modifier: usize,
    ) -> bool {
        let slot = self.slot;
        let feed = self.skin == 3 && skill == 3 && ARMS[slot].kind == "Machine Gun";
        if feed && self.mags[slot].rounds == 0 && self.mags[slot].spare > 0 {
            self.mags[slot].rounds = 1;
            self.mags[slot].spare -= 1;
        }
        let reserve = self.mags[slot].spare;
        let fired = self.trigger(r, dt, pull, reload && !feed);
        let m = &mut self.mags[slot];
        if modifier == 2 {
            m.spare = reserve;
        }
        if fired {
            if modifier == 3 || ARMS[slot].kind == "Melee" {
                m.rounds += 1
            } else if feed && m.spare > 0 {
                m.rounds += 1;
                if modifier != 2 {
                    m.spare -= 1;
                }
            }
        }
        fired
    }
    pub fn trigger(&mut self, r: &Rules, dt: f32, pull: bool, reload: bool) -> bool {
        let gun = &r.guns[self.slot];
        let mag = &mut self.mags[self.slot];
        self.swap = (self.swap - dt).max(0.);
        self.recoil = (self.recoil - 1.5 * dt).max(0.);
        self.cooldown -= dt;
        self.flash -= dt;
        self.hit -= dt;
        if self.reload > 0. {
            self.reload -= dt;
            if self.reload <= 0. {
                let fill = mag.spare.min(gun.cap - mag.rounds);
                mag.rounds += fill;
                mag.spare -= fill;
            }
            return false;
        }
        if (reload || mag.rounds == 0) && mag.spare > 0 && mag.rounds < gun.cap {
            self.reload = gun.reload_time;
            return false;
        }
        if !pull || self.cooldown > 0. || mag.rounds == 0 {
            return false;
        }
        self.cooldown = gun.delay;
        self.flash = 0.065;
        self.has_fired = true;
        let base = (10. - ARMS[self.slot].accuracy * 0.1).max(0.);
        if self.recoil < base * 0.7 {
            self.recoil += 0.3;
        }
        mag.rounds -= 1;
        true
    }
}
#[cfg(test)]
pub fn ray_hit(start: Vec2, dir: Vec2, target: Vec2, radius: f32) -> bool {
    let d = target - start;
    d.dot(dir) >= 0. && d.perp_dot(dir).abs() <= radius
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rules() -> Rules {
        Rules::parse(
            include_str!("../assets/weapons.csv"),
            include_str!("../assets/movement.txt"),
        )
    }
    #[test]
    fn cycle() {
        let r = rules();
        let mut a = Soldier::new(false, &r);
        let reserve = a.mags[0].spare;
        assert!(a.trigger(&r, 0., true, false));
        assert!(!a.trigger(&r, 0.01, true, false));
        a.trigger(&r, 0.3, false, true);
        a.trigger(&r, r.guns[0].reload_time + 0.01, false, false);
        assert_eq!(a.mags[0].rounds, r.guns[0].cap);
        assert_eq!(a.mags[0].spare, reserve - 1);
    }
    #[test]
    fn train_roof_and_floor() {
        for dt in [0.01, 0.033, 0.05] {
            let r = rules();
            let mut a = Soldier::new(false, &r);
            let start = a.pos;
            let arena = crate::Arena::new(2);
            let roof = arena.trace(a.center(), Vec2::Y, 200.) + 34.;
            assert!(roof > 85. && roof < 160., "{start:?} {roof}");
            let mut top = 0f32;
            for i in 0..180 {
                a.walk(&r, dt, 0., i == 0, false);
                assert!(arena.clear(a.pos, false));
                top = top.max(a.pos.y - start.y);
            }
            assert!((top + 65. - roof).abs() < 2., "{top} {roof}");
            assert!(a.ground && (a.pos.y - start.y).abs() < 1.);
        }
    }
    #[test]
    fn aim_and_win() {
        assert!(ray_hit(Vec2::ZERO, Vec2::X, Vec2::new(50., 10.), 16.));
        assert!(!ray_hit(Vec2::ZERO, Vec2::X, Vec2::new(-50., 0.), 16.));
    }
}

#[test]
fn reload_and_rig() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut p = Soldier::new(false, &r);
    for skin in 0..4 {
        p.choose(skin, &r);
        assert_eq!(p.hp, crate::rig::CLASSES[skin].1);
        for (i, g) in r.guns.iter().enumerate() {
            p.slot = i;
            if matches!(g.pose.as_str(), "knife" | "sword") {
                p.cooldown = 0.;
                p.mags[i].rounds = 1;
                assert!(p.trigger(&r, 0., true, false));
                let (first, count) = if g.pose == "knife" {
                    (537, 12)
                } else {
                    (550, 15)
                };
                for n in 0..count {
                    p.cooldown = g.delay * (1. - (n as f32 + 0.2) / count as f32);
                    assert_eq!(p.arm_frame(g), first + n);
                }
                p.cooldown = 0.;
                assert_eq!(p.arm_frame(g), first - 1);
                continue;
            }
            p.mags[i] = Mag {
                rounds: 0,
                spare: 2,
            };
            p.trigger(&r, 0., false, true);
            let first = p.arm_frame(g);
            p.trigger(&r, g.reload_time * 0.5, false, false);
            assert!(p.arm_frame(g) > first && p.arm_frame(g) < FRAMES[i].3);
            p.trigger(&r, g.reload_time * 0.6, false, false);
            assert_eq!(
                (p.mags[i].rounds, p.mags[i].spare),
                (g.cap.min(2), 2 - g.cap.min(2))
            );
        }
    }
    for n in 0..450 {
        p.anim_time = n as f32 / 30.;
        p.v.x = if n % 2 == 0 { 150. } else { -150. };
        p.ground = n % 3 != 0;
        p.crouch = n % 5 == 0;
        assert!(p.head().is_finite() && p.shoulder().is_finite() && p.body_frame() < 408);
    }
}

pub struct Arm {
    pub class: usize,
    pub kind: &'static str,
    pub range: f32,
    pub accuracy: f32,
    pub force: f32,
    pub split: f32,
    pub reduce: f32,
    pub reflect: f32,
    pub splash: f32,
    pub crit: f32,
    pub bonus: f32,
}
include!("catalog.rs");
pub fn weapons(class: usize) -> Vec<usize> {
    ARMS.iter()
        .enumerate()
        .filter_map(|(k, a)| (a.class == class).then_some(k))
        .collect()
}

impl Arm {
    // Desired stand-off, minimum firing distance, sight radius.
    pub fn tactics(&self) -> (f32, f32, f32) {
        match self.kind {
            "Sniper" => (395., 0., 450.),
            "Melee" => (32., 0., 360.),
            "Shield" => (112., 0., 350.),
            "Shotgun" => (105., 0., 340.),
            "Machine Gun" => (310., 0., 425.),
            "Explosive" => (330., self.splash.max(95.) + 30., 420.),
            "Assault Rifle" => (285., 0., 410.),
            "Magnum" => (250., 0., 400.),
            "SMG" | "Machine-Pistol" => (165., 0., 370.),
            _ => (195., 0., 360.),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    None,
    Dash,
    Solid,
    Smoke,
    Projectile,
}
#[derive(Clone, Copy)]
pub struct Optics {
    pub vision: f32,
    pub kind: Kind,
    pub layers: [(f32, u32, f32); 2],
}
include!("optics.rs");
