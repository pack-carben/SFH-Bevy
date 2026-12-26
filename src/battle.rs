use super::*;
pub const MAX_PLAYERS: usize = 128;
pub const MODES: [&str; 5] = [
    "Deathmatch",
    "Juggernaut",
    "Team Deathmatch",
    "Capture the Flag",
    "Domination",
];
pub const SKILLS: [[&str; 5]; 4] = [
    [
        "None",
        "Focus Mastery",
        "Vital Sight",
        "Shadow Blend",
        "Blur",
    ],
    [
        "None",
        "Combat Mastery",
        "Regenerative Tissue",
        "Charismatic",
        "Self Revive",
    ],
    [
        "None",
        "Armor Mastery",
        "Adrenaline",
        "Full Protection",
        "Iron Will",
    ],
    [
        "None",
        "Ammo Mastery",
        "Flame Resistance",
        "Ammo Feed",
        "Martyrdom",
    ],
];
pub const MAPS: [&str; 14] = [
    "Foundry",
    "Foundry (Night)",
    "Speeding Train",
    "Dormant Train",
    "Hijack",
    "Hijack (Dawn)",
    "Village",
    "Village (Night)",
    "Caverns",
    "Caverns (Dusk)",
    "Facility",
    "Dropship",
    "The Nuke",
    "The Nuke (Dawn)",
];
pub const GOALS: [&[u8]; 5] = [
    &[5, 10, 15, 25, 50],
    &[5, 10, 25, 50, 100],
    &[10, 15, 25, 50, 100],
    &[3, 5, 7, 15],
    &[50, 75, 100, 150, 200],
];
pub struct Stage {
    pub mode: usize,
    pub goal: u8,
    pub map: usize,
    pub title: &'static str,
    pub desc: &'static str,
    pub pre: &'static [u8],
    pub post: &'static [u8],
    pub allies: usize,
    pub enemies: usize,
}
include!("stages.rs");
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub mode: usize,
    pub map: usize,
    pub goal: u8,
    pub difficulty: usize,
    pub count: usize,
    pub allies: usize,
    pub side: usize,
    pub dyes: [usize; 2],
    pub custom_colors: bool,
    pub outfit: usize,
    pub bots: [usize; MAX_PLAYERS],
    pub limit: usize,
    pub reward: usize,
    pub class: usize,
    pub skin: usize,
    pub slot: usize,
    pub primary: usize,
    pub secondary: usize,
    pub skill: usize,
    pub skills: bool,
    pub streaks: bool,
    pub modifier: usize,
    pub stage: Option<usize>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            mode: 2,
            map: 2,
            goal: 10,
            difficulty: 1,
            count: 6,
            allies: 2,
            side: 0,
            dyes: [1, 2],
            custom_colors: false,
            outfit: 0,
            bots: std::array::from_fn(|i| (i + 2) % 4),
            limit: MAX_PLAYERS,
            reward: 1,
            class: 0,
            skin: 3,
            slot: 8,
            primary: 8,
            secondary: 0,
            skill: 1,
            skills: true,
            streaks: true,
            modifier: 0,
            stage: None,
        }
    }
}
impl Config {
    pub fn flank(&self, t: usize) -> usize {
        if self.map == 10 && self.stage.is_none() && self.mode >= 2 {
            1 - t
        } else {
            t
        }
    }
    pub fn team(&self, i: usize) -> usize {
        if self.mode < 2 {
            i
        } else if i <= self.allies {
            self.side
        } else {
            1 - self.side
        }
    }
    pub fn role(&self, i: usize) -> usize {
        if self.class != 0 {
            self.class - 1
        } else if i == 0 {
            self.skin
        } else if self.bots[i] < 4 {
            self.bots[i]
        } else {
            (i + self.map) % 4
        }
    }
    pub fn normalize(&mut self) {
        let cl = self.role(0);
        if ARMS[self.primary].class != cl {
            self.primary = weapons(cl)[0];
            self.slot = self.primary;
        }
        if self.slot != self.secondary && self.slot != self.primary {
            self.slot = self.primary;
        }
    }
    pub fn dye(&self, i: usize) -> usize {
        if self.mode >= 2 {
            self.dyes[self.team(i)]
        } else if i == 0 {
            self.outfit
        } else {
            i % 5
        }
    }
    pub fn mission(mut self, n: usize) -> Self {
        let s = &STAGES[n];
        self.mode = s.mode;
        self.map = s.map;
        self.goal = s.goal;
        self.stage = Some(n);
        self.side = 0;
        self.bots = [4; MAX_PLAYERS];
        self.class = 0;
        self.modifier = 0;
        self.skills = n != 0;
        self.streaks = true;
        self.allies = s.allies.min(4);
        self.count = (1 + self.allies + s.enemies.max(1)).min(12);
        if n == 0 {
            self.skin = 1;
            self.slot = 3;
            self.allies = 0;
            self.count = 4;
        }
        self
    }
}
#[derive(Clone)]
pub struct Status {
    pub team: usize,
    pub skill: usize,
    pub max: i32,
    pub dead: f32,
    pub cd: f32,
    pub safe: f32,
    pub since_hit: f32,
    pub regen: f32,
    pub streak: u8,
    pub surge: f32,
    pub ready: bool,
    pub rapid: f32,
    pub vest: i32,

    pub gas: f32,
    pub mirror: f32,
    pub active: f32,
    pub reward: usize,
    pub shield: bool,
    pub hidden: bool,
    pub fade: f32,
    pub stealth_time: f32,
    pub reveal: f32,
    pub grenade: f32,
    pub burning: f32,
    pub kills: u8,
}
impl Status {
    fn new(team: usize, skill: usize, max: i32) -> Self {
        Self {
            team,
            skill,
            max,
            dead: 0.,
            burning: 0.,
            cd: 0.,
            safe: 0.,
            since_hit: 0.,
            regen: 0.,
            streak: 0,
            surge: 0.,
            ready: false,
            rapid: 0.,
            vest: 0,

            gas: 0.,
            mirror: 0.,
            active: 0.,
            reward: 0,
            shield: false,
            hidden: false,
            fade: 0.,
            stealth_time: 0.,
            reveal: 0.,
            grenade: 0.,
            kills: 0,
        }
    }
}
#[derive(Resource)]
pub struct Match {
    pub events: events::Events,
    pub actors: Vec<Soldier>,
    pub graph: nav::Graph,
    pub danger: Vec<(usize, Vec2, f32)>,
    pub brains: Vec<nav::Brain>,
    pub scan_until: [f32; MAX_PLAYERS],
    pub jam_until: [f32; MAX_PLAYERS],
    pub contacts: Vec<Option<nav::Contact>>,
    pub stats: Vec<Status>,
    pub cfg: Config,
    pub score: [u8; MAX_PLAYERS],
    pub time: f32,
    pub arrival: f32,
    pub entry: deploy::Entry,
    pub hits: [f32; 8],
    pub blood_flip: u32,
    last_spawn: [usize; MAX_PLAYERS],
    pub paused: bool,
    pub winner: Option<usize>,
    pub ending: f32,
    pub deaths: [u16; MAX_PLAYERS],
    pub personal: [i32; MAX_PLAYERS],
    pub captors: [Option<usize>; 3],
    pub rockets: Vec<projectile::Rocket>,
    pub jug: usize,
    pub flag: [Option<usize>; 2],
    pub control: [i8; 3],
    pub progress: [f32; 3],
    pub stealing: [Option<usize>; 2],
    pub effects: Vec<Field>,
    pub tick: f32,
    pub seed: u32,
    pub fx_seed: u32,
    pub spawns: u32,
    pub corpses: Vec<doll::Doll>,
    pub fx: Vec<doll::DropFx>,
    pub camera: Vec2,
    pub bases: [Vec2; 2],
    pub zones: [Vec2; 3],
    pub blood: u8,
}
impl Match {
    pub fn new(r: &Rules, mut cfg: Config) -> Self {
        cfg.normalize();
        let mut g = Self {
            actors: vec![],
            events: events::Events::new(cfg.map),
            graph: nav::Graph::load(cfg.map),
            danger: vec![],
            scan_until: [0.; MAX_PLAYERS],
            jam_until: [0.; MAX_PLAYERS],
            contacts: vec![None; cfg.count],
            brains: (0..cfg.count).map(|_| nav::Brain::default()).collect(),
            stats: vec![],
            cfg,
            score: [0; MAX_PLAYERS],
            time: 0.,
            entry: default(),
            hits: [0.; 8],
            blood_flip: 0,
            last_spawn: [usize::MAX; MAX_PLAYERS],
            arrival: if cfg.stage.is_none() && cfg.mode >= 2 && cfg.map == 10 {
                0.
            } else {
                deploy::END
            },
            paused: false,
            winner: None,
            ending: 0.,
            deaths: [0; MAX_PLAYERS],
            personal: [0; MAX_PLAYERS],
            captors: [None; 3],
            rockets: vec![],
            jug: 1,
            flag: [None, None],
            control: [-1; 3],
            progress: [0.; 3],
            stealing: [None; 2],
            effects: vec![],
            tick: 0.,
            seed: if !cfg!(test) {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos()
            } else {
                71823
            },
            fx_seed: 39184,
            spawns: 0,
            corpses: vec![],
            fx: vec![],
            camera: Vec2::ZERO,
            blood: 2,
            bases: std::array::from_fn(|n| Arena::new(cfg.map).node(3, cfg.flank(n))),
            zones: std::array::from_fn(|n| Arena::new(cfg.map).node(4, n)),
        };
        for i in 0..cfg.count {
            let t = cfg.team(i);
            let mut a = Soldier::new(i > 0, r);
            let skin = cfg.role(i);
            a.choose(skin, r);
            a.map = cfg.map;
            let list = weapons(skin);
            a.primary = if i == 0 {
                cfg.primary
            } else {
                list[(i * 7 + cfg.map) % list.len()]
            };
            a.secondary = if i == 0 {
                cfg.secondary
            } else {
                weapons(9)[i % 18]
            };
            a.slot = if i == 0 { cfg.slot } else { a.primary };
            let skill = if !cfg.skills {
                0
            } else if i == 0 {
                cfg.skill
            } else {
                1 + i % 4
            };
            g.stats.push(Status::new(t, skill, a.hp));
            g.actors.push(a);
            g.spawn(i, r);
        }
        g.camera = Arena::new(cfg.map).camera(g.actors[0].center());
        if g.deploying() {
            g.deploy(0.);
        }
        g
    }
    pub fn spawn(&mut self, i: usize, r: &Rules) {
        self.brains[i] = nav::Brain::default();
        self.contacts[i] = None;
        let a = &mut self.actors[i];
        let s = &mut self.stats[i];
        let t = s.team;
        let skin = a.skin;
        let (slot, pri, sec) = (a.slot, a.primary, a.secondary);
        *a = Soldier::new(i != 0, r);
        a.choose(skin, r);
        a.map = self.cfg.map;
        a.dye = self.cfg.dye(i);
        a.primary = pri;
        a.secondary = sec;
        a.slot = if self.cfg.modifier == 4 {
            weapons(skin)[self.spawns as usize % 12]
        } else {
            slot
        };
        let arena = Arena::new(a.map);
        let kind = if self.cfg.mode < 2 {
            0
        } else {
            self.cfg.flank(t) as u8 + 1
        };
        let count = arena.spawn_count(kind);
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let prev = self.last_spawn[i];
        let avoid = prev < count && count > 1;
        let mut n = (self.seed >> 8) as usize % (count - avoid as usize);
        if avoid && n >= prev {
            n += 1;
        }
        self.last_spawn[i] = n;
        self.brains[i].seed_motion(self.seed);
        if i == 0 {
            self.blood_flip = self.seed >> 24;
            self.hits = [0.; 8];
        }
        a.pos = arena.node(kind, n);
        if a.map == 11 {
            // Distribute each side across independent approach lanes and stagger rows.
            let rank = if kind == 0 {
                i / 2
            } else if i <= self.cfg.allies {
                i
            } else {
                i - self.cfg.allies - 1
            };
            let side = if kind == 1 || kind == 0 && i % 2 == 0 {
                -1.
            } else {
                1.
            };
            let col = (rank
                + if self.spawns < self.cfg.count as u32 {
                    0
                } else {
                    n * 3
                })
                % 4;
            a.pos = Vec2::new(
                1440. + side * (154. + col as f32 * 154.),
                -((185. + (rank / 4) as f32 * 110. + (rank % 4) as f32 * 28.).min(920.)),
            );
            // The player never receives AI steering. Start inside the hull's footprint.
            if i == 0 {
                a.pos.x = 1440.
                    + side
                        * (if self.spawns == 0 {
                            154.
                        } else {
                            80. + n as f32 * 20.
                        });
            }
            a.landing_x = 1440. + side * (46. + (rank % 4) as f32 * 45.);
            a.chute = true;
            a.ground = false;
        }
        self.spawns += 1;
        a.aim = if a.pos.x > arena.size.x * 0.5 {
            Vec2::NEG_X
        } else {
            Vec2::X
        };
        if s.skill == 1 {
            if skin == 1 {
                a.hp += 10;
            }
            if skin == 2 {
                a.hp += 20;
            }
        }
        let lvl = level(a.primary, a.secondary);
        a.accuracy = ([80., 70., 55., 60.][skin]
            + [50., 40., 25., 30.][skin] * (lvl - 1) as f32 / 49.)
            * 0.01
            + if s.skill == 1 {
                [0.05, 0.03, 0., 0.][skin]
            } else {
                0.
            };
        for k in [a.primary, a.secondary] {
            a.mags[k] = load_mag(&r.guns[k], skin, lvl, s.skill);
        }
        if ARMS[a.primary].kind == "Shield" {
            a.slot = a.primary;
        }
        if self.cfg.mode == 1 && i == self.jug {
            a.hp *= 3;
        }
        a.reserves = a.mags.iter().map(|m| m.spare).collect();
        let (cd, kills) = (s.cd, s.kills);
        *s = Status::new(t, s.skill, a.hp);
        s.cd = cd;
        s.kills = kills;
        s.shield = ARMS[a.slot].kind == "Shield";
        s.safe = 0.85;
        s.reward = if !self.cfg.streaks {
            0
        } else if i == 0 {
            self.cfg.reward
        } else {
            1 + i % 4
        };
        if matches!(self.cfg.map, 8 | 9 | 10) && matches!(REWARDS[skin][s.reward].1, 33 | 38) {
            s.reward = 0;
        }
    }
    // Juggernaut keeps individual scores but has two temporary radio networks.
    pub fn side_of(&self, i: usize) -> usize {
        if self.cfg.mode == 1 {
            (i == self.jug) as usize
        } else {
            self.stats[i].team
        }
    }
    pub fn jammed(&self, i: usize) -> bool {
        self.time < self.jam_until[self.side_of(i)]
    }
    pub fn full_radar(&self, i: usize) -> bool {
        self.scan_until[self.side_of(i)] > self.time && !self.jammed(i)
    }
    pub fn bar_color(&self, i: usize) -> u32 {
        if self.cfg.mode == 1 {
            if i == self.jug {
                0xcc9900
            } else {
                0x3399cc
            }
        } else {
            COLORS[self.actors[i].dye]
        }
    }
    fn crown(&mut self, i: usize) {
        self.jug = i;
        self.contacts.fill(None);
        for b in &mut self.brains {
            b.reset_intel();
        }
        self.stats[i].max *= 3;
        self.actors[i].hp = self.stats[i].max;
    }
    pub fn enemy(&self, i: usize, j: usize) -> bool {
        i != j
            && self.fighting(i)
            && self.fighting(j)
            && if self.cfg.mode == 1 {
                i == self.jug || j == self.jug
            } else {
                self.stats[i].team != self.stats[j].team
            }
    }
    pub fn point(&mut self, t: usize) {
        if self.winner.is_some() {
            return;
        }
        self.score[t] += 1;
        if self.score[t] >= self.cfg.goal {
            self.events.sounds.result(t == self.stats[0].team);
            self.winner = Some(t)
        }
    }
    pub fn damage(&mut self, i: usize, j: usize, dmg: i32, blast: bool) {
        self.impact(i, j, dmg, blast, false)
    }
    pub fn impact(&mut self, i: usize, j: usize, mut dmg: i32, blast: bool, head: bool) {
        if self.actors[j].hp <= 0 || self.stats[j].safe > 0. || !self.enemy(i, j) {
            return;
        }
        let skin = self.actors[j].skin;
        if !blast && self.stats[j].mirror > 0. {
            if self.stats[i].mirror <= 0. {
                self.impact(j, i, dmg, false, false);
            }
            return;
        }
        let guarding = self.stats[j].shield
            && self.actors[j].crouch
            && !blast
            && self.actors[j]
                .aim
                .dot((self.actors[i].center() - self.actors[j].center()).normalize_or_zero())
                > 0.173648;
        if guarding
            && ARMS[self.actors[i].slot].kind != "Melee"
            && ARMS[self.actors[j].primary].reflect > 0.
            && !self.stats[i].shield
        {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if ((self.seed % 100) as f32) < ARMS[self.actors[j].primary].reflect * 100. {
                self.impact(j, i, dmg, false, false);
                return;
            }
        }
        if self.stats[i].surge > 0. {
            dmg = dmg * 13 / 10;
        }
        if self.cfg.mode == 1 && self.jug == i {
            dmg *= 2;
        }
        let s = &mut self.stats[j];
        if guarding {
            dmg = (dmg as f32 * (1. - ARMS[self.actors[j].primary].reduce)) as i32;
            self.events.sounds.reflect(self.actors[j].center())
        } else if s.shield && s.skill == 3 {
            dmg = (dmg as f32 * 0.85) as i32;
        }
        if s.surge > 0. {
            dmg = dmg * 7 / 10;
        }
        if skin == 3 && s.skill == 2 && blast {
            dmg = dmg * 6 / 10;
        }
        if skin == 2 && s.skill == 4 && s.cd <= 0. {
            dmg = dmg * 3 / 10;
            s.cd = 5.;
        }
        let dir = (self.actors[j].center() - self.actors[i].center())
            .try_normalize()
            .unwrap_or(Vec2::Y);
        let a = &mut self.actors[j];
        if !guarding {
            doll::spray(
                &mut self.fx,
                if head { a.head() } else { a.center() },
                dir,
                self.blood,
                &mut self.fx_seed,
            );
        }
        let block = s.vest.min(dmg.max(1));
        s.vest -= block;
        a.hp = (a.hp - (dmg.max(1) - block)).max(0);
        a.hit = 0.13;
        if j == 0 && dmg > block {
            let sector = ((-dir).to_angle() / std::f32::consts::FRAC_PI_4).round() as i32;
            self.hits[sector.rem_euclid(8) as usize] = 0.55;
        }
        if s.since_hit > 0.45 || a.hp == 0 {
            self.danger.push((s.team, a.pos, self.time));
        }
        s.since_hit = 0.;
        s.hidden = false;
        s.reveal = 2.;
        s.fade = 0.;
        s.stealth_time = 0.;
        if a.hp == 0 && skin == 1 && s.skill == 4 && s.cd <= 0. {
            a.hp = s.max / 2;
            s.cd = 30.;
        }
        if a.hp > 0 {
            if skin == 0 && s.skill == 4 && s.cd <= 0. && a.hp * 10 < s.max * 3 {
                s.safe = 2.;
                s.cd = 30.;
            }
            return;
        }
        if self.winner.is_none() {
            self.events.sounds.death(a.pos, head, i == 0 || j == 0);
            self.deaths[j] += 1;
        }
        let pos = a.pos;
        s.dead = 2.4;
        let bomb = skin == 3 && s.skill == 4 && s.cd <= 0.;
        if bomb {
            s.cd = 30.;
        }
        self.corpses.push(doll::Doll::new(
            &self.actors[j],
            dir,
            self.cfg,
            if blast && ARMS[self.actors[i].slot].kind != "Explosive" {
                66
            } else if ARMS[self.actors[i].slot].kind == "Shield" {
                self.actors[i].secondary
            } else {
                self.actors[i].slot
            },
            head,
            self.blood,
            &mut self.fx_seed,
        ));
        for f in &mut self.flag {
            if *f == Some(j) {
                *f = None;
            }
        }
        if self.winner.is_some() {
            return;
        }
        self.events.log(i, j, self.actors[i].slot);
        let k = &mut self.stats[i];
        k.kills = k.kills.saturating_add(1);
        if k.active <= 0. && !k.ready {
            k.streak = k.streak.saturating_add(1);
        }
        if k.reward != 0 && k.streak >= needed(self.actors[i].skin, k) {
            if i == 0 && !k.ready {
                self.events.sounds.ready();
            }
            k.ready = true;
        }
        let t = k.team;
        if matches!(self.cfg.mode, 0 | 2) || self.cfg.mode == 1 && self.jug == i {
            self.personal[i] += 1;
        }
        match self.cfg.mode {
            0 | 2 => self.point(t),
            1 => {
                if self.jug == i {
                    self.point(t)
                } else if self.jug == j {
                    self.crown(i);
                }
            }
            _ => {}
        }
        if bomb {
            self.blast(j, pos);
        }
    }
    pub fn blast(&mut self, i: usize, pos: Vec2) {
        self.events.burst(pos, 2003);
        self.events.sounds.blast(pos);
        for j in 0..self.actors.len() {
            let d = self.actors[j].pos.distance(pos);
            if d < 140. {
                self.damage(i, j, (110. - d * 0.5) as i32, true);
            }
        }
    }
    pub fn fall_out(&mut self, i: usize) {
        if self.actors[i].hp <= 0 || !self.fighting(i) {
            return;
        }
        let a = &mut self.actors[i];
        self.events.sounds.death(a.pos, false, i == 0);
        a.hp = 0;
        let st = &mut self.stats[i];
        st.dead = 2.4;
        st.ready = false;
        st.streak = 0;
        st.fade = 0.;
        st.hidden = false;
        if self.winner.is_none() {
            self.deaths[i] += 1;
        }
        if matches!(self.cfg.mode, 0 | 2) && self.winner.is_none() {
            self.personal[i] -= 1;
            self.score[st.team] = self.score[st.team].saturating_sub(1);
        }
        for flag in &mut self.flag {
            if *flag == Some(i) {
                *flag = None;
            }
        }
        self.events.log(i, i, usize::MAX);
        let mut body =
            doll::Doll::new(a, Vec2::ZERO, self.cfg, a.slot, false, 0, &mut self.fx_seed);
        if self.cfg.map > 1 {
            body.fall(a.v);
        }
        self.corpses.push(body);
        if self.cfg.mode == 1 && self.jug == i {
            if let Some(j) = (0..self.actors.len())
                .filter(|&j| self.actors[j].hp > 0)
                .max_by_key(|&j| self.stats[j].kills)
            {
                self.crown(j);
            }
        }
    }
    pub fn update(&mut self, r: &Rules, dt: f32) {
        self.time += dt;
        self.events.tick(dt);
        let arena = Arena::new(self.cfg.map);
        for i in 0..self.actors.len() {
            if arena.id == 1 && self.actors[i].hp > 0 {
                let p = self.actors[i].pos;
                let s = &mut self.stats[i];
                s.burning = (s.burning - dt).max(0.);
                // pot_203 switches the wall on frames 32 and 54 of 306.
                if (31..53).contains(&((self.time * 30.) as usize % 306))
                    && (1289.0..1318.).contains(&p.x)
                    && (209.0..720.).contains(&(-p.y + 1.))
                    && s.safe <= 0.
                    && s.burning <= 0.
                {
                    s.burning = 2.;
                    s.since_hit = 0.;
                    let a = &mut self.actors[i];
                    a.hit = 0.13;
                    if i == 0 {
                        self.hits[2] = 0.55;
                    }
                    self.events.sounds.fire(a.pos);
                    let dmg = if a.skin == 3 && s.skill == 2 { 12 } else { 20 };
                    if a.hp <= dmg {
                        self.fall_out(i);
                    } else {
                        a.hp -= dmg;
                    }
                }
            }
            if arena.fatal(self.actors[i].pos) {
                self.fall_out(i);
            }
        }
        self.take_supplies(false);
        self.fly_rockets(dt);
        for v in &mut self.hits {
            *v = (*v - dt).max(0.);
        }
        self.danger.retain(|&(_, _, t)| self.time - t < 6.);
        doll::tick(&mut self.fx, Arena::new(self.cfg.map), dt);
        self.corpses.retain_mut(|d| {
            d.step(dt, self.cfg.map);
            d.age < 5. && d.p[6].x > -180.
        });
        for i in 0..self.actors.len() {
            if !self.fighting(i) {
                continue;
            }
            let candidate = self.actors[i].skin == 0
                && self.stats[i].skill == 3
                && !self.flag.contains(&Some(i))
                && self.actors[i].ground;
            let noticed = candidate
                && !(self.stats[i].hidden && self.actors[i].crouch)
                && self.actors.iter().enumerate().any(|(j, enemy)| {
                    self.enemy(j, i)
                        && enemy.hp > 0
                        && if j == 0 {
                            nav::player_sees(self, self.actors[i].center())
                        } else {
                            nav::sees(enemy, self.actors[i].center(), self.cfg.difficulty)
                        }
                });
            let s = &mut self.stats[i];
            s.cd -= dt;
            s.grenade -= dt;
            s.surge -= dt;
            s.rapid -= dt;

            s.gas -= dt;
            s.mirror -= dt;
            s.active -= dt;
            s.reveal -= dt;
            s.safe -= dt;
            if s.dead > 0. {
                s.dead -= dt;
                if s.dead <= 0. {
                    self.spawn(i, r);
                }
                continue;
            }
            let a = &mut self.actors[i];
            s.since_hit += dt;
            if candidate && s.reveal <= 0. && (a.crouch || !noticed) {
                s.stealth_time += dt;
                if !noticed || s.stealth_time >= 2. {
                    s.fade = (s.fade + dt * 1.5).min(1.);
                } else {
                    s.fade = (s.fade - dt * 3.).max(0.);
                }
            } else {
                s.stealth_time = 0.;
                s.fade = 0.;
            }
            s.hidden = s.fade >= 0.999;
            if a.hp < s.max && (s.rapid > 0. || s.since_hit >= 3. || a.skin == 1 && s.skill == 2) {
                s.regen += dt
                    * s.max as f32
                    * if s.rapid > 0. || a.skin == 2 && s.skill == 2 {
                        0.09
                    } else {
                        0.03
                    };
                let n = s.regen.floor() as i32;
                s.regen -= n as f32;
                a.hp = (a.hp + n).min(s.max);
            }
        }
        if self.winner.is_none() {
            self.objectives(dt);
        }
        self.tick_effects(dt);
    }
    fn objectives(&mut self, dt: f32) {
        if self.cfg.mode == 3 {
            for t in 0..2 {
                let inside = |i: usize, k: usize| {
                    let d = self.actors[i].pos - self.bases[k];
                    d.x.abs() <= 40. && (-25.0..=70.).contains(&d.y)
                };
                if let Some(i) = self.flag[t] {
                    if inside(i, t) {
                        self.events.sounds.capture();
                        self.flag[t] = None;
                        self.personal[i] += 1;
                        self.point(t);
                    }
                    continue;
                }
                let candidate = (0..self.actors.len()).find(|&i| {
                    self.fighting(i)
                        && self.actors[i].hp > 0
                        && self.stats[i].team == t
                        && inside(i, 1 - t)
                });
                if self.stealing[t] != candidate {
                    self.stealing[t] = candidate;
                    self.progress[t] = 0.;
                }
                if let Some(i) = candidate {
                    self.progress[t] += dt / 0.8;
                    if self.progress[t] >= 0.99999 {
                        self.events.sounds.pickup(false);
                        self.flag[t] = Some(i);
                        self.stats[i].hidden = false;
                        self.stats[i].fade = 0.;
                        self.stealing[t] = None;
                        self.progress[t] = 0.;
                        self.actors[i].slot = self.actors[i].secondary;
                        self.actors[i].reload = 0.;
                    }
                }
            }
        }
        if self.cfg.mode == 4 {
            self.tick += dt;
            for k in 0..3 {
                let mut balance = 0i32;
                let mut present = [None; 2];
                for (i, (a, s)) in self.actors.iter().zip(&self.stats).enumerate() {
                    if !self.fighting(i) {
                        continue;
                    }
                    let d = (a.pos - self.zones[k]).abs();
                    if a.hp > 0 && d.x <= 120. && d.y <= 100. {
                        present[s.team].get_or_insert(i);
                        balance += if s.team == 0 { 1 } else { -1 };
                    }
                }
                if balance != 0 {
                    let t = if balance > 0 { 0 } else { 1 };
                    let v = dt * 30. / 55. * balance.abs() as f32;
                    if self.control[k] < 0 {
                        self.progress[k] =
                            (self.progress[k] + v * balance.signum() as f32).clamp(-1., 1.);
                        if self.progress[k].abs() >= 0.99999 {
                            self.captors[k] = present[t as usize];
                            self.events.sounds.capture();
                            self.control[k] = t;
                            self.progress[k] = 0.;
                        }
                    } else if self.control[k] == t {
                        self.progress[k] = (self.progress[k] - v).max(0.);
                    } else {
                        self.progress[k] += v;
                        if self.progress[k] >= 0.99999 {
                            self.captors[k] = present[t as usize];
                            self.events.sounds.capture();
                            self.control[k] = t;
                            self.progress[k] = 0.;
                        }
                    }
                }
                if self.tick >= 1. && self.control[k] >= 0 {
                    if let Some(i) = self.captors[k] {
                        self.personal[i] += 1;
                    }
                    self.point(self.control[k] as usize);
                }
            }
            if self.tick >= 1. {
                self.tick -= 1.;
            }
        }
    }
}
pub const COLORS: [u32; 5] = [0xdfc876, 0x68b7ff, 0xff675f, 0xe1e4e5, 0x968aa2];
pub const NAMES: [&str; 5] = ["GOLD", "BLUE", "RED", "GREY", "BLACK"];
impl Config {
    pub fn column(&self, t: usize) -> Vec<usize> {
        (0..self.count)
            .filter(|&i| {
                if self.mode < 2 {
                    i % 2 == t
                } else {
                    self.team(i) == t
                }
            })
            .collect()
    }
    pub fn set_color(&mut self, t: usize, c: usize) {
        self.custom_colors = true;
        if self.dyes[1 - t] == c {
            self.dyes[1 - t] = self.dyes[t];
        }
        self.dyes[t] = c;
    }
    pub fn add_bot(&mut self, t: usize) -> bool {
        if self.count >= self.limit {
            return false;
        }
        let i = if self.side == t {
            self.allies += 1;
            self.allies
        } else {
            self.count
        };
        self.bots.copy_within(i..self.count, i + 1);
        self.bots[i] = (self.count + self.map) % 4;
        self.count += 1;
        true
    }
    pub fn remove_bot(&mut self, i: usize) {
        if i == 0 || i >= self.count {
            return;
        }
        if i <= self.allies {
            self.allies -= 1;
        }
        self.bots.copy_within(i + 1..self.count, i);
        self.count -= 1;
    }
    pub fn join(&mut self, t: usize) {
        if t != self.side && self.mode >= 2 {
            self.bots[1..self.count].rotate_left(self.allies);
            self.allies = self.count - self.allies - 1;
            self.side = t;
        }
    }
}
pub const TRAITS: [[usize; 5]; 4] = [
    [0, 1, 6, 5, 8],
    [0, 1, 2, 3, 4],
    [0, 1, 12, 13, 14],
    [0, 1, 9, 10, 11],
];
pub const REWARDS: [[(&str, usize, u8); 5]; 4] = [
    [
        ("None", 0, 0),
        ("Surge", 32, 3),
        ("Smoke Bomb", 36, 2),
        ("Full Radar", 37, 3),
        ("Attack Chopper", 33, 5),
    ],
    [
        ("None", 0, 0),
        ("Surge", 32, 3),
        ("Rapid Regen", 34, 4),
        ("Kevlar Vests", 35, 4),
        ("Attack Chopper", 33, 5),
    ],
    [
        ("None", 0, 0),
        ("Surge", 32, 3),
        ("Combustion", 42, 3),
        ("Ricochet", 41, 3),
        ("Air Strike", 38, 4),
    ],
    [
        ("None", 0, 0),
        ("Surge", 32, 3),
        ("Bouncing Betty", 39, 2),
        ("Tear Gas", 40, 3),
        ("Air Strike", 38, 4),
    ],
];
pub fn needed(skin: usize, s: &Status) -> u8 {
    REWARDS[skin][s.reward]
        .2
        .saturating_sub((skin == 1 && s.skill == 3) as u8)
}
pub struct Field {
    pub owner: usize,
    pub id: usize,
    pub pos: Vec2,
    pub life: f32,
    pub wait: f32,
}
impl Match {
    pub fn activate(&mut self, i: usize) {
        let s = &mut self.stats[i];
        if !s.ready || self.actors[i].hp <= 0 {
            return;
        }
        let id = REWARDS[self.actors[i].skin][s.reward].1;
        if matches!(id, 33 | 38) && matches!(self.cfg.map, 8 | 9 | 10) {
            s.ready = false;
            return;
        }
        s.ready = false;
        s.streak = 0;
        let strike_time = 3.7 + ((Arena::new(self.cfg.map).size.x - 160.) / 150.).ceil() * 0.1;
        s.active = match id {
            32 | 41 => 5.,
            34 | 37 | 33 | 42 => 10.,
            40 => 8.,
            38 => strike_time,
            _ => 0.,
        };
        let t = s.team;
        let mut pos = self.actors[i].center();
        match id {
            32 => s.surge = 5.,
            37 => {
                let side = self.side_of(i);
                self.scan_until[side] = self.time + 10.;
            }
            36 => {
                s.safe = 0.8;
                let own = self.side_of(i);
                for j in 0..self.actors.len() {
                    let side = self.side_of(j);
                    if side != own {
                        self.jam_until[side] = self.time + 3.;
                        self.brains[j].reset_intel();
                    }
                }
                for c in &mut self.contacts {
                    if c.is_some_and(|c| c.side != own) {
                        *c = None;
                    }
                }
                self.actors[i].pos = Arena::new(self.cfg.map).node(
                    if self.cfg.mode < 2 {
                        0
                    } else {
                        self.cfg.flank(t) as u8 + 1
                    },
                    (self.time * 10.) as usize + 3,
                );
                self.actors[i].v = Vec2::ZERO;
                self.actors[i].chute = false;
                self.brains[i] = nav::Brain::default();
            }
            34 | 35 | 40 => {
                for j in 0..self.stats.len() {
                    if self.stats[j].team == t {
                        match id {
                            34 => self.stats[j].rapid = 10.,
                            35 => self.stats[j].vest = 40,

                            _ => {}
                        }
                    } else if id == 40 {
                        self.stats[j].gas = 8.;
                    }
                }
            }
            41 => s.mirror = 5.,
            38 => pos = Vec2::new(80., -80.),
            39 => pos.y -= 28.,
            _ => {}
        }
        self.announce(i, id);
        let life = match id {
            36 => 1.,
            39 => 45.,
            38 => strike_time,
            33 | 42 => 10.,
            _ => 0.,
        };
        if life > 0. {
            self.effects.push(Field {
                owner: i,
                id,
                pos,
                life,
                wait: if id == 38 { 1.7 } else { 0.35 },
            });
        }
    }
    fn tick_effects(&mut self, dt: f32) {
        for mut f in std::mem::take(&mut self.effects) {
            f.life -= dt;
            f.wait -= dt;
            let i = f.owner;
            if f.id == 33 || f.id == 42 {
                f.pos = self.actors[i].center() + Vec2::Y * if f.id == 33 { 145. } else { 0. };
                if self.actors[i].hp <= 0 {
                    continue;
                }
            }
            if f.id == 38 {
                if f.wait <= 0. && f.pos.x < Arena::new(self.cfg.map).size.x - 80. {
                    self.effects.push(Field {
                        owner: i,
                        id: 43,
                        pos: f.pos,
                        life: 5.,
                        wait: 0.,
                    });
                    self.events.sounds.missile(f.pos);
                    f.pos.x += 150.;
                    f.wait += 0.1;
                }
            } else if f.id == 43 {
                // Sweep down to the first roof or body, even at low frame rates.
                let dist = 2100. * dt;
                let mut step = Arena::new(self.cfg.map).trace(f.pos, Vec2::NEG_Y, dist);
                for (j, a) in self.actors.iter().enumerate() {
                    if a.hp > 0
                        && self.enemy(i, j)
                        && (a.pos.x - f.pos.x).abs() <= 15.
                        && f.pos.y >= a.pos.y
                    {
                        step = step
                            .min((f.pos.y - a.pos.y - if a.crouch { 43. } else { 65. }).max(0.));
                    }
                }
                f.pos.y -= step;
                if step < dist {
                    self.events.burst(f.pos, 2003);
                    self.events.sounds.blast(f.pos);
                    for d in &mut self.corpses {
                        d.blast(f.pos, 140., 66);
                    }
                    for j in 0..self.actors.len() {
                        let d = self.actors[j].center().distance(f.pos);
                        if d < 140. {
                            self.damage(i, j, (300. * (1. - 0.8 * d / 140.)) as i32, true);
                        }
                    }
                    continue;
                }
            } else if f.id == 44 {
                f.pos.y += (f.life - 0.24) * 1200. * dt;
                if f.life <= 0. {
                    self.blast(i, f.pos + Vec2::Y * 30.);
                    continue;
                }
            } else if f.wait <= 0. {
                let mut targets: Vec<_> = (0..self.actors.len())
                    .filter(|&j| self.enemy(i, j) && self.actors[j].hp > 0 && !self.stats[j].hidden)
                    .map(|j| (j, self.actors[j].center().distance(f.pos)))
                    .collect();
                targets.sort_by_key(|x| x.1 as i32);
                match f.id {
                    33 => {
                        f.wait = 0.24;
                        if let Some(&(j, d)) = targets.first() {
                            if d < 650. {
                                let dir = (self.actors[j].center() - f.pos).normalize_or_zero();
                                if Arena::new(self.cfg.map).trace(f.pos, dir, d) >= d {
                                    self.events.sounds.heli_gun(f.pos);
                                    self.damage(i, j, 14, false);
                                }
                            }
                        }
                    }
                    39 => {
                        if targets
                            .iter()
                            .any(|&(j, d)| d < 60. && !self.actors[j].crouch)
                        {
                            f.id = 44;
                            f.life = 0.48;
                            self.events.sounds.mine(f.pos);
                        }
                    }
                    42 => {
                        f.wait = 0.25;
                        if f.pos.distance(self.camera) < 560. && (f.life * 4.) as i32 % 2 == 0 {
                            self.events.sounds.fire(f.pos);
                        }
                        for (j, d) in targets {
                            if d < 110. {
                                self.damage(i, j, 12, true);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if f.life > 0. {
                self.effects.push(f)
            }
        }
    }
}
