use super::*;
const DT: f32 = 1. / 60.;
#[derive(Clone, Copy, Debug)]
struct Edge {
    to: usize,
    kind: u8,
    frames: u16,
}
#[derive(Default)]
pub struct Graph {
    p: Vec<Vec2>,
    edges: Vec<Vec<Edge>>,
}
fn steer(a: &Soldier, x: f32) -> f32 {
    let dx = x - a.pos.x;
    let speed = (dx.abs() * 2220.).sqrt().min(dx.abs() * 22.).min(285.);
    dx.signum() * speed / 285.
}
fn crawl(a: &Soldier, axis: f32) -> bool {
    if !matches!(a.map, 4..=7) || !a.ground {
        return false;
    }
    let arena = Arena::new(a.map);
    arena.low_passage(a.pos) || arena.low_passage(a.pos + Vec2::X * axis.signum() * 9.)
}
fn drive(a: &mut Soldier, r: &Rules, x: f32, kind: u8, t: u16) {
    let axis = if kind == 2 && t < 10 { 0. } else { steer(a, x) };
    if kind == 3 {
        let jump = a.ground
            && if x > 1000. {
                a.pos.x <= 1586.
            } else {
                a.pos.x >= 668.
            };
        a.walk(r, DT, axis, jump, false);
        return;
    }
    a.walk(
        r,
        DT,
        axis,
        kind != 0 && t == 0,
        kind == 0 && crawl(a, axis),
    );
}
impl Graph {
    pub fn landing(&self, p: Vec2) -> Vec2 {
        self.p[self.nearest(p)]
    }
    fn nearest(&self, p: Vec2) -> usize {
        self.p
            .iter()
            .enumerate()
            .min_by_key(|(_, q)| {
                let d = **q - p;
                (d.x * d.x + 2. * d.y * d.y) as i32
            })
            .unwrap()
            .0
    }
}
#[cfg(test)]
#[test]
#[ignore = "regenerate assets/world/*.nav after movement or collision changes"]
fn bake_navigation() {
    std::thread::scope(|scope| {
        for map in [0, 2, 3, 4, 6, 8, 10, 11, 12] {
            if std::env::var_os("SFH_GEAR").is_some() && map != 4 {
                continue;
            }
            if std::env::var_os("SFH_CHANGED").is_some() && !matches!(map, 2 | 3 | 6 | 12) {
                continue;
            }
            scope.spawn(move || {
                use std::fmt::Write;
                let r = Rules::parse(
                    include_str!("../assets/weapons.csv"),
                    include_str!("../assets/movement.txt"),
                );
                let arena = Arena::new(map);
                let mut g = Graph::default();
                for x in (16..arena.size.x as i32 - 15).step_by(24) {
                    for y in 66..arena.size.y as i32 - 1 {
                        let p = Vec2::new(x as f32, -y as f32);
                        if [-6., 0., 6.].into_iter().any(|dx| {
                            let q = p + Vec2::X * dx;
                            arena.solid(q - Vec2::Y) && !arena.solid(q)
                        }) && arena.clear(p, arena.low_passage(p))
                        {
                            g.p.push(p);
                        }
                    }
                }
                let mut data = String::new();
                let mut a = Soldier::new(true, &r);
                a.map = map;
                let mut count = 0;
                for (i, &p) in g.p.iter().enumerate() {
                    write!(data, "{} {}", p.x, p.y).unwrap();
                    let mut edges = vec![];
                    if matches!(map, 2 | 3)
                        && ((p.x == 616. && p.y == -1659.) || (p.x == 1600. && p.y == -1663.))
                    {
                        let x = if p.x < 1000. { 904. } else { 1288. };
                        a.reset_launch(p);
                        let mut launched = false;
                        for t in 0..100 {
                            drive(&mut a, &r, x, 3, t);
                            launched |= !a.ground;
                            if launched && a.ground {
                                let to = g.nearest(a.pos);
                                println!("running jump {p:?} -> {:?}", a.pos);
                                if (a.pos.x - x).abs() < 32. && (a.pos.y + 1636.).abs() < 10. {
                                    write!(data, " {to} 3 {}", t + 1).unwrap();
                                    edges.push(to);
                                }
                                break;
                            }
                        }
                    }
                    for kind in 0..=2 {
                        if kind > 0 && !arena.clear(p, false) {
                            break;
                        }
                        let range: i32 = match kind {
                            0 => 1,
                            1 => 12,
                            _ => 17,
                        };
                        for step in -range..=range {
                            if step == 0
                                || kind > 0
                                    && step % 2 != 0
                                    && kind == 2
                                    && step.abs() != 1
                                    && step.abs() != 17
                            {
                                continue;
                            }
                            let x = p.x + step as f32 * 24.;
                            if x < 0. || x >= arena.size.x {
                                continue;
                            }
                            if kind > 0
                                && !g.p.iter().any(|q| {
                                    (q.x - x).abs() < 1.
                                        && q.y <= p.y + if arena.geyser(p) { 370. } else { 180. }
                                })
                            {
                                continue;
                            }
                            a.reset_launch(p);
                            let mut landed = false;
                            for t in 0..if arena.geyser(p) { 180 } else { 150 } {
                                drive(&mut a, &r, x, kind, t);
                                if a.ground && (kind == 0 || t > 1) {
                                    if kind > 0 || (a.pos.x - x).abs() <= 3. || t >= 24 {
                                        let to = g.nearest(a.pos);
                                        let q = g.p[to];
                                        if to != i
                                            && (q.y - a.pos.y).abs() < 12.
                                            && (q.x - a.pos.x).abs() <= 12.
                                            && (kind == 0 || (q.x - x).abs() < 1.)
                                            && !edges.contains(&to)
                                        {
                                            write!(data, " {to} {kind} {}", t + 1).unwrap();
                                            edges.push(to);
                                            count += 1;
                                        }
                                        landed = true;
                                    }
                                }
                                if landed {
                                    break;
                                }
                            }
                        }
                    }
                    data.push('\n');
                }
                println!("arena {}: {} nodes {} edges", arena.id, g.p.len(), count);
                std::fs::write(format!("assets/world/{}.nav", arena.id), data).unwrap();
            });
        }
    });
}
impl Graph {
    pub fn load(map: usize) -> Self {
        let id = Arena::new(map).id;
        let src = [
            include_str!("../assets/world/1.nav"),
            include_str!("../assets/world/2.nav"),
            include_str!("../assets/world/3.nav"),
            include_str!("../assets/world/4.nav"),
            include_str!("../assets/world/5.nav"),
            include_str!("../assets/world/6.nav"),
            include_str!("../assets/world/7.nav"),
            include_str!("../assets/world/8.nav"),
            include_str!("../assets/world/9.nav"),
        ][id - 1];
        let mut g = Self::default();
        for line in src.lines() {
            let a: Vec<i32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            g.p.push(Vec2::new(a[0] as f32, a[1] as f32));
            g.edges.push(
                a[2..]
                    .chunks_exact(3)
                    .map(|e| Edge {
                        to: e[0] as usize,
                        kind: e[1] as u8,
                        frames: e[2] as u16,
                    })
                    .collect(),
            );
        }
        let arena = Arena::new(map);
        let unsafe_node: Vec<_> =
            g.p.iter()
                .map(|&p| {
                    arena.fatal(p)
                        || [5., 25., 55., 90., 125., 180., 220., 300., 375.]
                            .iter()
                            .any(|&offset| {
                                let q = p + Vec2::Y * offset;
                                arena.fatal(q) && !arena.solid(q)
                            })
                })
                .collect();
        for edges in &mut g.edges {
            edges.retain(|e| !unsafe_node[e.to]);
        }
        g
    }
    // Search directed edges in units of simulation ticks. Penalize risky jumps and failed approaches.
    fn plan(&self, start: usize, goal: usize, avoid: Option<(usize, usize)>) -> Vec<(usize, Edge)> {
        use std::{cmp::Reverse, collections::BinaryHeap};
        let mut open = BinaryHeap::new();
        let mut cost = vec![u32::MAX; self.p.len()];
        let mut prev = vec![None; self.p.len()];
        let h = |i: usize| (self.p[i].distance(self.p[goal]) / 11.) as u32;
        let mut best = start;
        cost[start] = 0;
        open.push(Reverse((h(start), 0, start)));
        while let Some(Reverse((_, d, i))) = open.pop() {
            if d != cost[i] {
                continue;
            }
            if self.p[i].distance_squared(self.p[goal])
                < self.p[best].distance_squared(self.p[goal])
            {
                best = i;
            }
            if i == goal {
                break;
            }
            for &e in &self.edges[i] {
                let c =
                    d + if e.kind == 0 {
                        6
                    } else {
                        e.frames as u32 + if e.kind == 3 { 0 } else { 18 * e.kind as u32 }
                    } + if avoid == Some((i, e.to)) { 500 } else { 0 };
                if c < cost[e.to] {
                    cost[e.to] = c;
                    prev[e.to] = Some((i, e));
                    open.push(Reverse((c + h(e.to), c, e.to)));
                }
            }
        }
        let mut path = vec![];
        while let Some((i, e)) = prev[best] {
            path.push((i, e));
            best = i;
        }
        path
    }
}
#[derive(Default)]
pub struct Brain {
    lane: Option<Vec2>,
    commit: f32,
    rethink: f32,
    path: Vec<(usize, Edge)>,
    flight: Option<(usize, Edge, u16)>,
    avoid: Option<(usize, usize)>,
    goal: Vec2,
    refresh: f32,
    stalled: f32,
    acc: f32,
    target: Option<usize>,
    scan: f32,
    fallback: bool,
    air_sidearm: bool,
    tracking: f32,
    memory: f32,
    last: Vec2,
    blind: u8,
    patrol: Option<Vec2>,
    travel: f32,
    turn: u32,
    sneak: bool,
    flanker: bool,
    jitter: u32,
    aim_x: f32,
    probe_cd: u8,
    settle: f32,
}
impl Brain {
    pub fn reset_intel(&mut self) {
        self.target = None;
        self.tracking = 0.;
        self.memory = 0.;
        self.blind = 0;
        self.path.clear();
        self.refresh = 0.;
        self.lane = None;
        self.rethink = 0.;
        self.scan = 0.;
    }
    pub fn seed_motion(&mut self, seed: u32) {
        self.jitter = seed;
        self.flanker = (seed >> 12) % 10 == 0;
    }
    pub fn fired(&mut self) {
        if self.target.is_none() {
            self.blind = self.blind.saturating_sub(1);
        }
    }
    fn tick(&mut self, graph: &Graph, r: &Rules, a: &mut Soldier, goal: Vec2) {
        self.refresh -= DT;
        if let Some((from, e, t)) = self.flight {
            drive(a, r, self.aim_x, e.kind, t);
            if a.ground || t > 160 {
                self.flight = None;
                self.settle = if a.ground {
                    0.045 + (self.jitter % 57) as f32 * 0.001
                } else {
                    0.
                };
                if graph.p[e.to].distance(a.pos) > 27. {
                    self.avoid = Some((from, e.to));
                }
                self.refresh = 0.;
            } else {
                self.flight = Some((from, e, t + 1));
            }
            return;
        }
        if a.ground && self.refresh <= 0. {
            if self.path.is_empty() || self.goal.distance(goal) > 48. || self.stalled > 0.28 {
                self.goal = goal;
                self.path =
                    graph.plan(graph.nearest(a.pos), graph.nearest(goal), self.avoid.take());
                self.stalled = 0.;
            }
            self.refresh = 0.24;
        }
        self.settle -= DT;
        self.probe_cd = self.probe_cd.saturating_sub(1);
        let mut x = goal.x;
        if let Some(&(from, e)) = self.path.last() {
            let launch = graph.p[from];
            if e.kind == 3 {
                let dest = graph.p[e.to];
                if a.ground && (a.pos.x - launch.x).abs() < 65. && (a.pos.y - launch.y).abs() < 20.
                {
                    drive(a, r, dest.x, 3, 0);
                    if !a.ground {
                        self.path.clear();
                        self.flight = Some((from, e, 1));
                        self.aim_x = dest.x;
                    }
                    return;
                }
                x = launch.x;
            } else if e.kind > 0 {
                x = launch.x;
                let dx = (a.pos.x - x).abs();
                let dy = (a.pos.y - launch.y).abs();
                if a.ground && dy < 13. && self.settle <= 0. {
                    let dest = graph.p[e.to];
                    let close = dx < 2.8 && a.v.x.abs() < 60.;
                    if dx < 14. + (self.jitter % 14) as f32 && (close || self.probe_cd == 0) {
                        // Try a running jump with the actual current velocity. Use the same
                        // collision solver for prediction and execution, including ledge catches.
                        self.probe_cd = 4;
                        let offset = (self.jitter % 19) as f32 - 9.;
                        let mut selected = None;
                        // Use the moving approach whenever the full trajectory lands.
                        // Reserve the delayed horizontal input for overhead obstructions.
                        let candidates = if e.kind == 2 && a.v.x.abs() > 60. {
                            [(1, dest.x + offset), (2, dest.x)]
                        } else {
                            [(e.kind, dest.x + offset), (e.kind, dest.x)]
                        };
                        for (kind, aim) in candidates {
                            let mut sim = a.clone();
                            for frame in 0..=e.frames + 25 {
                                drive(&mut sim, r, aim, kind, frame);
                                if sim.ground {
                                    if (sim.pos.x - dest.x).abs() < 13.
                                        && (sim.pos.y - dest.y).abs() < 10.
                                    {
                                        selected = Some((aim, kind));
                                    }
                                    break;
                                }
                            }
                            if selected.is_some() || (!close && e.kind != 2) {
                                break;
                            }
                        }
                        if selected.is_some() || close {
                            self.jitter =
                                self.jitter.wrapping_mul(1664525).wrapping_add(1013904223);
                            let (aim, kind) = selected.unwrap_or((dest.x, e.kind));
                            self.aim_x = aim;
                            let e = Edge { kind, ..e };
                            self.path.clear();
                            self.flight = Some((from, e, 1));
                            drive(a, r, self.aim_x, e.kind, 0);
                            return;
                        }
                    }
                }
            } else {
                let next = graph.p[e.to];
                x = next.x;
                if (a.pos.x - x).abs() < 7. && (a.pos.y - next.y).abs() < 22. {
                    self.path.pop();
                    if self.path.is_empty() {
                        self.refresh = 0.;
                    }
                } else {
                    let mut last = next;
                    for &(_, link) in self.path.iter().rev().skip(1).take(4) {
                        let q = graph.p[link.to];
                        if link.kind != 0 || (q.x - last.x) * (last.x - launch.x) <= 0. {
                            break;
                        }
                        x = q.x;
                        last = q;
                    }
                }
            }
        }
        let old = a.pos;
        let axis = steer(a, x);
        let low = crawl(a, axis);
        let stuck = self.stalled > 0.27 && goal.distance(a.pos) > 32. && a.ground && !low;
        if stuck {
            if self.lane.is_none() {
                self.patrol = None;
                self.travel = 0.;
            }
            self.avoid = self.path.last().map(|(f, e)| (*f, e.to));
            self.path.clear();
            self.refresh = 0.;
            self.stalled = 0.;
        }
        a.walk(r, DT, axis, stuck, low || self.sneak && !stuck);
        if old.distance(a.pos) < 0.4 && goal.distance(a.pos) > 30. {
            self.stalled += DT;
        } else {
            self.stalled = 0.;
        }
    }
}
// Compare complete routes via different elevation bands, including the cost of leaving the lane.
fn choose_lane(g: &Match, i: usize, goal: Vec2) -> Option<Vec2> {
    let graph = &g.graph;
    let pos = g.actors[i].pos;
    let team = g.stats[i].team;
    let span = goal.x - pos.x;
    if span.abs() < if g.cfg.mode >= 2 { 340. } else { 570. } || g.flag.contains(&Some(i)) {
        return None;
    }
    let center =
        if matches!(g.cfg.map, 2 | 3) && pos.x.min(goal.x) < 1050. && pos.x.max(goal.x) > 1200. {
            1096.
        } else {
            if matches!(g.cfg.map, 6..=9) && pos.x.min(goal.x) < 1300. && pos.x.max(goal.x) > 1470.
            {
                1390.
            } else {
                (pos.x + goal.x) * 0.5
            }
        };
    let start = graph.nearest(pos);
    let end = graph.nearest(goal);
    let mut gates: Vec<_> = graph
        .p
        .iter()
        .enumerate()
        .filter(|(k, p)| (p.x - center).abs() < 108. && graph.edges[*k].len() > 1)
        .map(|(k, _)| k)
        .collect();
    gates.sort_by_key(|&k| (graph.p[k].x - center).abs() as i32);
    let mut bands: Vec<usize> = vec![];
    for gate in gates {
        if bands
            .iter()
            .all(|&k| (graph.p[k].y - graph.p[gate].y).abs() > 115.)
        {
            bands.push(gate);
        }
    }
    bands.sort_by_key(|&k| graph.p[k].y as i32);
    let mut best = f32::MAX;
    let mut chosen = None;
    let rank = g.stats[..i].iter().filter(|s| s.team == team).count();
    let count = bands.len();
    for (band, gate) in bands.into_iter().enumerate() {
        let a = graph.plan(start, gate, None);
        let b = graph.plan(gate, end, None);
        if a.first().map(|e| e.1.to) != Some(gate) || b.first().map(|e| e.1.to) != Some(end) {
            continue;
        }
        let p = graph.p[gate];
        let traffic = g
            .brains
            .iter()
            .enumerate()
            .filter(|(j, b)| {
                *j != i
                    && g.stats[*j].team == team
                    && g.actors[*j].hp > 0
                    && b.lane
                        .is_some_and(|q| (p.y - q.y).abs() < 110. && (p.x - q.x).abs() < 460.)
            })
            .count();
        // Spread the first wave over the low, middle and highest traversable bands.
        let preference = if count >= 3 {
            [0, (count - 1) / 2, count - 1][rank % 3]
        } else {
            rank % count
        };
        let mut cost = traffic as f32 * 870.
            + if g.cfg.mode >= 2 && preference != band {
                520.
            } else {
                0.
            };
        for (_, e) in a.iter().chain(&b) {
            cost += if e.kind == 0 {
                6.
            } else {
                e.frames as f32 + 7. * e.kind as f32
            };
        }
        for &(t, q, at) in &g.danger {
            if team == t && a.iter().any(|(_, e)| graph.p[e.to].distance(q) < 148.) {
                cost += (6. - (g.time - at)).max(0.) * 20.;
            }
        }
        if cost < best {
            best = cost;
            chosen = Some(p);
        }
    }
    chosen
}
pub fn sight(slot: usize, difficulty: usize) -> f32 {
    match difficulty {
        0 => 240.,
        1 => 300.,
        2 => 360.,
        _ if matches!(ARMS[slot].kind, "Melee" | "Shield") => ARMS[slot].tactics().2,
        _ => 530. + (530. * OPTICS[slot].vision).min(490.),
    }
}
fn directional_sight(slot: usize, difficulty: usize, dot: f32) -> f32 {
    let max = sight(slot, difficulty);
    if dot < 0. {
        return 80.;
    }
    if ARMS[slot].kind == "Sniper" {
        // Only the central 50 degree cone gets the full scoped range.
        let peripheral = max.min(170.);
        peripheral + (max - peripheral) * ((dot - 0.707107) / (0.906308 - 0.707107)).clamp(0., 1.)
    } else if dot < 0.258819 {
        80.
    } else if difficulty >= 3 && dot < 0.707107 {
        300.
    } else {
        max
    }
}
pub fn sees(observer: &Soldier, p: Vec2, difficulty: usize) -> bool {
    let eye = observer.shoulder();
    let delta = p - eye;
    let d = delta.length();
    let dir = delta.normalize_or_zero();
    let dot = observer.aim.dot(dir);
    if observer.chute {
        return d <= sight(observer.slot, difficulty)
            && Arena::new(observer.map).trace(eye, dir, d) >= d;
    }
    if d > directional_sight(observer.slot, difficulty, dot) {
        return false;
    }
    if difficulty >= 3 && d > 300. {
        let center = play::look_at(observer, observer.aim * Vec2::new(530., 298.));
        if !(p - center).abs().cmple(Vec2::new(530., 298.)).all() {
            return false;
        }
    }
    Arena::new(observer.map).trace(eye, dir, d) >= d
}
#[derive(Clone, Copy)]
pub struct Contact {
    pub point: Vec2,
    pub until: f32,
    pub side: usize,
    by: usize,
}
pub fn player_sees(g: &Match, p: Vec2) -> bool {
    let a = &g.actors[0];
    (p - g.camera).abs().cmple(Vec2::new(530., 250.)).all() && sees(a, p, 3)
}
pub fn report_player(g: &mut Match) {
    if !g.fighting(0) || g.actors[0].hp <= 0 || g.jammed(0) {
        return;
    }
    let side = g.side_of(0);
    for (j, a) in g.actors.iter().enumerate() {
        if g.enemy(0, j) && a.hp > 0 && !g.stats[j].hidden && player_sees(g, a.center()) {
            g.contacts[j] = Some(Contact {
                point: a.pos,
                until: g.time + 1.6,
                side,
                by: 0,
            });
        }
    }
}
// Shared sightings contain a fixed last-known position, never a live reference.
pub fn ping(g: &Match, i: usize, j: usize) -> Option<Vec2> {
    if g.jammed(i) || g.actors[j].hp <= 0 || !g.enemy(i, j) {
        return None;
    }
    if g.full_radar(i) {
        return Some(g.actors[j].pos);
    }
    let c = g.contacts[j]?;
    (c.side == g.side_of(i) && c.until > g.time && (i == 0 || c.by != i)).then_some(c.point)
}
fn team_report(g: &Match, i: usize) -> Option<Vec2> {
    if g.jammed(i)
        || g.flag.contains(&Some(i))
        || (!g.full_radar(i) && (g.cfg.mode == 0 || g.cfg.difficulty < 2))
    {
        return None;
    }
    (0..g.actors.len())
        .filter_map(|j| ping(g, i, j))
        .min_by_key(|p| p.distance_squared(g.actors[i].pos) as i32)
}
// Patrol known map landmarks. Never use the current position of an unseen opponent.
fn search_goal(g: &Match, i: usize, turn: u32) -> Vec2 {
    let arena = Arena::new(g.cfg.map);
    let seed = (i as u32).wrapping_mul(0x9e3779b9)
        ^ turn.wrapping_mul(0x85ebca6b)
        ^ g.spawns as u32
        ^ if g.cfg.mode < 2 { g.seed } else { 0 };
    let roll = (seed ^ (seed >> 16)).wrapping_mul(0x7feb352d) as usize;
    if g.cfg.mode == 2 && turn % 2 == 0 {
        let flank = g.cfg.flank(1 - g.stats[i].team) as u8 + 1;
        return arena.node(flank, roll % arena.spawn_count(flank));
    }
    let count = arena.spawn_count(0);
    for step in 0..count {
        let point = arena.node(0, (roll + step) % count);
        if point.distance(g.actors[i].pos) > 200. {
            return point;
        }
    }
    g.zones[roll % 3]
}
pub fn control(g: &mut Match, r: &Rules, i: usize, dt: f32) -> (bool, bool, bool) {
    let a = &mut g.actors[i];
    let loaded = |k: usize| a.mags[k].rounds > 0 || a.mags[k].spare > 0;
    let main = if ARMS[a.primary].kind == "Shield" {
        a.secondary
    } else {
        a.primary
    };
    let close_only = matches!(ARMS[a.primary].kind, "Melee" | "Shield");
    let next = if ARMS[a.primary].kind == "Shield" && !g.flag.contains(&Some(i)) {
        a.primary
    } else if a.chute && (close_only || ARMS[main].kind == "Explosive") && loaded(a.secondary) {
        a.secondary
    } else if !a.chute && g.brains[i].air_sidearm && loaded(a.primary) {
        a.primary
    } else if g.flag.contains(&Some(i)) {
        a.secondary
    } else if !loaded(main) && loaded(a.secondary) {
        a.secondary
    } else if g.brains[i].fallback
        && loaded(main)
        && a.slot == a.secondary
        && a.reload <= 0.
        && a.mags[main].spare > 0
    {
        a.primary
    } else {
        a.slot
    };
    g.brains[i].air_sidearm = a.chute && next == a.secondary;
    if next != a.slot {
        g.brains[i].fallback = next == a.secondary;
        a.slot = next;
        a.swap = 0.2;
        a.recoil = 0.;
        a.reload = 0.;
        a.has_fired = false;
    }
    let a = &g.actors[i];
    let arena = Arena::new(a.map);
    let pos = a.pos;
    let eye = a.shoulder();
    let team = g.stats[i].team;
    let skill = g.cfg.difficulty as f32;
    let phase = g.time + i as f32 * 1.41;
    let arm = &ARMS[a.slot];
    let (range, min_fire, _) = arm.tactics();
    let range = if arm.kind == "Sniper" && g.cfg.difficulty >= 3 {
        sight(a.slot, g.cfg.difficulty) * 0.67
    } else {
        range.min(sight(a.slot, g.cfg.difficulty) * 0.88)
    };
    let melee = arm.kind == "Melee";
    let sniper = arm.kind == "Sniper";
    let mut visible = None;
    let mut score = f32::MAX;
    // Refresh candidates at 10 Hz in large battles, recheck the current line of fire every tick.
    let brain = &mut g.brains[i];
    brain.scan -= dt;
    let scan = g.actors.len() <= 12 || brain.scan <= 0.;
    if scan {
        brain.scan = if brain.scan == -dt {
            (1 + i % 6) as f32 / 60.
        } else {
            0.1
        };
    }
    let current = brain.target;
    let network = g.side_of(i);
    let share = g.cfg.mode != 0 && !g.jammed(i);
    let full = g.full_radar(i);
    let reach2 = sight(a.slot, g.cfg.difficulty).powi(2);
    for (j, b) in g.actors.iter().enumerate() {
        if !scan && current != Some(j) {
            continue;
        }
        if !g.enemy(i, j) || b.hp <= 0 || g.stats[j].hidden {
            continue;
        }
        let delta = b.center() - eye;
        if delta.length_squared() > reach2 {
            continue;
        }
        let d = delta.length();
        let value = d + 0.6 * b.hp as f32
            - if g.brains[i].target == Some(j) {
                90.
            } else {
                0.
            }
            - if g.flag.contains(&Some(j)) { 250. } else { 0. };
        if (share || value < score) && sees(a, b.center(), g.cfg.difficulty) {
            if share {
                g.contacts[j] = Some(Contact {
                    point: b.pos,
                    until: g.time + 1.6,
                    side: network,
                    by: i,
                });
            }
            if value < score {
                visible = Some(j);
                score = value;
            }
        }
    }
    let report = if visible.is_none() {
        team_report(g, i)
    } else {
        None
    };
    let attackers = g.stats.iter().filter(|s| s.team == team).count();
    let rank = g.stats[..i].iter().filter(|s| s.team == team).count();
    let patrol =
        if g.brains[i].patrol.is_none_or(|p| p.distance(pos) < 75.) || g.brains[i].travel <= 0. {
            Some(search_goal(g, i, g.brains[i].turn))
        } else {
            None
        };
    let b = &mut g.brains[i];
    if let Some(p) = patrol {
        b.patrol = Some(p);
        b.travel = 8.;
        b.turn = b.turn.wrapping_add(1);
    }
    b.travel -= dt;
    b.memory -= dt;
    if visible.is_none() && b.target.is_some_and(|j| g.stats[j].hidden) && b.tracking > 0.18 {
        b.blind = 2;
    }
    if visible != b.target {
        b.tracking = 0.;
        b.target = visible;
    }
    if let Some(j) = visible {
        b.last = g.actors[j].center();
        b.memory = 1.65;
        b.blind = 0;
        b.tracking += dt;
    }
    let aim = if b.memory > 0. {
        b.last
    } else {
        b.patrol.unwrap_or(g.zones[1]) + Vec2::Y * 34.
    };
    let distance = aim.distance(eye);
    let mut goal = if b.memory > 0. {
        aim - Vec2::Y * 34.
    } else {
        b.patrol.unwrap_or(g.zones[1])
    };
    match g.cfg.mode {
        3 => {
            goal = if g.flag[team] == Some(i) {
                g.bases[team]
            } else if let Some(carrier) =
                g.flag[1 - team].filter(|_| rank % 2 == 0 || g.flag[team].is_none())
            {
                if !share && visible != Some(carrier) {
                    g.bases[team]
                } else {
                    g.actors[carrier].pos
                }
            } else if let Some(carrier) = g.flag[team].filter(|_| share) {
                g.actors[carrier].pos + Vec2::X * (if team == 0 { -1. } else { 1. }) * 55.
            } else if attackers >= 5 && rank == attackers - 1 {
                g.bases[team]
            } else {
                g.bases[1 - team]
            };
            if pos.distance(goal) < 100. || g.flag.contains(&Some(i)) || g.flag[1 - team].is_some()
            {
                b.lane = None;
                b.rethink = 1.;
            }
        }
        4 => {
            let assigned = if rank < 2 { 1 } else { (rank + team) % 3 };
            let k = (0..3)
                .min_by_key(|&k| {
                    pos.distance(g.zones[k]) as i32
                        + if g.control[k] == team as i8 { 1800 } else { 0 }
                        + if k == assigned { 0 } else { 540 }
                })
                .unwrap();
            goal = g.zones[k];
        }
        _ => {}
    }
    if let Some(point) = report {
        let protected = g.cfg.mode == 3 && (g.flag[1 - team].is_some() || g.flag[team].is_some())
            || g.cfg.mode == 4
                && pos.distance(goal) < 110.
                && g.control.iter().any(|&owner| owner != team as i8);
        if !protected && b.memory <= 0. && (b.lane.is_none() || full) {
            if full && b.lane.take().is_some() {
                b.refresh = 0.;
                b.path.clear();
            }
            let offset = [0., -48., 48., -84., 84.][rank % 5];
            goal = point + Vec2::X * offset;
            b.rethink = 0.5;
        }
    }
    if b.memory <= 0. {
        b.last = goal + Vec2::Y * 34.;
    }
    let on_task = matches!(g.cfg.mode, 3 | 4);
    if melee
        && visible.is_none()
        && !g.flag.contains(&Some(i))
        && pos.distance(goal) < 62.
        && b.memory <= 0.
    {
        // Do not camp at a completed patrol waypoint with a knife.
        if !on_task
            || g.cfg.mode == 4 && g.control.iter().all(|&v| v == team as i8)
            || g.cfg.mode == 3 && pos.distance(g.bases[team]) < 75.
        {
            goal = b.patrol.unwrap_or(g.zones[1]);
            b.travel = b.travel.min(2.);
        }
    }
    let aim = if b.memory > 0. {
        aim
    } else if a.chute {
        eye + Vec2::X * if a.landing_x < 1440. { 400. } else { -400. }
    } else {
        goal + Vec2::Y * 34.
    };
    let flank = b.lane.is_some() && g.cfg.mode >= 2 && distance > 245. && !melee && b.flanker;
    let duel = !flank && visible.is_some() && !g.flag.contains(&Some(i));
    if b.memory > 0. && !on_task && !flank && !duel {
        b.lane = None;
    }
    if duel {
        if b.lane.take().is_some() || b.tracking <= dt {
            b.path.clear();
            b.refresh = 0.;
        }
        let target = aim - Vec2::Y * 34.;
        let side = if pos.x < target.x { -1. } else { 1. };
        if melee {
            goal = if distance < 42. { pos } else { target };
        } else if sniper && distance >= range - 70. && distance < 1350. {
            goal = pos;
        } else if (target.y - pos.y).abs() < 78. || sniper && distance < range {
            let extra = if a.reload > 0. {
                85.
            } else if sniper || arm.kind == "Shield" {
                0.
            } else {
                32. * (phase * 2.).sin()
            };
            let x = target.x + side * (range + extra);
            let step = (x - pos.x).clamp(-55., 55.);
            let edge = pos + Vec2::X * step;
            let safe = arena.trace(edge + Vec2::Y * 24., Vec2::NEG_Y, 104.) < 96.
                && arena.trace(eye, Vec2::X * step.signum(), step.abs()) >= step.abs();
            goal = if safe {
                Vec2::new(x.clamp(24., arena.size.x - 24.), pos.y)
            } else if distance < range {
                pos
            } else {
                target
            };
        } else {
            goal = target;
        }
        if goal == pos && b.flight.is_none() {
            b.path.clear();
            b.goal = pos;
        }
    }
    b.commit -= dt;
    b.rethink -= dt;
    if b.lane.is_some_and(|p| {
        p.distance(pos) < 52.
            || b.commit <= 0.
            || visible.is_some() && distance < 240.
            || g.flag.contains(&Some(i))
    }) {
        b.lane = None;
        b.rethink = 2.;
        b.refresh = 0.;
    }
    if b.lane.is_none() && b.rethink <= 0. && b.memory <= 0. && visible.is_none() && a.ground {
        let lane = choose_lane(g, i, goal);
        let b = &mut g.brains[i];
        b.lane = lane;
        b.rethink = 1.3;
        b.commit = 9.;
        if lane.is_some() {
            b.refresh = 0.;
            b.path.clear();
        }
    }
    let seek = if !a.chute
        && !g.flag.contains(&Some(i))
        && (visible.is_none()
            || a.hp * 4 < g.stats[i].max
            || (a.mags[main].spare == 0 && a.mags[main].rounds == 0))
    {
        g.supply_goal(i)
    } else {
        None
    };
    let b = &mut g.brains[i];
    if let Some(p) = seek {
        goal = p;
        b.lane = None;
        b.rethink = 0.6;
    }
    if let Some(lane) = b.lane {
        goal = lane;
    }
    let a = &mut g.actors[i];
    b.sneak = a.skin == 0
        && g.stats[i].skill == 3
        && !g.flag.contains(&Some(i))
        && a.ground
        && (melee && g.stats[i].reveal <= 0.
            || sniper && visible.is_some() && distance >= range - 55.
            || visible.is_none() && (g.stats[i].hidden || b.memory > 0.));
    b.sneak |=
        ARMS[a.primary].kind == "Shield" && visible.is_some() && distance < range + 65. && !a.chute;
    b.acc += dt;
    while b.acc >= DT {
        b.acc -= DT;
        if a.chute {
            let axis = a.glide(g.time - b.acc, i);
            a.walk(r, DT, axis, false, false);
            // Finish the landing tick before starting a new ground route.
            if !a.chute {
                b.acc = 0.;
                b.refresh = 0.;
                b.patrol = None;
                break;
            }
        } else {
            b.tick(&g.graph, r, a, goal);
        }
    }
    let error = (if g.stats[i].gas > 0. {
        2.
    } else if full {
        0.5
    } else {
        1.
    }) * (if sniper {
        0.38 / (1. + b.tracking.min(1.5) * 2.)
    } else if melee {
        0.28
    } else {
        1.
    }) * (0.19 - skill * 0.04)
        * (phase * 3.8).sin();
    let desired =
        Vec2::from_angle(error).rotate((aim - a.shoulder()).try_normalize().unwrap_or(Vec2::X));
    let turn = (8. + skill * 2.) * dt;
    let angle = a
        .aim
        .perp_dot(desired)
        .atan2(a.aim.dot(desired))
        .clamp(-turn, turn);
    a.aim = Vec2::from_angle(angle).rotate(a.aim).normalize_or_zero();
    let reaction = if melee {
        0.065
    } else if sniper {
        0.52 - skill * 0.07
    } else {
        0.36 - skill * 0.065
    };
    let suppress = visible.is_none()
        && b.memory > 1.03
        && b.blind > 0
        && !melee
        && arm.kind != "Explosive"
        && a.aim.dot(desired) > 0.98
        && sees(a, b.last, g.cfg.difficulty);
    let ready = visible.is_some()
        && distance > min_fire
        && b.tracking
            > if a.chute {
                reaction.min(0.15)
            } else {
                reaction
            }
        && a.aim.dot(desired) > if sniper { 0.9997 } else { 0.98 };

    (
        suppress
            || ready
                && (if melee {
                    distance < 76.
                } else if sniper {
                    true
                } else {
                    a.chute || phase % 2.6 < 1.45 + skill * 0.2
                }),
        !suppress && visible.is_none() && a.mags[a.slot].rounds * 2 < r.guns[a.slot].cap,
        !a.chute
            && ready
            && !melee
            && !sniper
            && (155.0..260.).contains(&distance)
            && b.tracking > 0.7,
    )
}

#[cfg(test)]
#[test]
fn climb_train() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let g = Graph::load(2);
    for (start, end) in [(1, 0), (2, 0), (1, 1), (2, 2)] {
        let mut a = Soldier::new(true, &r);
        a.pos = Arena::new(2).node(start, 0);
        let mut brain = Brain::default();
        let goal = if end == 0 {
            Arena::new(2).node(4, 1)
        } else {
            Arena::new(2).node(4, 0)
        };
        let mut reached = false;
        for _ in 0..1200 {
            brain.tick(&g, &r, &mut a, goal);
            if a.ground && a.pos.distance(goal) < 32. {
                reached = true;
                break;
            }
        }
        assert!(reached, "{start} -> {goal:?} stopped {:?}", a.pos);
    }
}

#[cfg(test)]
#[test]
fn team_routes() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut g = Match::new(&r, Config::default());
    let mut visits = [[false; 3]; 3];
    for _tick in 0..600 {
        g.time += DT;
        for i in 3..6 {
            control(&mut g, &r, i, DT);
            let p = g.actors[i].pos;
            if (p.x - 1096.).abs() < 95. && g.actors[i].ground {
                visits[i - 3][if p.y > -1380. {
                    2
                } else if p.y > -1700. {
                    1
                } else {
                    0
                }] = true;
            }
        }
    }
    assert!(visits[0][0] && visits[1][1] && visits[2][2], "{visits:?}");
}

// Diagnostic overlay. Plot simulated positions, including missed landings and retries.
pub fn route_preview(mut c: Commands, r: Res<Rules>, assets: Res<AssetServer>) {
    let mut game = Match::new(&r, Config::default());
    let project = |p: Vec2| (p - Vec2::new(1250., -1430.)) * 0.44;
    c.spawn((
        Sprite::from_color(view::rgb(0x0c1722), Vec2::new(1060., 600.)),
        Transform::from_xyz(0., 0., 20.),
    ));
    let size = Arena::new(2).size;
    c.spawn((
        Sprite {
            image: assets.load("world/2.png"),
            custom_size: Some(size * 0.44),
            color: Color::srgb(0.8, 0.8, 0.8),
            ..default()
        },
        Transform::from_translation(project(size * Vec2::new(0.5, -0.5)).extend(21.)),
    ));
    let colors = [0x63edff, 0xffbc47, 0xc4ff76];
    for (x, y, txt, col) in [
        (
            0.,
            255.,
            "SPEEDING TRAIN    /    BOT ROUTES     8 SEC",
            0xffffff,
        ),
        (-305., -266., "03   LOWER", colors[0]),
        (0., -266., "04   MIDDLE", colors[1]),
        (305., -266., "05   UPPER", colors[2]),
    ] {
        c.spawn((
            Text2d::new(txt),
            TextColor(view::rgb(col)),
            TextFont {
                font: assets.load("title.ttf"),
                font_size: 16.,
                ..default()
            },
            Transform::from_xyz(x, y, 27.),
        ));
    }
    for t in 0..480 {
        game.time += DT;
        for i in 3..6 {
            control(&mut game, &r, i, DT);
            if t % 4 != 0 {
                continue;
            }
            let p = project(game.actors[i].center());
            let size = if t % 60 == 0 { 9. } else { 4. };
            for (z, d, col) in [(22., size + 2., 0x07101a), (23., size, colors[i - 3])] {
                c.spawn((
                    Sprite::from_color(view::rgb(col), Vec2::splat(d)),
                    Transform::from_translation(p.extend(z))
                        .with_rotation(Quat::from_rotation_z(0.7854)),
                ));
            }
        }
    }
}

#[test]
fn aircraft_ledge() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let graph = Graph::load(4);
    let mut a = Soldier::new(false, &r);
    a.map = 4;
    a.pos = Arena::new(4).node(1, 3);
    let goal = Vec2::new(760., -835.);
    let mut brain = Brain::default();
    let mut climbing = false;
    for _ in 0..720 {
        brain.tick(&graph, &r, &mut a, goal);
        climbing |= (391..408).contains(&a.body_frame());
        assert!(Arena::new(4).clear(a.pos, a.crouch));
        if a.ground && a.pos.distance(goal) < 65. {
            assert!(climbing);
            return;
        }
    }
    panic!("gear {:?}", a.pos);
}
#[test]
fn platform_audit() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut fails = vec![];
    for map in [0, 2, 3, 4, 6, 8, 10, 11, 12] {
        let g = Graph::load(map);
        let arena = Arena::new(map);
        let mut reachable = vec![false; g.p.len()];
        for (i, p) in g.p.iter().enumerate() {
            let low = arena.low_passage(*p);
            assert!(arena.clear(*p, low) && !arena.clear(*p - Vec2::Y, low));
            let mut a = Soldier::new(false, &r);
            a.map = map;
            a.pos = *p;
            for _ in 0..3 {
                a.walk(&r, 0.05, 0., false, false);
            }
            assert!(a.ground && a.pos.distance(*p) < 1., "map {map} foot {i}");
        }
        for team in 1..=2 {
            let spawn = arena.node(team, 0);
            let start = g.nearest(spawn);
            let mut stack = vec![start];
            let mut seen = vec![false; g.p.len()];
            while let Some(k) = stack.pop() {
                if seen[k] {
                    continue;
                }
                seen[k] = true;
                reachable[k] = true;
                for e in &g.edges[k] {
                    stack.push(e.to);
                }
            }
            for (kind, n) in [(3, (2 - team) as usize), (4, 0), (4, 1), (4, 2)] {
                let goal = arena.node(kind, n);
                let mut a = Soldier::new(true, &r);
                a.map = map;
                a.pos = spawn;
                let mut b = Brain::default();
                let mut ok = false;
                for _ in 0..1400 {
                    b.tick(&g, &r, &mut a, goal);
                    let d = (a.pos - goal).abs();
                    if a.ground && d.x < if kind == 3 { 40. } else { 90. } && d.y < 48. {
                        ok = true;
                        break;
                    }
                }
                if !ok {
                    fails.push((map, team, kind, n, goal, a.pos));
                }
            }
        }
        println!(
            "map {map} grounded {} reachable {}",
            g.p.len(),
            reachable.iter().filter(|x| **x).count()
        );
    }
    assert!(fails.is_empty(), "{fails:?}");
}

#[cfg(test)]
#[test]
fn duel_weapon_spacing() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut g = Match::new(
        &r,
        Config {
            count: 2,
            difficulty: 4,
            allies: 0,
            ..default()
        },
    );
    let arena = Arena::new(g.cfg.map);
    let (left, right) = g
        .graph
        .p
        .iter()
        .find_map(|&left| {
            g.graph
                .p
                .iter()
                .find(|&&right| {
                    (right.y - left.y).abs() < 4.
                        && (310.0..355.).contains(&(right.x - left.x))
                        && arena.trace(left + Vec2::Y * 38., Vec2::X, right.x - left.x)
                            >= right.x - left.x
                        && (1..=17)
                            .all(|k| !arena.clear(left + Vec2::new(k as f32 * 8., -4.), false))
                })
                .map(|&right| (left, right))
        })
        .expect("long firing lane");
    g.actors[0].pos = right;
    for kind in ["Sniper", "Melee"] {
        g.brains[1] = default();
        let a = &mut g.actors[1];
        a.pos = left;
        a.v = Vec2::ZERO;
        a.ground = true;
        a.aim = Vec2::X;
        a.primary = ARMS.iter().position(|w| w.kind == kind).unwrap();
        a.slot = a.primary;
        let mut fired = false;
        for _ in 0..45 {
            g.time += DT;
            fired |= control(&mut g, &r, 1, DT).0;
        }
        let dx = g.actors[1].pos.x - left.x;
        if kind == "Sniper" {
            assert!(dx < 20. && fired, "sniper {dx} {fired}");
        } else {
            assert!(dx > 85. && !fired, "knife {dx} {fired}");
        }
    }
}

#[test]
fn stealth_memory_is_frozen_and_secondary() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut g = Match::new(
        &r,
        Config {
            mode: 0,
            count: 3,
            ..default()
        },
    );
    let observer = Vec2::new(430., -1660.);
    g.actors[1].pos = observer;
    g.actors[1].aim = Vec2::X;
    g.actors[1].slot = 0;
    g.actors[0].pos = observer + Vec2::X * 145.;
    g.actors[2].pos = observer - Vec2::X * 315.;
    assert!(!sees(&g.actors[1], g.actors[2].center(), g.cfg.difficulty));
    assert!(!sees(
        &g.actors[1],
        observer + Vec2::X * 380.,
        g.cfg.difficulty
    ));
    for _ in 0..22 {
        control(&mut g, &r, 1, DT);
    }
    assert_eq!(g.brains[1].target, Some(0));
    let old = g.brains[1].last;
    g.stats[0].hidden = true;
    g.actors[0].pos += Vec2::X * 65.;
    for _ in 0..2 {
        let shot = control(&mut g, &r, 1, DT).0;
        assert!(
            shot,
            "target {:?} blind {} time {} sees {} {:?}",
            g.brains[1].target,
            g.brains[1].blind,
            g.brains[1].memory,
            sees(&g.actors[1], old, g.cfg.difficulty),
            g.actors[1].pos
        );
        assert_eq!(old, g.brains[1].last);
        g.brains[1].fired();
    }
    assert!(!control(&mut g, &r, 1, DT).0);
    g.actors[2].pos = observer + Vec2::X * 105.;
    control(&mut g, &r, 1, DT);
    assert_eq!(g.brains[1].target, Some(2));
}

#[test]
fn spot_reports_are_team_only_stale_and_not_fire_orders() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut g = Match::new(
        &r,
        Config {
            mode: 2,
            count: 3,
            allies: 1,
            difficulty: 2,
            ..default()
        },
    );
    let p = Vec2::new(430., -1660.);
    g.actors[0].pos = p;
    g.actors[0].aim = Vec2::X;
    g.actors[1].pos = p - Vec2::X * 80.;
    g.actors[1].aim = Vec2::NEG_X;
    g.actors[2].pos = p + Vec2::X * 145.;
    g.camera = Arena::new(2).camera(p);
    report_player(&mut g);
    let spot = g.actors[2].pos;
    assert_eq!(team_report(&g, 1), Some(spot));
    assert_eq!(team_report(&g, 2), None);
    g.stats[2].hidden = true;
    g.actors[2].pos += Vec2::X * 58.;
    report_player(&mut g);
    assert_eq!(team_report(&g, 1), Some(spot));
    assert!(!control(&mut g, &r, 1, DT).0);
    assert!(g.brains[1].goal.distance(spot) <= 85.);
    assert_eq!(g.brains[1].target, None);
    g.cfg.difficulty = 1;
    assert!(team_report(&g, 1).is_none());
    g.cfg.difficulty = 3;
    g.time += 1.7;
    assert!(team_report(&g, 1).is_none());
    assert_eq!(directional_sight(41, 3, 1.), 1020.);
    assert_eq!(directional_sight(41, 3, 0.), 170.);
    assert_eq!(directional_sight(41, 3, -1.), 80.);
}

#[test]
fn climb_from_both_flanks() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut failures = vec![];
    for map in [2, 3, 12] {
        let g = Graph::load(map);
        let arena = Arena::new(map);
        for team in [1, 2] {
            for n in 0..arena.spawn_count(team) {
                for goal in if map == 12 {
                    vec![arena.node(3, 2 - team as usize)]
                } else {
                    vec![
                        arena.node(4, 1),
                        arena.node(0, if team == 1 { 5 } else { 7 }),
                    ]
                } {
                    let mut a = Soldier::new(true, &r);
                    a.map = map;
                    a.pos = arena.node(team, n);
                    a.slot = [52, 64, 3, 33][n % 4];
                    let mut b = Brain::default();
                    b.seed_motion((n as u32 + 1) * 34545);
                    let mut reached = false;
                    for _ in 0..1100 {
                        b.tick(&g, &r, &mut a, goal);
                        if arena.fatal(a.pos) {
                            break;
                        }
                        if a.ground && a.pos.distance(goal) < 50. {
                            reached = true;
                            break;
                        }
                    }
                    if !reached {
                        failures.push((map, team, n, goal, a.pos));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn spread_objective_routes() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    for map in [2, 3, 6, 7, 8, 9] {
        for mode in [2, 3, 4] {
            let mut g = Match::new(
                &r,
                Config {
                    map,
                    mode,
                    count: 12,
                    allies: 5,
                    ..default()
                },
            );
            for i in 1..12 {
                control(&mut g, &r, i, DT);
            }
            for side in [0, 1] {
                let lanes: Vec<_> = (1..12)
                    .filter(|&i| g.stats[i].team == side)
                    .filter_map(|i| g.brains[i].lane)
                    .collect();
                assert!(
                    lanes
                        .iter()
                        .any(|p| lanes.iter().any(|q| (p.y - q.y).abs() > 115.)),
                    "map {map} mode {mode} side {side} {lanes:?}"
                );
            }
        }
    }
}

#[test]
fn squad_radar_smoke_and_juggernaut() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    for mode in [1, 2, 3, 4] {
        let mut g = Match::new(
            &r,
            Config {
                mode,
                difficulty: 2,
                skin: 0,
                reward: 3,
                ..default()
            },
        );
        let foe = if mode == 1 { g.jug } else { 3 };
        let ally = 2;
        g.actors[foe].skin = 0;
        g.actors[foe].pos = Vec2::new(560., -1659.);
        g.actors[ally].pos = Vec2::new(410., -1659.);
        g.actors[ally].aim = Vec2::X;
        control(&mut g, &r, ally, DT);
        assert_eq!(ping(&g, 0, foe), Some(g.actors[foe].pos));
        g.stats[0].ready = true;
        g.activate(0);
        assert!(g.full_radar(ally) && !g.full_radar(foe));
        g.actors[foe].pos = Vec2::new(2345., -1680.);
        g.stats[foe].hidden = true;
        assert_eq!(ping(&g, ally, foe), Some(g.actors[foe].pos));
        assert!(!control(&mut g, &r, ally, DT).0);
        g.stats[foe].ready = true;
        g.stats[foe].reward = 2;
        g.activate(foe);
        assert!(g.jammed(0) && g.jammed(ally) && !g.jammed(foe));
        assert!(team_report(&g, ally).is_none() && ping(&g, 0, foe).is_none());
        assert!(g.contacts[foe].is_none());
        g.time = 1.1;
        assert!(!g.full_radar(ally));
        g.time = 3.1;
        assert!(g.full_radar(ally));
        g.time = 10.1;
        assert!(!g.full_radar(ally) && ping(&g, 0, foe).is_none());
        if mode == 1 {
            assert_eq!(g.bar_color(0), g.bar_color(ally));
            assert_ne!(g.bar_color(0), g.bar_color(foe));
            g.stats[foe].safe = 0.;
            g.stats[foe].skill = 0;
            g.damage(0, foe, 10000, true);
            assert_eq!(g.jug, 0);
            assert_eq!(g.bar_color(foe), g.bar_color(ally));
            assert_ne!(g.bar_color(0), g.bar_color(ally));
            assert!(g.enemy(0, ally) && !g.enemy(foe, ally));
        }
    }
}

#[cfg(test)]
#[test]
fn bot_crosses_timber() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    for map in [6, 7] {
        let graph = Graph::load(map);
        for (from, to) in [(1336., 1504.), (1504., 1336.)] {
            let mut a = Soldier::new(true, &r);
            a.map = map;
            a.reset_launch(graph.landing(Vec2::new(from, -914.)));
            let dest = graph.landing(Vec2::new(to, -914.));
            let mut brain = Brain::default();
            let mut crossed = false;
            for _ in 0..180 {
                brain.tick(&graph, &r, &mut a, dest);
                if (a.pos.x - 1420.).abs() < 30. {
                    assert!(a.crouch && a.ground);
                    crossed = true;
                }
                if a.pos.distance(dest) < 10. {
                    break;
                }
            }
            assert!(
                crossed && a.pos.distance(dest) < 10. && !a.crouch,
                "{map} {from} {:?}",
                a.pos
            );
        }
    }
}

#[cfg(test)]
#[test]
fn crawl_and_train_routes() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    for map in 2..=5 {
        let graph = Graph::load(map);
        for (from, to) in if map <= 3 {
            [
                ((520., -1659.), (904., -1634.)),
                ((1720., -1664.), (1288., -1637.)),
            ]
        } else {
            [
                ((1984., -828.), (2536., -723.)),
                ((2536., -723.), (1984., -828.)),
            ]
        } {
            let mut a = Soldier::new(true, &r);
            a.map = map;
            a.reset_launch(graph.landing(Vec2::from(from)));
            let target = graph.landing(Vec2::from(to));
            let mut b = Brain::default();
            let mut low = false;
            let mut jumps = 0;
            for _ in 0..470 {
                let ground = a.ground;
                b.tick(&graph, &r, &mut a, target);
                if ground && a.v.y > 0. {
                    jumps += 1;
                }
                low |= a.crouch;
                if a.ground && a.pos.distance(target) < 20. {
                    break;
                }
            }
            assert!(
                a.pos.distance(target) < 20. && (if map <= 3 { jumps == 1 } else { low }),
                "{map} {from:?} {:?} {low} {jumps}",
                a.pos
            );
        }
    }
}

#[cfg(test)]
#[test]
fn stealth_melee_moves_and_engages() {
    let r = Rules::parse(
        include_str!("../assets/weapons.csv"),
        include_str!("../assets/movement.txt"),
    );
    let mut g = Match::new(
        &r,
        Config {
            count: 2,
            allies: 0,
            difficulty: 3,
            ..default()
        },
    );
    let k = ARMS.iter().position(|a| a.kind == "Melee").unwrap();
    let a = &mut g.actors[1];
    a.skin = 0;
    a.slot = k;
    a.primary = k;
    a.aim = Vec2::X;
    let p = Vec2::new(400., -1659.);
    a.reset_launch(p);
    g.stats[1].skill = 3;
    g.stats[1].hidden = true;
    g.stats[1].fade = 1.;
    g.actors[0].pos = p + Vec2::X * 170.;
    g.brains[1].lane = Some(Vec2::new(200., -1659.));
    for _ in 0..30 {
        g.time += DT;
        control(&mut g, &r, 1, DT);
    }
    assert!(g.actors[1].pos.x > p.x + 28. && g.actors[1].crouch && g.brains[1].lane.is_none());
    g.stats[0].hidden = true;
    g.brains[1] = Brain::default();
    let start = g.actors[1].pos;
    for _ in 0..80 {
        g.time += DT;
        control(&mut g, &r, 1, DT);
    }
    assert!(g.actors[1].pos.distance(start) > 30.);
}
