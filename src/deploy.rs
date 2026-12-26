use super::*;
pub const END: f32 = 14.6;
fn u(t: f32, start: f32, end: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0., 1.)
}
fn ease(v: f32) -> f32 {
    v * v * (3. - 2. * v)
}
fn heli(t: f32) -> Vec2 {
    let fly = 1. - (1. - u(t, 0., 1.85)).powi(3);
    let depart = u(t, 4.35, 6.3).powi(2);
    Vec2::new(
        -200. + 1310. * fly + 1120. * depart,
        -167. - 33. * fly + 88. * depart + 4. * (t * 3.).sin(),
    )
}
fn lane(rank: usize) -> f32 {
    [0., -52., 52.][rank % 3]
}
fn delay(rank: usize) -> f32 {
    (rank.min(6) as f32 * 0.158) + (rank.saturating_sub(6) as f32 * 0.018)
}
#[derive(Default)]
pub struct Entry {
    released: u128,
    pub phase: Phase,
    pub doors: [f32; 4],

    pub clock: f32,
    pub elevator: f32,
    pub healed: bool,
    pub injured: bool,
    pub gate: f32,
    pub fire_cd: f32,

    pub shot: bool,

    saved: Option<usize>,
}
#[derive(Default, PartialEq, Clone, Copy)]
pub enum Phase {
    #[default]
    Start,
    Roof,
    RoofDuct,
    Shaft,
    Duct,
    Lab,
    Hall,
    Crawl,
    Lift,
    Fall,
    Debris,
    Field,
}
const DOORS: [(f32, f32, f32, f32); 4] = [
    (1277., 712., 66., 249.),
    (1810., 690., 124., 103.),
    (1060., 1111., 146., 96.),
    (2027., 712., 74., 249.),
];
const VENT: f32 = 110.;
fn lab_floor(x: f32) -> f32 {
    if (762.0..=1009.).contains(&x) {
        620.
    } else {
        699.
    }
}
fn route(t: f32, blue: bool, rank: usize) -> Vec2 {
    let v = t - delay(rank);
    let p = |x: f32, y: f32| Vec2::new(x, -y);
    if blue {
        let x = 1080. + lane(rank);
        let y = -heli(t).y + 28.;
        if v < 2.88 {
            return p(x, y + (389. - y) * ease(u(v, 1.9, 2.88)));
        }
        if v < 6.1 {
            return p(x + (VENT - x) * u(v, 2.88, 6.1), 389.);
        }
        if v < 7.55 {
            return p(VENT, 389. + 400. * ease(u(v, 6.1, 7.55)));
        }
        if v < 10.92 {
            return p(VENT + 657. * u(v, 7.55, 10.92), 789.);
        }
        if v < 11.65 {
            return p(767., 789. + 334. * u(v, 10.92, 11.65).powi(2));
        }
        let k = u(v, 11.65, 12.85);
        p(
            767. + (655. + (rank % 6) as f32 * 40. + (rank / 6) as f32 * 18. - 767.) * k,
            1123.,
        )
    } else {
        let room2 = rank % 2 == 1;
        let start = if room2 {
            1370. + ((rank / 2) % 6) as f32 * 56.
        } else {
            356. + ((rank / 2) % 4) as f32 * 86.
        };
        let clock = t - (rank / 2) as f32 * 0.24;
        let exit = if room2 { 3.3 } else { 7.5 };
        if clock < exit {
            let x = start + (1811. - start) * u(clock, 0.5, exit - 0.2);
            let y = if room2 || x < 640. {
                699.
            } else if x < 762. {
                let u = (x - 640.) / 122.;
                699. - (180. * u - 101. * u * u)
            } else if x <= 1009. {
                620.
            } else {
                let seconds = (x - 1009.) * (exit - 0.7) / (1811. - start);
                (620. + 382.5 * seconds * seconds).min(699.)
            };
            return p(x, y);
        }
        let target = if room2 { 976. } else { 1070. } + ((rank / 2) % 5) as f32 * 17.;
        p(
            1060. + (target - 1060.) * u(clock, exit + 0.26, exit + 1.),
            1123.,
        )
    }
}
impl Match {
    pub fn fighting(&self, i: usize) -> bool {
        !self.deploying() || self.entry.released & (1u128 << i) != 0
    }
    pub fn deploying(&self) -> bool {
        self.arrival < END
    }
    pub fn entry_rank(&self, i: usize) -> usize {
        self.stats[..i]
            .iter()
            .filter(|s| s.team == self.stats[i].team)
            .count()
    }
    pub fn in_aircraft(&self, i: usize) -> bool {
        self.deploying()
            && self.stats[i].team == 1
            && self.arrival < 1.9 + delay(self.entry_rank(i))
    }
    pub fn rappelling(&self, i: usize) -> bool {
        self.deploying()
            && self.stats[i].team == 1
            && (1.9..2.88).contains(&(self.arrival - delay(self.entry_rank(i))))
    }
    pub fn entry_hint(&self) -> &'static str {
        match self.entry.phase {
            Phase::Start => "INSERTION      [ENTER] SKIP",
            Phase::Roof => "A   LEFT VENT     /     D   WHITE ROOM     S   DESCEND",
            Phase::RoofDuct => "WHITE ROOM   /   A   D   STEER",
            Phase::Shaft => "VENT    /    D   EXIT RIGHT",
            Phase::Duct => "VENT    /    D   CRAWL RIGHT     A   BACK",
            Phase::Lab if self.actors[0].pos.x < 760. => "BROKEN WALL    /    SPACE   JUMP",
            Phase::Lab => "S + A   ENTER VENT (-5 HP)     /     D   WHITE ROOM",
            Phase::Crawl if self.actors[0].pos.y >= -705. && self.actors[0].pos.x < 1040. => {
                "A   CRAWL LEFT INTO VENT"
            }
            Phase::Crawl => "D   CRAWL RIGHT     /     SPACE   JUMP AT EXIT",
            Phase::Lift if !self.entry.shot => "A   WHITE ROOM     /     LMB   SHOOT ELEVATOR DOOR",
            Phase::Lift | Phase::Fall => "D   DROP INTO SHAFT",
            Phase::Debris if !self.entry.healed => "MOVE LEFT TO THE HEALTH PACK",
            Phase::Debris => "A   CLIMB LEFT TO THE ARENA",
            Phase::Hall => "E   LOWER PLATFORM    /    D   ELEVATOR",
            Phase::Field => "SQUAD DEPLOYING     [ENTER] SKIP",
        }
    }
    pub fn entry_shot(&mut self) -> bool {
        let a = &mut self.actors[0];
        if self.entry.phase != Phase::Lift || self.entry.shot || a.aim.x <= 0. {
            return false;
        }
        let y = a.shoulder().y + (2534. - a.shoulder().x) * a.aim.y / a.aim.x;
        if !(-715.0..=-565.).contains(&y) {
            return false;
        }
        self.entry.shot = true;
        a.flash = 0.065;
        true
    }
    pub fn deploy(&mut self, dt: f32) {
        if dt >= END {
            if let Some(slot) = self.entry.saved.take() {
                self.actors[0].slot = slot;
            }
        }
        self.advance_entry(dt, true)
    }
    fn advance_entry(&mut self, dt: f32, auto: bool) {
        self.entry.clock += dt;
        let t = (self.arrival + dt).min(if auto || self.entry.phase == Phase::Field {
            END
        } else {
            END - 0.01
        });
        self.arrival = t;
        for i in 0..self.actors.len() {
            if self.entry.released & (1u128 << i) != 0 {
                continue;
            }
            if i == 0 && !auto {
                if self.entry.phase == Phase::Field {
                    self.entry.released |= 1;
                }
                continue;
            }
            let rank = self.entry_rank(i);
            let blue = self.stats[i].team == 1;
            let a = &mut self.actors[i];
            let p = route(t, blue, rank);
            a.pos = p;
            a.v = (route(t + 0.01, blue, rank) - p) * 100.;
            if a.v.length() > 1100. {
                a.v = Vec2::ZERO
            }
            a.ground = a.v.y.abs() < 2.;
            a.crouch = blue && p.y < -741. && p.y >= -789.;
            a.aim = if a.v.x.abs() > 1. {
                Vec2::X * a.v.x.signum()
            } else if blue && p.y > -800. || !blue && p.y < -1000. {
                Vec2::NEG_X
            } else {
                Vec2::X
            };
            a.anim_time = t;
            let ready = if blue {
                12.85 + delay(rank)
            } else {
                (if rank % 2 == 1 { 4.3 } else { 8.5 }) + (rank / 2) as f32 * 0.24
            };
            if t >= END || i > 0 && t >= ready {
                self.entry.released |= 1u128 << i;
                a.cooldown = 0.;
                a.pos = self.graph.landing(p);
                a.ground = true;
                a.v = Vec2::ZERO;
                a.anim_time = 0.;
                a.crouch = false;
            }
        }
        if auto {
            self.camera = Arena::new(10).camera(self.actors[0].center());
        }
        for (i, &(x, y, _, _)) in DOORS.iter().enumerate() {
            let near = self.actors.iter().enumerate().any(|(k, a)| {
                !self.fighting(k)
                    && (a.pos.x - x).abs() < 125.
                    && (a.pos.y + y).abs() < 80.
                    && a.pos.y > -755.
                    || i == 2
                        && a.pos.y < -900.
                        && (a.pos.x - x).abs() < 70.
                        && (a.pos.y + y).abs() < 60.
            });
            let d = &mut self.entry.doors[i];
            *d = (*d + dt * if near { 30. / 11. } else { -30. / 11. }).clamp(0., 1.);
        }
    }
    pub fn steer_entry(&mut self, r: &Rules, dt: f32, keys: &ButtonInput<KeyCode>, mouse: Vec2) {
        use Phase::*;
        let blue = self.stats[0].team == 1;
        if self.entry.phase == Field {
            self.advance_entry(dt, false);
            return;
        }
        if self.entry.phase == Start {
            if blue && self.arrival == 0. {
                self.events.sounds.flyover()
            }
            if blue && self.arrival + dt < 2.88 {
                self.deploy(dt);
                return;
            }
            self.entry.phase = if blue { Roof } else { Lab };
            if blue {
                self.actors[0].pos = Vec2::new(1080., -389.);
                self.actors[0].ground = true;
                self.actors[0].v = Vec2::ZERO;
            }
        }
        self.entry.fire_cd = (self.entry.fire_cd - dt).max(0.);

        let axis = keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32;
        let down = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ShiftLeft);

        let jump = keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyW);
        let a = &mut self.actors[0];
        let e = &mut self.entry;
        a.anim_time += dt;
        a.aim = (mouse + self.camera - a.shoulder()).normalize_or(Vec2::X);
        if e.shot {
            e.elevator = (e.elevator + dt * 30.).min(18.);
        }
        {
            match e.phase {
                Roof | Lab | Hall => {
                    let (left, right, mut floor) = match e.phase {
                        Roof => (VENT, 1660., -389.),
                        _ => (181., 2085., -699.),
                    };
                    a.crouch = (down || e.phase == Roof && a.pos.x > 1580.) && a.ground;
                    a.v.x = axis as f32 * if a.crouch { 130. } else { 308. };
                    if jump && a.ground && !(e.phase == Roof && a.pos.x > 1550.) {
                        a.v.y = 390.;
                        a.ground = false;
                        a.anim_time = 0.;
                    }
                    a.v.y -= 765. * dt;
                    let old = a.pos;
                    a.pos += a.v * dt;
                    if e.phase != Roof {
                        floor = -lab_floor(a.pos.x);
                        if old.y < floor - 1. && lab_floor(old.x) > -floor && a.pos.y < floor {
                            a.pos.x = if old.x < 762. { 761.9 } else { 1009.1 };
                            a.v.x = 0.;
                            floor = -699.;
                        }
                        if (762.0..=1009.).contains(&a.pos.x) && a.pos.y > -575. {
                            a.pos.y = -575.;
                            a.v.y = a.v.y.min(0.);
                        }
                        if a.pos.y > floor + 1. {
                            a.ground = false
                        }
                    }
                    a.pos.x = a.pos.x.clamp(left, right);
                    if a.pos.y <= floor {
                        a.pos.y = floor;
                        a.ground = true;
                        a.v.y = 0.;
                    }
                    if e.phase == Roof {
                        if a.pos.x >= 1646. && (down || axis > 0) && a.ground {
                            a.ground = false;
                            a.v = Vec2::ZERO;
                            e.phase = RoofDuct;
                        } else if a.pos.x <= VENT + 12. && (down || axis < 0) && a.ground {
                            a.v = Vec2::ZERO;
                            a.ground = false;
                            a.crouch = true;
                            e.phase = Shaft;
                        }
                    } else {
                        for gate in [0, 3] {
                            let x = DOORS[gate].0;
                            if e.doors[gate] < 0.67 && (a.pos.x - x).abs() < 20. {
                                a.pos.x = x + (old.x - x).signum() * 20.;
                            }
                        }
                        e.phase = if a.pos.x < 1263. { Lab } else { Hall };
                        if down && axis < 0 && (1009.0..=1040.).contains(&a.pos.x) && a.ground {
                            e.phase = Crawl;
                            a.crouch = true;
                        }
                        if a.pos.x > 2055. {
                            e.phase = Lift;
                            e.saved = Some(a.slot);
                            a.slot = 0;
                        }
                        let d = 1;
                        if (a.pos.x - DOORS[d].0).abs() < 62.
                            && keys.just_pressed(KeyCode::KeyE)
                            && a.ground
                        {
                            // The E door connects two different rooms. Leave the exit under gravity.
                            e.phase = Field;
                            e.doors[2] = 1.;
                            a.pos = Vec2::new(DOORS[2].0 + (a.pos.x - DOORS[1].0), -1111.);
                            a.ground = false;
                            self.camera = Arena::new(10).camera(a.center());
                            a.v = Vec2::ZERO;
                            a.crouch = false;
                        }
                    }
                }
                RoofDuct | Shaft => {
                    let east = e.phase == RoofDuct;
                    a.ground = false;
                    a.crouch = true;
                    a.v.y = (a.v.y - 765. * dt).max(-600.);
                    a.pos.y += a.v.y * dt;
                    a.v.x = axis as f32 * 155.;
                    let (lo, hi) = if east { (1644., 1676.) } else { (110., 122.) };
                    a.pos.x = (a.pos.x + a.v.x * dt).clamp(lo, hi);
                    if east && a.pos.y <= -531. {
                        e.phase = Hall;
                        a.crouch = false;
                    } else if !east && a.pos.y <= -789. {
                        a.pos.y = -789.;
                        a.v.y = 0.;
                        a.ground = true;
                        e.phase = Duct;
                    }
                }
                Duct => {
                    a.v = Vec2::X * axis as f32 * 210.;
                    a.crouch = true;
                    a.pos.x = (a.pos.x + a.v.x * dt).max(VENT);
                    if a.pos.x >= 767. {
                        a.pos.x = 767.;
                        e.phase = Field;
                        a.crouch = true;
                        a.ground = false;
                        a.v = Vec2::ZERO;
                    }
                }
                Crawl => {
                    // The lip ends at x=998. Horizontal movement never assigns a fall height.
                    const EDGE: f32 = 998.;
                    const FLOOR: f32 = -789.;
                    const RIM: f32 = -699.;
                    let west = a.pos.x < 1020.;
                    let in_shaft = a.pos.x <= EDGE || a.pos.x >= 2054.;
                    let at_lip = a.pos.y >= RIM && a.pos.x <= 1040.;
                    a.crouch = true;
                    if jump && a.ground && in_shaft && !at_lip {
                        a.v.y = 390.;
                        a.ground = false;
                    }
                    let steer = if at_lip && axis < 0 && !down { 0 } else { axis };
                    a.v.x = steer as f32 * if at_lip { 130. } else { 170. };
                    let (lo, hi) = if at_lip {
                        (976., 1040.)
                    } else if a.pos.y <= FLOOR + 0.01 {
                        (976., 2093.)
                    } else if west {
                        (976., EDGE)
                    } else {
                        (2054., 2093.)
                    };
                    a.pos.x = (a.pos.x + a.v.x * dt).clamp(lo, hi);
                    let supported = at_lip && a.pos.x > EDGE;
                    let floor = if supported { RIM } else { FLOOR };
                    let old_v = a.v.y;
                    a.v.y = (old_v - 765. * dt).max(-600.);
                    a.pos.y += (old_v + a.v.y) * 0.5 * dt;
                    a.ground = a.pos.y <= floor && a.v.y <= 0.;
                    if a.ground {
                        a.pos.y = floor;
                        a.v.y = 0.;
                    }
                    if a.pos.y >= RIM && a.pos.x >= 2054. && a.v.y > 0. {
                        e.phase = Lift;
                        e.saved = Some(a.slot);
                        a.slot = 0;
                        a.crouch = false;
                    } else if at_lip && a.pos.x >= 1039. && axis > 0 {
                        e.phase = Lab;
                    } else if west && a.pos.y > RIM {
                        a.pos.y = RIM;
                        a.v.y = 0.;
                    }
                }
                Lift => {
                    a.flash = (a.flash - dt).max(0.);
                    let past = a.pos.y < -700.;
                    if !past && jump && a.ground {
                        a.v.y = 390.;
                        a.ground = false;
                    }
                    a.v.x = axis as f32 * if a.ground { 252. } else { 220. };
                    let lo = if past {
                        2590.
                    } else if e.doors[3] < 0.67 {
                        2047.
                    } else {
                        1960.
                    };
                    let hi = if e.elevator >= 17. { 2640. } else { 2506. };
                    a.pos.x = (a.pos.x + a.v.x * dt).clamp(lo, hi);
                    if a.pos.x < 1995. {
                        e.phase = Hall;
                        a.slot = e.saved.take().unwrap_or(a.primary);
                    }
                    a.v.y = (a.v.y - 870. * dt).max(-685.);
                    a.pos.y += a.v.y * dt;
                    if a.pos.x < 2590. && a.pos.y <= -699. && !past {
                        a.pos.y = -699.;
                        a.ground = true;
                        a.v.y = 0.;
                    } else {
                        a.ground = false;
                        if a.pos.y < -700. {
                            e.phase = Fall;
                        }
                    }
                }
                Fall | Debris => {
                    let steps = (dt * 60.).ceil().max(1.) as usize;
                    for k in 0..steps {
                        a.walk(r, dt / steps as f32, axis as f32, jump && k == 0, down);
                        if a.pos.x > 2650. {
                            a.pos.x = 2650.;
                            a.v.x = a.v.x.min(0.);
                        }
                        if a.ground && !e.injured && a.pos.y < -1350. {
                            e.injured = true;
                            self.events.sounds.landing();
                            e.phase = Debris;
                            a.hp = (self.stats[0].max / 5).max(1);
                            self.hits[6] = 0.55;
                            self.stats[0].since_hit = 0.;
                        }
                        if a.pos.x < 1830. {
                            e.gate = (e.gate + dt * 30. / steps as f32).min(22.);
                        }
                        if e.gate < 12. && a.pos.x < 1710. {
                            a.pos.x = 1710.;
                            a.v.x = a.v.x.max(0.);
                        }
                    }
                    if a.pos.x <= 1630. {
                        e.phase = Field;
                        a.slot = e.saved.take().unwrap_or(a.primary);
                    }
                }
                Field => {
                    a.walk(r, dt, axis as f32, jump, down);
                }
                Start => unreachable!(),
            }
        }
        // Damage is driven by overlap with the flame, including the standing edge.
        let in_fire = matches!(e.phase, Lab | Crawl)
            && ((995.0..=1058.).contains(&a.pos.x) && (-740.0..=-661.).contains(&a.pos.y)
                || (998.0..=1042.).contains(&a.pos.x) && (-587.0..=-501.).contains(&a.pos.y));
        if in_fire && e.fire_cd <= 0. {
            e.fire_cd = 0.60;
            self.events.sounds.fire(a.pos);
            let damage = if a.skin == 3 && self.stats[0].skill == 2 {
                3
            } else {
                5
            };
            a.hp = (a.hp - damage).max(0);
            self.hits[6] = 0.48;
            self.stats[0].since_hit = 0.;
            if a.hp == 0 {
                self.stats[0].dead = 2.4;
                e.phase = Field;
                a.v = Vec2::ZERO;
            }
        }
        if matches!(e.phase, RoofDuct | Shaft | Crawl | Duct) {
            a.crouch = true;
            let facing = if axis != 0 { axis as f32 } else { a.face() };
            a.aim = Vec2::new(facing, a.aim.y.clamp(-0.11, 0.11)).normalize();
        }
        let target = if matches!(e.phase, Fall | Debris | Field) {
            play::look_at(a, mouse)
        } else {
            Arena::new(10).camera(a.center())
        };
        self.camera = self.camera.lerp(target, 1. - (-10. * dt).exp());
        if self.entry.phase == Debris {
            self.collect(true, keys.just_pressed(KeyCode::KeyE));
        }
        self.advance_entry(dt, false);
    }
}
#[derive(Component)]
pub struct Prop(usize);
pub fn setup(mut c: Commands) {
    for i in 0..(98 + 64 * 2 * 3 + 4) {
        c.spawn((Moving, Prop(i), Sprite::default(), Visibility::Hidden));
    }
}
pub fn draw(
    g: Res<Match>,
    assets: Res<AssetServer>,
    mut q: Query<(&Prop, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let t = g.arrival;
    for (n, mut s, mut tr, mut vis) in &mut q {
        *vis = Visibility::Hidden;
        if !g.deploying() && !(g.cfg.map == 10 && (n.0 == 13 || n.0 == 14)) {
            continue;
        }
        let i = n.0;
        if i >= 482 {
            // Reuse the cross-braced vent lining from the west shaft.
            let (x, y, w, h) = [
                (1652., 367., 90., 48.),
                (1660., 428., 64., 78.),
                (1660., 390., 76., 6.),
                (1660., 460., 76., 6.),
            ][i - 482];
            *s = Sprite::from_image(assets.load("world/entry.png"));
            s.rect = Some(if i < 484 {
                Rect::new(79., 460., 137., 539.)
            } else {
                Rect::new(210., 397., 286., 403.)
            });
            s.custom_size = Some(Vec2::new(w, h));
            tr.translation = Vec3::new(x, -y, -6.);
            *vis = Visibility::Visible;
            continue;
        }
        if i >= 98 {
            let part = (i - 98) % 3;
            let col = ((i - 98) / 3) % 64;
            let right = i >= 98 + 192;
            let gate = if right { 3 } else { 0 };
            // Frame displacement measured from the original door_up (1361) movie clip.
            const TRAVEL: [f32; 12] =
                [0., 0., 22., 41., 58., 72., 84., 95., 102., 108., 111., 112.];
            let rise = TRAVEL[(g.entry.doors[gate] * 11.).round() as usize];
            if rise == 0. {
                continue;
            }
            // The far edge recedes by half a pixel per pixel of depth. Leave every
            // pixel outside the aperture untouched, including the original jambs.
            let dx = col as f32;
            let x = if right { 1988. } else { 1248. } + dx;
            let bevel = (dx - 33.).max(0.) * 0.53;
            let sill = 713. - bevel;
            let bottom = sill - rise;
            let edge = dx.min(63. - dx);
            let shade = 0.64 + 0.36 * (edge / 12.).min(1.);
            let (source_x, source_y, top, base, tint) = match part {
                0 => {
                    // Bare wall texture beneath the lintel. No furniture or side-room fixtures.
                    let end = sill.min(691.);
                    if end <= bottom {
                        continue;
                    }
                    let brightness = shade * (if right { 0.32 } else { 0.44 });
                    (
                        1906. + dx,
                        690. - (end - bottom),
                        bottom,
                        end,
                        Color::srgb(brightness * 0.87, brightness * 0.97, brightness),
                    )
                }
                1 => {
                    let top = bottom.max(691.);
                    if top >= sill {
                        continue;
                    }
                    (1465. + dx, top, top, sill, Color::srgb(0.83, 0.87, 0.85))
                }
                _ => {
                    let top = sill - 150.;
                    (x, top + rise, top, bottom, Color::WHITE)
                }
            };
            let height = base - top;
            *s = Sprite::from_image(assets.load("world/entry.png"));
            s.rect = Some(Rect::new(
                source_x,
                source_y,
                source_x + 1.,
                source_y + height,
            ));
            s.custom_size = Some(Vec2::new(1.015, height));
            s.color = tint;
            tr.translation = Vec3::new(x + 0.5, -(top + base) * 0.5, -5. + part as f32 * 0.1);
            *vis = Visibility::Visible;
            continue;
        }
        if (13..98).contains(&i) {
            let e = &g.entry;
            let (id, frame, pos, z) = match i {
                13 => (1388, e.elevator as usize, Vec2::new(2616.4, -1036.4), -4.),
                14 => (
                    1361,
                    (e.gate as usize).min(13),
                    Vec2::new(1698., -1234.),
                    -4.,
                ),
                17..=97 => {
                    let k = i - 17;
                    let emitter = k / 27;
                    let age = (e.clock * 30. + (k % 27) as f32 * 1.13).rem_euclid(28.);
                    let seed = (k as f32 * 8.3).sin();
                    let base = [
                        Vec2::new(1020., -520.),
                        Vec2::new(1035., -700.),
                        Vec2::new(1031., -693.),
                    ][emitter];
                    let pos = base
                        + Vec2::new(
                            seed * (7. + age * 0.43) + (e.clock * 6. + age * 0.25).sin() * 5.,
                            age * 2.25,
                        );
                    (1907, age as usize, pos, -1.)
                }
                _ => continue,
            };
            *s = Sprite::from_image(assets.load(format!("world/f{id}_{frame}.png")));
            if id == 1907 {
                s.custom_size = Some(Vec2::splat(25. + frame as f32 * 0.55));
                s.color = Color::srgba(1., 0.85, 0.56, 1. - frame as f32 / 36.);
            }
            if i == 14 {
                tr.rotation = Quat::from_rotation_z(-0.019);
                tr.scale.y = 1.046;
            }
            tr.translation = pos.extend(z);
            *vis = Visibility::Visible;
            continue;
        }
        let (p, z) = if i == 0 {
            if t > 6.3 {
                continue;
            }
            *s = Sprite::from_image(
                assets.load(format!("world/heli{}.png", (t * 30.) as usize % 8)),
            );
            tr.rotation =
                Quat::from_rotation_z(0.11 * (1. - u(t, 0., 1.75)) - 0.12 * u(t, 4.45, 5.65));
            (heli(t), 3.)
        } else if i <= 3 {
            if i > g.stats.iter().filter(|a| a.team == 1).count() {
                continue;
            }
            let h = (419. + heli(t).y) * u(t, 1.55, 1.94) * (1. - u(t, 4.51, 4.95));
            if h < 1. {
                continue;
            }
            *s = Sprite::from_color(view::rgb(0x252425), Vec2::new(3., h));
            (
                Vec2::new(1065. + lane(i - 1), heli(t).y + 30. - h * 0.5),
                -0.5,
            )
        } else {
            let j = (i - 4) / 3;
            if j == 0 {
                continue;
            }
            let part = (i - 4) % 3;
            let (x, y, w, h) = DOORS[j];
            let lift = ease(g.entry.doors[j]);
            if lift < 0.001 {
                continue;
            }
            let mut at = Vec2::new(x, -y + h / 2.);
            // Sample the original leaves directly, keeping their lighting and edge ink.
            let mut slice = |x0: f32, y0: f32, width: f32, height: f32| {
                *s = Sprite::from_image(assets.load("world/drop.png"));
                s.rect = Some(Rect::new(x0, y0, x0 + width, y0 + height));
                s.custom_size = Some(Vec2::new(width, height));
            };
            if part == 0 {
                // Both exits look into the same recess. The lower row of the atlas contains furniture.
                slice(1900., 690. - h, 55., h);
                s.custom_size = Some(Vec2::new(w, h));
                s.color = Color::srgb(0.24, 0.29, 0.32);
            } else {
                let width = w * 0.5 * (1. - 0.77 * lift);
                let left = part == 1;
                slice(if left { x - width } else { x }, y - h, width, h);
                at.x += if left { -1. } else { 1. } * (w - width) / 2.;
            }
            (at, -5. + part as f32 * 0.08)
        };
        tr.translation = p.extend(z);
        *vis = Visibility::Visible;
    }
}

#[test]
fn lab_jump_and_landing_are_continuous() {
    for rank in (0..12).step_by(2) {
        let mut prev = route(0., false, rank);
        let mut landed = false;
        for tick in 1..540 {
            let p = route(tick as f32 / 60., false, rank);
            if p.x > 1200. {
                break;
            }
            assert!((p - prev).length() < 9., "{rank} {prev:?} {p:?}");
            landed |= p.x > 1100. && p.y == -699.;
            prev = p;
        }
        assert!(landed);
    }
}
