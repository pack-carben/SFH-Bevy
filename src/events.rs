use super::*;
include!("supply_data.rs");
struct Supply {
    p: Vec2,
    kind: usize,
    angle: f32,
    reset: f32,
    left: f32,
}
#[derive(Default)]
pub struct Events {
    nodes: Vec<Supply>,
    bursts: Vec<(Vec2, usize, f32)>,
    pub sounds: mix::Effects,
    pub pointer: Option<Vec2>,
    hit: Option<(Vec2, play::Hit, bool, i32, f32)>,
    speaker: usize,
    line: &'static str,
    age: f32,
    voice: u8,
    shake: f32,
    gas: f32,
    feed: Vec<(usize, usize, usize, f32)>,
}
impl Events {
    pub fn new(map: usize) -> Self {
        let a = Arena::new(map);
        let mut nodes: Vec<_> = NODES
            .iter()
            .filter(|n| n.0 == a.id)
            .map(|&(_, kind, x, y, reset, angle)| Supply {
                p: Vec2::new(x, -y),
                kind,
                reset,
                angle,
                left: 0.,
            })
            .collect();
        // The two campaign-only layouts lack multiplayer pickup markers.
        for &(k, i) in match a.id {
            8 => &[(0, 0), (2, 2), (0, 4)][..],
            9 => &[(0, 1), (2, 3), (2, 4), (0, 6)],
            7 => &[(2, 5)],
            _ => &[],
        } {
            nodes.push(Supply {
                p: a.node(0, i),
                kind: k,
                reset: if k == 0 { 10. } else { 15. },
                angle: 0.,
                left: 0.,
            });
        }
        Self { nodes, ..default() }
    }
    pub fn log(&mut self, i: usize, j: usize, slot: usize) {
        self.feed.insert(0, (i, j, slot, 3.));
        self.feed.truncate(4);
    }
    pub fn mark_hit(&mut self, p: Vec2, part: play::Hit, crit: bool, damage: i32) {
        if let Some((old, prev, was, total, t)) = &mut self.hit {
            if *t == 0. && p.distance(*old) < 10. {
                *total += damage;
                if part == play::Hit::Head {
                    *prev = part;
                }
                *was |= crit;
                return;
            }
        }
        self.hit = Some((p, part, crit, damage, 0.));
    }
    pub fn tick(&mut self, dt: f32) {
        if let Some(hit) = &mut self.hit {
            hit.4 += dt;
            if hit.4 > 0.58 {
                self.hit = None
            }
        }
        self.feed.retain_mut(|row| {
            row.3 -= dt;
            row.3 > 0.
        });
        for n in &mut self.nodes {
            n.left = (n.left - dt).max(0.);
        }
        self.bursts.retain_mut(|(_, id, t)| {
            *t += dt;
            *t < match id {
                1901 => 1.2,
                2003 => 1.,
                2042 => 0.5,
                _ => 10. / 30.,
            }
        });
        self.age += dt;
        self.shake = (self.shake - dt).max(0.);
        self.gas = (self.gas - dt).max(0.);
    }
    pub fn burst(&mut self, p: Vec2, id: usize) {
        self.bursts.push((p, id, 0.));
    }
    pub fn kick(&self) -> Vec2 {
        let t = self.shake;
        Vec2::new((t * 125.).sin(), (t * 94.).sin()) * t * 30.
    }
}
const CALLS: [(&str, &str, u8); 11] = [
    ("Team Overdrive", "Hostile Overdrive", 0),
    ("Team Helicopter", "Hostile Helicopter", 1),
    (
        "Team Regeneration", "Hostile Regeneration",
        3,
    ),
    (
        "Team Armor", "Hostile Armor",
        5,
    ),
    ("Team Smoke", "Hostile Smoke", 0),
    (
        "Team Radar", "Hostile Radar",
        7,
    ),
    ("Team Airstrike", "Hostile Airstrike", 9),
    ("Team Mine", "Hostile Mine", 0),
    (
        "Team Gas", "Hostile Gas",
        11,
    ),
    (
        "Team Reflection", "Hostile Reflection",
        13,
    ),
    ("Team Ignition", "Hostile Ignition", 15),
];
impl Match {
    pub fn supply_goal(&self, i: usize) -> Option<Vec2> {
        let a = &self.actors[i];
        let s = &self.stats[i];
        let hurt = a.hp * 2 < s.max;
        let gun = if ARMS[a.primary].kind == "Shield" {
            a.secondary
        } else {
            a.primary
        };
        let dry = [gun, a.secondary]
            .into_iter()
            .any(|k| a.mags[k].spare == 0 && a.mags[k].rounds == 0);
        let empty = [gun, a.secondary]
            .into_iter()
            .all(|k| a.mags[k].spare == 0 && a.mags[k].rounds == 0);
        let hurt = hurt && !empty;
        let dry = dry && !hurt;
        if !hurt && !dry {
            return None;
        }
        self.events
            .nodes
            .iter()
            .filter(|n| n.left == 0. && n.reset < 100. && if n.kind >= 2 { hurt } else { dry })
            .min_by_key(|n| {
                (n.p.distance(a.pos) + if hurt && n.kind < 2 { 260. } else { 0. }) as i32
            })
            .map(|n| n.p)
    }
    pub fn at_ammo(&self) -> bool {
        let a = &self.actors[0];
        a.hp > 0
            && self.events.nodes.iter().any(|n| {
                let d = a.pos - n.p;
                n.kind < 2
                    && (n.reset < 100.) == self.fighting(0)
                    && d.x.abs() <= 40.
                    && (-70.0..=80.).contains(&d.y)
            })
    }
    pub fn take_supplies(&mut self, entry: bool) {
        self.collect(entry, false)
    }
    pub fn collect(&mut self, entry: bool, use_ammo: bool) {
        for k in 0..self.events.nodes.len() {
            let n = &self.events.nodes[k];
            if n.left > 0. || (n.reset > 100.) != entry {
                continue;
            }
            let (p, kind) = (n.p, n.kind);
            for i in 0..if entry { 1 } else { self.actors.len() } {
                if !entry && !self.fighting(i) {
                    continue;
                }
                let a = &mut self.actors[i];
                let delta = a.pos - p;
                if a.hp <= 0 || delta.x.abs() > 40. || !(-70.0..=80.).contains(&delta.y) {
                    continue;
                }
                if kind >= 2 {
                    let max = self.stats[i].max;
                    if a.hp >= max && !entry {
                        continue;
                    }
                    a.hp = (a.hp + if kind == 3 { max } else { max / 2 }).min(max);
                    if entry {
                        self.entry.healed = true;
                    }
                } else {
                    if i == 0 && !use_ammo {
                        continue;
                    }
                    if i != 0
                        && [a.primary, a.secondary]
                            .iter()
                            .all(|&k| a.mags[k].rounds > 0 || a.mags[k].spare > 0)
                    {
                        continue;
                    }
                    let mut added = false;
                    for slot in [a.primary, a.secondary] {
                        let limit = a.reserves[slot];
                        let m = &mut a.mags[slot];
                        if m.spare < limit {
                            m.spare = (m.spare
                                + if kind == 1 { limit } else { (limit / 2).max(1) })
                            .min(limit);
                            added = true;
                        }
                    }
                    if !added {
                        continue;
                    }
                }
                if kind >= 2 {
                    self.events.nodes[k].left = self.events.nodes[k].reset;
                }
                self.events
                    .burst(a.pos + Vec2::Y * 40., if kind >= 2 { 2012 } else { 2027 });
                if i == 0 {
                    self.events.sounds.pickup(kind >= 2);
                }
                if kind >= 2 {
                    break;
                }
            }
        }
    }
    pub fn announce(&mut self, i: usize, id: usize) {
        let Some(&(friend, enemy, voice)) = id.checked_sub(32).and_then(|k| CALLS.get(k)) else {
            return;
        };
        let ally = self.side_of(i) == self.side_of(0);
        let p = self.actors[i].center();
        let near = (p - self.camera).abs().cmple(Vec2::new(570., 350.)).all();
        let speaker = if ally {
            i
        } else {
            (1..self.actors.len())
                .find(|&j| self.side_of(j) == self.side_of(0) && self.actors[j].hp > 0)
                .unwrap_or(0)
        };
        let e = &mut self.events;
        e.log(i, i, self.stats[i].reward);
        if i == 0 || e.line.is_empty() || e.age > 1.4 {
            e.speaker = speaker;
            e.line = if ally { friend } else { enemy };
            e.age = 0.;
            e.voice = if voice == 0 { 0 } else { voice + (!ally) as u8 };
            if e.voice != 0 {
                e.sounds.radio(e.voice, i == 0);
            }
        }
        e.burst(self.actors[i].pos + Vec2::Y * 100., 2042);
        if matches!(id, 34 | 35) {
            for (j, s) in self.stats.iter().enumerate() {
                if s.team == self.stats[i].team && self.actors[j].hp > 0 {
                    e.burst(
                        self.actors[j].pos + Vec2::Y * 40.,
                        if id == 34 { 2040 } else { 2037 },
                    );
                }
            }
        }
        match id {
            32 | 42 => {
                e.burst(p, 2059);
                if near {
                    e.shake = if id == 32 { 5. } else { 8. } / 30.;
                }
            }
            41 => {
                e.burst(p, 2037);
            }
            36 => e.burst(p, 2048),
            40 => e.gas = 8.,
            _ => (),
        }
        e.sounds.skill(id, p, i == 0);
    }
}

#[derive(Component)]
pub struct EventSprite(usize);
#[derive(Component)]
pub struct Caption(usize);
pub fn setup(mut c: Commands, assets: Res<AssetServer>) {
    for i in 0..650 {
        c.spawn((EventSprite(i), Sprite::default(), Visibility::Hidden));
    }
    for i in 0..60 {
        c.spawn((
            Caption(i),
            Text2d::new(""),
            TextColor(Color::WHITE),
            TextFont {
                font: assets.load("book.ttf"),
                font_size: 14.,
                ..default()
            },
            Visibility::Hidden,
        ));
    }
}
struct Draw<'a> {
    assets: &'a AssetServer,
    art: Vec<(Sprite, Transform)>,
    text: Vec<(String, f32, Color, Vec3)>,
}
impl Draw<'_> {
    fn pic(&mut self, name: String, p: Vec2, z: f32, w: f32, h: f32, c: Color) {
        self.art.push((
            Sprite {
                image: self.assets.load(name),
                custom_size: Some(Vec2::new(w, h)),
                color: c,
                ..default()
            },
            Transform::from_translation(p.extend(z)),
        ));
    }
    fn fx(&mut self, id: usize, f: usize, p: Vec2, z: f32, w: f32, h: f32, c: Color) {
        self.pic(format!("fx/{id}_{f}.png"), p, z, w, h, c);
    }
    fn bar(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, c: Color) {
        self.art.push((
            Sprite::from_color(c, Vec2::new(w, h)),
            Transform::from_xyz(x, y, z),
        ));
    }
    fn label(&mut self, x: f32, y: f32, size: f32, c: Color, s: impl Into<String>) {
        let s = s.into();
        self.text.push((
            s.clone(),
            size,
            Color::BLACK.with_alpha(c.alpha()),
            Vec3::new(x + 1., y - 1., 17.),
        ));
        self.text.push((s, size, c, Vec3::new(x, y, 17.2)));
    }
    fn aim_hud(&mut self, g: &Match, cam: Vec2) {
        use play::Hit;
        let a = &g.actors[0];
        if g.paused || a.hp <= 0 {
            return;
        }
        let slot = a.firing_slot();
        let kind = ARMS[slot].kind;
        let eye = a.shoulder();
        let p = g.events.pointer.unwrap_or(eye + a.aim * 220. - cam);
        let dist = (p + cam - eye).length();
        let (l, r) = a.spread();
        let gap = if kind == "Melee" {
            6.
        } else {
            (dist * l.max(r).tan()).clamp(4., 95.)
        };
        if a.skin == 0 && g.stats[0].skill == 2 && kind != "Melee" {
            let mut reach = Arena::new(a.map).trace(eye, a.aim, 1500.);
            for (i, b) in g.actors.iter().enumerate().skip(1) {
                if b.hp > 0 && g.enemy(0, i) && !g.stats[i].hidden {
                    if let Some((t, _)) = play::hit_zone(eye, a.aim, b, reach) {
                        reach = t
                    }
                }
            }
            let tip = eye + a.aim * reach - cam;
            let len = (reach - 38.).max(0.);
            let mid = tip - a.aim * len * 0.5;
            self.bar(
                mid.x,
                mid.y,
                8.,
                len,
                3.,
                view::rgb(0xff1919).with_alpha(0.19),
            );
            self.art.last_mut().unwrap().1.rotation = Quat::from_rotation_z(a.aim.to_angle());
            for (size, col) in [
                (8., view::rgb(0xff1111).with_alpha(0.42)),
                (4., view::rgb(0xff1818)),
                (1.8, Color::WHITE),
            ] {
                self.bar(tip.x, tip.y, 8.1, size, size, col);
            }
        }
        let white = Color::WHITE;
        let (count, len, rot) = match kind {
            "Sniper" => (4, 13., 0.),
            "Shotgun" => (8, 5., 0.),
            "Melee" => (4, 5., 0.7854),
            "Explosive" => (3, 9., 1.57),
            "Machine Gun" => (4, 10., 0.),
            "Pistol" | "Magnum" => (4, 5., 0.),
            _ => (4, 7., 0.),
        };
        self.bar(p.x, p.y, 19., 4., 4., Color::BLACK);
        self.bar(p.x, p.y, 19.1, 2., 2., white);
        for i in 0..count {
            let angle = rot + i as f32 * std::f32::consts::TAU / count as f32;
            let q = p + Vec2::from_angle(angle) * (gap + len * 0.5);
            for (z, w, h, col) in [
                (19., len + 2., 3.4, Color::BLACK.with_alpha(0.82)),
                (19.1, len, 1.5, white),
            ] {
                self.bar(q.x, q.y, z, w, h, col);
                self.art.last_mut().unwrap().1.rotation = Quat::from_rotation_z(angle);
            }
        }
        if let Some((q, part, crit, dmg, t)) = g.events.hit {
            let color = if part == Hit::Head {
                view::rgb(0xff5042)
            } else if crit {
                view::rgb(0xffcd3a)
            } else {
                white
            };
            if t < 0.19 {
                for i in 0..4 {
                    let angle = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
                    let at = p + Vec2::from_angle(angle) * (10. + t * 30.);
                    self.bar(at.x, at.y, 19.3, 7., 2., color.with_alpha(1. - t / 0.19));
                    self.art.last_mut().unwrap().1.rotation = Quat::from_rotation_z(angle);
                }
            }
            let label = match part {
                Hit::Head => "HEADSHOT",
                _ if crit => "CRITICAL",
                Hit::Leg => "LEG",
                Hit::Arm => "ARM",
                Hit::Abdomen => "ABDOMEN",
                _ => "",
            };
            let q = q - cam + Vec2::Y * (56. + t * 47.);
            self.label(
                q.x,
                q.y,
                if part == Hit::Head { 17. } else { 12. },
                color.with_alpha((1. - t / 0.58).min(0.98)),
                format!("{label}  {dmg}"),
            );
        }
    }
    fn radar(&mut self, g: &Match, terrain: Handle<Image>) {
        let center = Vec2::new(440., 229.);
        let origin = g.actors[0].pos;
        let arena = Arena::new(g.cfg.map);
        let full = g.full_radar(0);
        let jam = g.jammed(0);
        let edge = if jam {
            0xff9052
        } else if full {
            0x82ffad
        } else {
            0xcbcbcb
        };
        self.bar(
            center.x,
            center.y,
            15.6,
            164.,
            124.,
            view::rgb(edge).with_alpha(0.42),
        );
        self.bar(
            center.x,
            center.y,
            15.7,
            160.,
            120.,
            view::rgb(0x0d1822).with_alpha(0.84),
        );
        // Radar.as follows the player's feet at 1:10. Clip geometry at map boundaries.
        let focus = origin * Vec2::new(1., -1.);
        let extent = Vec2::new(800., 600.);
        let min = (focus - extent).max(Vec2::ZERO);
        let max = (focus + extent).min(arena.size);
        if max.cmpgt(min).all() {
            let offset = ((min + max) * 0.5 - focus) * Vec2::new(0.1, -0.1);
            self.art.push((
                Sprite {
                    image: terrain,
                    rect: Some(Rect::from_corners(min / 5., max / 5.)),
                    custom_size: Some((max - min) * 0.1),
                    color: Color::WHITE.with_alpha(if jam { 0.16 } else { 0.55 }),
                    ..default()
                },
                Transform::from_translation((center + offset).extend(15.8)),
            ));
        }
        if jam {
            self.label(
                center.x,
                center.y,
                13.,
                view::rgb(edge),
                format!("JAMMED   {:.1}s", g.jam_until[g.side_of(0)] - g.time),
            );
            return;
        }
        if full {
            self.label(
                center.x,
                157.,
                12.,
                view::rgb(edge),
                format!("FULL RADAR   {:.1}s", g.scan_until[g.side_of(0)] - g.time),
            );
        }
        let mut mark = |frame: usize, p: Vec2, z: f32, alpha: f32| {
            let size = if frame == 0 { 1.15 } else { 0.9 };
            let margin = if matches!(frame, 4 | 5) { 20. } else { 9. };
            let v = (p - origin) * 0.1;
            let ratio = (v.x.abs() / (80. - margin)).max(v.y.abs() / 51.).max(1.);
            let at = center + v / ratio;
            self.fx(
                1927,
                frame,
                at,
                z,
                40. * size,
                18. * size,
                Color::WHITE.with_alpha(alpha),
            );
        };
        if g.cfg.mode == 4 {
            for (k, p) in g.zones.iter().enumerate() {
                mark((g.control[k] + 7) as usize, *p, 16., 1.);
            }
        } else if g.cfg.mode == 3 {
            for k in 0..2 {
                if g.flag[1 - k].is_none() {
                    mark(7 + k, g.bases[k], 16., 1.);
                }
            }
        }
        for field in &g.effects {
            if field.id == 33 {
                mark(
                    if g.side_of(field.owner) == g.side_of(0) {
                        4
                    } else {
                        5
                    },
                    field.pos,
                    16.1,
                    1.,
                );
            }
        }
        for (j, a) in g.actors.iter().enumerate().skip(1) {
            if g.side_of(0) == g.side_of(j) {
                mark(if a.hp > 0 { 1 } else { 2 }, a.pos, 16.2, 1.);
            } else if let Some(p) = nav::ping(g, 0, j) {
                let alpha = if full {
                    1.
                } else {
                    g.contacts[j].map_or(0., |c| ((c.until - g.time) / 1.6).clamp(0.35, 1.))
                };
                mark(3, p, 16.3, alpha);
            }
        }
        if g.actors[0].hp > 0 {
            mark(0, origin, 16.5, 1.);
        }
    }
    fn hud(&mut self, g: &Match, r: &Rules) {
        let a = &g.actors[0];
        let s = &g.stats[0];
        let white = Color::WHITE;
        let gold = view::rgb(view::GOLD);
        let now = if s.shield { a.secondary } else { a.slot };
        let next = if now == a.primary {
            a.secondary
        } else {
            a.primary
        };
        let mag = a.mags[now];
        let belt = a.skin == 3 && s.skill == 3 && ARMS[now].kind == "Machine Gun";
        let cap = r.guns[now].cap as usize;
        let icon = [0, 1, 3, 2][a.skin];
        self.fx(1541, 0, Vec2::ZERO, 15.1, 1060., 596., white);
        self.fx(682, icon, Vec2::new(-494., -272.), 16., 44., 44., white);
        self.label(-469., -240., 14., white, rig::CLASSES[a.skin].0);
        self.label(-422., -267., 21., white, format!("{} HP", a.hp));
        self.label(-422., -286., 11., white, format!("{} KILLS", s.kills));
        self.label(
            452.,
            -239.,
            if r.guns[now].name.len() > 12 {
                11.
            } else {
                14.
            },
            white,
            &r.guns[now].name,
        );
        self.pic(
            format!("ui/icon{}.png", now),
            Vec2::new(456., -274.),
            16.,
            127.,
            37.,
            white,
        );
        self.pic(
            format!("ui/icon{next}.png"),
            Vec2::new(340., -286.),
            16.,
            82.,
            24.,
            white.with_alpha(0.75),
        );
        if belt {
            self.label(
                332.,
                -265.,
                16.,
                gold,
                format!("BELT   {}", mag.rounds + mag.spare),
            );
        } else if !matches!(ARMS[now].kind, "Melee" | "Shield") {
            self.label(373., -264., 17., white, format!("{}", mag.spare));
            let (w, h, spacing): (f32, f32, f32) = match ARMS[now].kind {
                "Sniper" => (17., 5., 3.),
                "Shotgun" => (5., 8., 2.),
                "Magnum" => (3., 7., 3.),
                "Pistol" => (2., 6., 2.),
                "Explosive" => (7., 12., 3.),
                "Machine Gun" => (2., 5., 2.),
                _ => (2., 10., 2.),
            };
            let cols = if cap > 40 { cap.div_ceil(2) } else { cap };
            let stride = (w + spacing as f32).min(214. / cols as f32);
            for j in 0..cap {
                self.bar(
                    348. - (j % cols) as f32 * stride,
                    -264. + (j / cols) as f32 * (h + 2.),
                    16.,
                    w.min(stride * 0.76),
                    h,
                    white.with_alpha(if j < mag.rounds as usize { 1. } else { 0.27 }),
                );
            }
            if a.reload > 0. {
                self.label(318., -240., 13., gold, "RELOADING");
            }
        }
        for (x, f) in [
            (-490., TRAITS[a.skin][s.skill]),
            (465., REWARDS[a.skin][s.reward].1),
        ] {
            if f != 0 {
                self.pic(
                    format!("ui/s759_{f}.png"),
                    Vec2::new(x, -203.),
                    16.,
                    103.,
                    48.,
                    if x > 0. && s.ready { gold } else { white },
                );
            }
        }
        if s.reward != 0 {
            self.label(
                510.,
                -210.,
                12.,
                white,
                format!("{}/{}", s.streak, needed(a.skin, s)),
            );
            let name = REWARDS[a.skin][s.reward].0;
            if s.ready {
                self.fx(
                    1395,
                    (g.time * 30.) as usize % 16,
                    Vec2::new(465., -159.),
                    16.,
                    31.,
                    40.,
                    white,
                );
                self.label(
                    393.,
                    -164.,
                    13.,
                    gold,
                    format!("{name} ready\nPress Ctrl to use!"),
                );
            } else if s.active > 0. {
                self.label(453., -164., 13., white, format!("{name}  {:.1}s", s.active));
            }
        }
        let team = s.team;
        let other = (0..if g.cfg.mode >= 2 { 2 } else { g.actors.len() })
            .filter(|&i| i != team)
            .max_by_key(|&i| g.score[i])
            .unwrap_or(1);
        self.label(-430., 284., 13., white, MODES[g.cfg.mode]);
        for (j, side) in [team, other].into_iter().enumerate() {
            let y = 267. - j as f32 * 14.;
            let col = view::rgb(if g.cfg.mode >= 2 {
                COLORS[g.cfg.dyes[side]]
            } else if j == 0 {
                view::GOLD
            } else {
                0xff5749
            });
            self.bar(-435., y, 15.2, 128., 13., Color::BLACK.with_alpha(0.72));
            self.bar(-435., y, 15.3, 125., 10., col.with_alpha(0.28));
            let w = 125. * (g.score[side] as f32 / g.cfg.goal.max(1) as f32).min(1.);
            if w > 0. {
                self.bar(-497.5 + w / 2., y, 15.4, w, 10., col);
            }
            self.label(
                -514.,
                y,
                13.,
                white,
                format!("{}{}", if j == 0 { "> " } else { "" }, g.score[side]),
            );
        }
        self.fx(
            1477,
            0,
            Vec2::new(0., -290.),
            15.3,
            396.,
            16.,
            white.with_alpha(0.6),
        );
        let progress = (g.score[team] as f32 / g.cfg.goal.max(1) as f32).min(1.) * 390.;
        if progress > 0. {
            self.bar(-195. + progress / 2., -292., 15.5, progress, 5., gold);
        }
        self.label(
            0.,
            -287.,
            11.,
            white,
            format!("GOAL  {} / {}", g.score[team], g.cfg.goal),
        );
        if g.winner.is_some() {
            let left = (1. - g.ending / 5.).clamp(0., 1.);
            self.bar(0., -205., 40., 518., 4., Color::BLACK);
            self.bar(-259. + 259. * left, -205., 41., 518. * left, 3., gold);
            if g.ending > 4.45 {
                self.bar(
                    0.,
                    0.,
                    43.,
                    2400.,
                    1350.,
                    Color::BLACK.with_alpha(((g.ending - 4.45) / 0.55).min(1.)),
                );
            }
        }
        if g.cfg.mode >= 3 {
            let dom = g.cfg.mode == 4;
            for k in 0..if dom { 3 } else { 2 } {
                let x = if dom {
                    186. + k as f32 * 66.
                } else {
                    237. + k as f32 * 76.
                };
                let owner = if dom { g.control[k] } else { k as i8 };
                let amount = if dom {
                    g.progress[k].abs()
                } else {
                    g.progress[1 - k]
                };
                let attacker = if owner < 0 {
                    (g.progress[k] < 0.) as usize
                } else {
                    1 - owner as usize
                };
                let color = |t: usize| view::rgb(COLORS[g.cfg.dyes[t]]);
                let base = if owner < 0 {
                    white
                } else {
                    color(owner as usize)
                };
                self.pic(
                    if dom {
                        "ui/obj1240.png"
                    } else {
                        "ui/obj1221.png"
                    }
                    .into(),
                    Vec2::new(x, 259.),
                    16.,
                    31.,
                    31.,
                    base,
                );
                if dom {
                    self.label(x, 282., 12., base, ["A", "B", "C"][k]);
                }
                self.bar(x, 236., 16., 60., 7., Color::BLACK.with_alpha(0.8));
                if owner >= 0 {
                    self.bar(x, 236., 16.1, 56., 4., base.with_alpha(0.55));
                }
                if amount > 0. {
                    self.bar(
                        x - 28. + 28. * amount,
                        236.,
                        16.2,
                        56. * amount,
                        4.,
                        color(attacker),
                    );
                }
            }
        }
        if a.hp <= 0 {
            self.bar(0., 114., 16., 174., 6., Color::BLACK);
            let w = 170. * (1. - s.dead / 2.4).clamp(0., 1.);
            self.bar(-85. + w / 2., 114., 16.1, w, 4., gold);
        } else if s.reward != 0 {
            let frac = if s.ready {
                1.
            } else {
                s.streak as f32 / needed(a.skin, s).max(1) as f32
            };
            self.bar(467., -224., 16., 83., 5., Color::BLACK.with_alpha(0.7));
            self.bar(427. + 40. * frac, -224., 16.1, 80. * frac, 3., gold);
        }
        let e = &g.events;
        let name = |i: usize| {
            if i == 0 {
                "YOU".to_string()
            } else {
                format!("CPU {i:02}")
            }
        };
        for (row, &(i, j, k, life)) in e.feed.iter().enumerate() {
            let msg = if k == usize::MAX {
                format!("{} fell", name(i))
            } else if i == j {
                format!(
                    "{} used killstreak {}",
                    name(i),
                    REWARDS[g.actors[i].skin][k].0
                )
            } else {
                format!("{}  [{}]  {}", name(i), r.guns[k].name, name(j))
            };
            let col = if i == 0 {
                gold
            } else {
                view::rgb(COLORS[g.actors[i].dye])
            };
            if i == 0 || j == 0 {
                let w = 148. * (life / 3.).clamp(0., 1.);
                self.bar(
                    -476. + w / 2.,
                    222. - 16. * row as f32,
                    15.8,
                    w,
                    1.5,
                    if i == 0 && k != usize::MAX {
                        gold
                    } else {
                        view::rgb(0xff5749)
                    },
                );
            }
            self.label(
                -402.,
                230. - 16. * row as f32,
                11.,
                col.with_alpha((life * 3.).min(1.)),
                msg,
            );
        }
        if !e.line.is_empty() && e.age < 4.57 {
            let offsets = [
                -108.6, -104.4, -97.45, -87.7, -75.1, -59.8, -41.65, -20.7, 3., 2.1, 1.35, 0.75,
                0.35, 0.1, 0., 0.15, 0.55, 1.25, 2.25, 3.5, 5., -14.95, -33., -49.15, -63.45,
                -75.8, -86.25, -94.8, -101.45, -106.2, -109.05, -110.,
            ];
            let idx = if e.age < 4. {
                ((e.age * 30.) as usize).min(14)
            } else {
                15 + ((e.age - 4.) * 30.) as usize
            };
            let y = 230. - offsets[idx.min(31)];
            let skin = g.actors[e.speaker].skin;
            self.fx(1488, 15, Vec2::new(0., y), 16., 315., 110., white);
            self.fx(
                666,
                skin * 50,
                Vec2::new(-123., y + 16.),
                16.4,
                111.,
                92.5,
                white,
            );
            self.label(
                32.,
                y + 20.,
                13.,
                gold,
                if e.speaker == 0 {
                    format!("YOU  /  {}", rig::CLASSES[skin].0)
                } else {
                    format!("CPU {:02}  /  {}", e.speaker, rig::CLASSES[skin].0)
                },
            );
            let mut line = e.line.to_string();
            if line.len() > 24 {
                if let Some(p) = line[..24].rfind(' ') {
                    line.replace_range(p..=p, "\n");
                }
            }
            self.label(32., y - 6., 12., white, line);
        }
    }
}

// Rasterize the actual collision mask once per arena, not every frame.
fn radar_image(arena: Arena) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let w = (arena.size.x / 5.).ceil() as u32;
    let h = (arena.size.y / 5.).ceil() as u32;
    let mut img = Image::new_fill(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[255, 255, 255, 0],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    for y in 0..h {
        for x in 0..w {
            let p = Vec2::new((x * 5 + 2) as f32, -((y * 5 + 2) as f32));
            if arena.solid(p) {
                img.data[((y * w + x) * 4 + 3) as usize] = 255;
            }
        }
    }
    img
}
pub fn draw(
    mut images: ResMut<Assets<Image>>,
    mut radar: Local<Option<(usize, Handle<Image>)>>,
    game: Res<Match>,
    h: Res<menu::Hub>,
    r: Res<Rules>,
    assets: Res<AssetServer>,
    mut sprites: Query<(&EventSprite, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut labels: Query<
        (
            &Caption,
            &mut Text2d,
            &mut TextFont,
            &mut TextColor,
            &mut Transform,
            &mut Visibility,
        ),
        Without<EventSprite>,
    >,
) {
    let active = h.page == 100;
    let g = &*game;
    let mut d = Draw {
        assets: &assets,
        art: Vec::with_capacity(220),
        text: Vec::with_capacity(36),
    };
    if active {
        d.hud(g, &r);
        if g.at_ammo() && !g.paused {
            d.label(0., -178., 14., view::rgb(0xffd569), "[E]   AMMO");
        }
        let arena = Arena::new(g.cfg.map);
        if radar.as_ref().is_none_or(|(id, _)| *id != arena.id) {
            *radar = Some((arena.id, images.add(radar_image(arena))));
        }
        if h.radar && !g.paused {
            d.radar(g, radar.as_ref().unwrap().1.clone());
        }
        let cam = g.camera - g.events.kick() - Vec2::Y * motion::shake(g.cfg.map, g.time);
        let white = Color::WHITE;
        d.aim_hud(g, cam);
        let t = g.time + if g.time == 0. { g.entry.clock } else { 0. };
        if g.cfg.map <= 1 {
            let frame = (t * 30.) as usize;
            for (id, idx, cols, w, h, x, y, z) in [
                (
                    1258,
                    (frame % 306 / 2).min(43),
                    6,
                    552.,
                    906.,
                    1031.,
                    120.,
                    -11.8,
                ),
                (1252, frame % 76 / 2, 7, 312., 99., 1158., -663.6, -11.7),
                (1285, frame % 76 / 2, 7, 312., 182., 1158., -678.6, 3.4),
            ] {
                let size = Vec2::new(w, h);
                let origin = Vec2::new((idx % cols) as f32, (idx / cols) as f32) * size;
                let width = if id == 1258 { w } else { w * 0.9674 };
                d.pic(
                    format!("world/anim{id}.png"),
                    Vec2::new(x + width * 0.5, y - h * 0.5) - cam,
                    z,
                    width,
                    h,
                    white,
                );
                d.art.last_mut().unwrap().0.rect = Some(Rect::from_corners(origin, origin + size));
            }
        }
        for n in &g.events.nodes {
            if n.reset > 100. && g.fighting(0) {
                continue;
            }
            let p = n.p - cam;
            d.fx(
                1280,
                if n.kind >= 2 { 2 } else { 3 },
                p + Vec2::Y * 11.,
                -4.,
                98.,
                54.,
                white.with_alpha(if n.left > 0. { 0.5 } else { 1. }),
            );
            d.art.last_mut().unwrap().1.rotation = Quat::from_rotation_z(n.angle);
            if n.left <= 0. {
                d.fx(
                    1221,
                    n.kind,
                    p + Vec2::Y * (30. + (t * 2.618).sin() * 4.),
                    -2.,
                    70.,
                    70.,
                    white,
                );
            }
        }
        for m in &g.rockets {
            let p = m.p - cam;
            if !p.abs().cmple(Vec2::new(580., 350.)).all() {
                continue;
            }
            if m.bounce {
                d.pic("fx/r1912_0.png".into(), p, 5., 15., 17., white);
            } else {
                d.pic(
                    format!("world/f1907_{}.png", (t * 30.) as usize % 20),
                    p - m.v.normalize_or_zero() * 10.,
                    5.,
                    15.,
                    28.,
                    white,
                );
                d.art.last_mut().unwrap().1.rotation =
                    Quat::from_rotation_z(m.v.to_angle() - std::f32::consts::FRAC_PI_2);
                d.bar(p.x, p.y, 5.2, 12., 5., view::rgb(0xffe994));
                d.art.last_mut().unwrap().1.rotation = Quat::from_rotation_z(m.v.to_angle());
            }
        }
        let mut smoke_budget = if h.quality { 220 } else { 90 };
        for &(pos, id, age) in g.events.bursts.iter().rev() {
            if !(pos - cam).abs().cmple(Vec2::new(650., 425.)).all() {
                continue;
            }
            if id == 1901 {
                if smoke_budget == 0 {
                    continue;
                }
                smoke_budget -= 1;
                let w = 20. + age * 25.;
                d.fx(
                    1901,
                    ((age * 30.) as usize).min(35),
                    pos - cam + Vec2::Y * age * 16.,
                    3.7,
                    w,
                    w,
                    white.with_alpha((1. - age / 1.2) * 0.72),
                );
                continue;
            }
            let (w, hh) = match id {
                2042 => (20., 44.),
                2059 => (126., 126.),
                2048 => (163., 226.),
                2012 | 2040 => (56., 86.),
                2027 => (81., 86.),
                2003 => (147., 132.),
                _ => (101., 102.),
            };
            d.fx(
                id,
                (age * 30.) as usize,
                pos - cam,
                5.,
                w,
                hh,
                if id == 2037 {
                    view::rgb(0x88eaff).with_alpha(0.7)
                } else {
                    white
                },
            );
        }
        for (i, a) in g.actors.iter().enumerate() {
            if !(a.pos - cam).abs().cmple(Vec2::new(630., 410.)).all()
                || a.hp <= 0
                || g.stats[i].hidden
            {
                continue;
            }
            if a.chute || a.folding > 0. {
                let frame = if a.chute {
                    0
                } else {
                    1 + ((0.2 - a.folding) * 30.) as usize
                };
                let roll = 0.085 * (t * 3. + i as f32 * 1.63).sin() - a.v.x * 0.00065;
                let joint = a.shoulder() - cam;
                let p = joint + Vec2::from_angle(roll).rotate(Vec2::new(-15., 64.));
                d.pic("world/anim2063.png".into(), p, -1., 200., 160., white);
                let (s, tr) = d.art.last_mut().unwrap();
                let min = Vec2::new(frame.min(6) as f32 * 200., 0.);
                s.rect = Some(Rect::from_corners(min, min + Vec2::new(200., 160.)));
                tr.rotation = Quat::from_rotation_z(roll);
            }
            if g.stats[i].burning > 0. {
                for n in 0..5 {
                    let frame = (t * 30. + n as f32 * 5.6) % 28.;
                    d.pic(
                        format!("world/f1907_{}.png", frame as usize),
                        a.pos - cam
                            + Vec2::new((frame + n as f32 * 5.).sin() * 8., frame * 1.9 + 12.),
                        4.,
                        28.,
                        32.,
                        white.with_alpha(1. - frame / 36.),
                    );
                }
            }
            if g.stats[i].rapid > 0. {
                for k in 0..3 {
                    let f = (t * 30. + k as f32 * 3.).rem_euclid(10.);
                    d.fx(
                        2040,
                        f as usize,
                        a.center() - cam + Vec2::new((k as f32 - 1.) * 14., f * 2. - 8.),
                        4.,
                        17.,
                        26.,
                        white,
                    );
                }
            }
            if g.stats[i].mirror > 0. {
                d.fx(
                    2061,
                    (t * 30.) as usize % 2,
                    a.center() - cam,
                    4.,
                    81.,
                    81.,
                    view::rgb(0x99ffff).with_alpha(0.32 + 0.08 * (t * 10.).sin()),
                );
            }
        }
        for f in &g.effects {
            let p = f.pos - cam;
            match f.id {
                33 => {
                    d.fx(
                        1417,
                        0,
                        p + Vec2::Y * (t * 6.).sin() * 6.,
                        4.,
                        277.,
                        102.,
                        white,
                    );
                    d.art.last_mut().unwrap().0.flip_x = g.actors[f.owner].face() < 0.;
                }
                36 => {
                    if f.life > 0.67 {
                        d.fx(
                            2048,
                            ((1. - f.life) * 30.) as usize,
                            p,
                            4.,
                            163.,
                            226.,
                            white,
                        );
                    }
                }
                43 => {
                    for k in 0..7 {
                        d.fx(
                            1901,
                            (k * 4 + (t * 30.) as usize % 4) % 36,
                            p + Vec2::Y * 9. * k as f32,
                            3.9,
                            27.,
                            32.,
                            white,
                        );
                    }
                    d.bar(p.x, p.y, 4., 7., 24., view::rgb(0x3d4147));
                    d.bar(p.x, p.y - 9., 4.1, 7., 5., view::rgb(0xf85a24));
                    d.pic(
                        "world/f1907_0.png".into(),
                        p + Vec2::Y * 17.,
                        4.1,
                        15.,
                        24.,
                        white,
                    );
                }
                44 => d.fx(
                    2078,
                    3 + ((0.48 - f.life) * 30.).clamp(0., 14.) as usize,
                    p,
                    4.,
                    40.,
                    71.,
                    white,
                ),
                39 => {
                    let allied = g.stats[f.owner].team == g.stats[0].team;
                    if allied || p.distance(g.actors[0].pos - cam) < 200. {
                        d.pic(
                            "ui/s759_39.png".into(),
                            p + Vec2::Y * (39. + 2. * (t * 4.).sin()),
                            5.,
                            51.,
                            24.,
                            view::rgb(if allied { 0x95ff88 } else { 0xff6547 }),
                        );
                    }
                    d.fx(
                        2078,
                        if g.stats[f.owner].team == g.stats[0].team {
                            2
                        } else {
                            1
                        },
                        p + Vec2::Y * 12.,
                        3.,
                        40.,
                        71.,
                        white,
                    );
                }
                42 => {
                    for j in 0..10 {
                        let age = (t * 30. + j as f32).rem_euclid(10.);
                        d.fx(
                            2055,
                            age as usize,
                            p + Vec2::new((j as f32 * 41.).sin() * 17., age * 5. - 19.),
                            4.,
                            29.,
                            52.,
                            white,
                        );
                    }
                }
                _ => (),
            }
        }
        let gas = g.events.gas;
        if gas > 0. {
            let alpha =
                (gas.min(8. - gas) * 1.2).clamp(0., if g.stats[0].gas > 0. { 0.86 } else { 0.45 });
            d.bar(
                0.,
                0.,
                6.,
                1080.,
                610.,
                view::rgb(0xabb688).with_alpha(alpha * 0.52),
            );
            for i in 0..38 {
                let j = i as f32;
                d.fx(
                    1901,
                    ((t * 30.) as usize + i * 13) % 36,
                    Vec2::new(
                        (j * 274. + t * 50.) % 1400. - 700.,
                        (j * 379.) % 800. - 400.,
                    ),
                    6.1,
                    455.,
                    460.,
                    view::rgb(0xd6dbb9).with_alpha(alpha * 0.62),
                );
            }
        }
    }
    for (n, mut s, mut tr, mut vis) in &mut sprites {
        if let Some((pic, at)) = d.art.get(n.0) {
            *s = pic.clone();
            *tr = *at;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (n, mut txt, mut font, mut col, mut tr, mut vis) in &mut labels {
        if let Some((str, size, color, p)) = d.text.get(n.0) {
            if &txt.0 != str {
                txt.0 = str.clone();
            }
            if font.font_size != *size {
                font.font_size = *size;
            }
            col.0 = *color;
            tr.translation = *p;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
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
    fn supplies_every_map_and_cooldown() {
        let r = rules();
        for map in 0..14 {
            let mut g = Match::new(&r, Config { map, ..default() });
            if g.deploying() {
                g.deploy(deploy::END);
            }
            for health in [false, true] {
                let k = g
                    .events
                    .nodes
                    .iter()
                    .position(|n| n.reset < 100. && (n.kind >= 2) == health)
                    .unwrap();
                let n = &g.events.nodes[k];
                let p = n.p;
                let reset = n.reset;
                let a = &mut g.actors[0];
                a.pos = p;
                a.hp = 1;
                let slots = [a.primary, a.secondary];
                for j in slots {
                    a.mags[j].spare = 0;
                }
                g.take_supplies(false);
                if !health {
                    assert_eq!(g.actors[0].mags[slots[0]].spare, 0);
                    assert!(g.at_ammo());
                    g.collect(false, true);
                }
                assert_eq!(
                    g.events.nodes[k].left,
                    if health { reset } else { 0. },
                    "map {map}, node {k}"
                );
                let a = &g.actors[0];
                if health {
                    assert_eq!(a.hp, 1 + g.stats[0].max / 2);
                } else {
                    for j in slots {
                        assert_eq!(a.mags[j].spare, a.reserves[j] / 2);
                    }
                }
                g.events.tick(reset - 0.1);
                g.take_supplies(false);
                assert!(g.events.nodes[k].left < 0.11);
                g.events.tick(0.2);
                assert_eq!(g.events.nodes[k].left, 0.);
            }
        }
    }
    #[test]
    fn all_streak_calls() {
        let r = rules();
        let mut voices = std::collections::HashSet::new();
        for skin in 0..4 {
            for reward in 1..=4 {
                for i in [0, 4] {
                    let mut g = Match::new(
                        &r,
                        Config {
                            skin,
                            reward,
                            ..default()
                        },
                    );
                    g.actors[i].skin = skin;
                    g.stats[i].reward = reward;
                    g.stats[i].ready = true;
                    g.activate(i);
                    assert!(!g.events.line.is_empty());
                    assert!(g.events.bursts.iter().any(|x| x.1 == 2042));
                    assert_eq!(
                        g.events.voice == 0,
                        matches!(REWARDS[skin][reward].1, 32 | 36 | 39)
                    );
                    if g.events.voice != 0 {
                        voices.insert(g.events.voice);
                    }
                }
            }
        }
        assert_eq!(voices.len(), 16);
    }
}
