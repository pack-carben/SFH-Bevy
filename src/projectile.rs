use super::*;
pub struct Rocket {
    pub p: Vec2,
    pub v: Vec2,
    pub bounce: bool,
    owner: usize,
    slot: usize,
    damage: i32,
    range: f32,
    turn: f32,
    radius: f32,
    age: f32,
    puff: f32,
}
impl Rocket {
    pub fn new(owner: usize, slot: usize, gun: &Gun, p: Vec2, dir: Vec2) -> Self {
        // Flash advances two five-pixel steps per iteration at 30 Hz.
        let (steps, turn, radius, bounce) = match gun.name.as_str() {
            "Stinger" => (2., 6., 180., false),
            "Javelin" => (3., 11., 150., false),
            "Thumper" | "Lawnchair" => (3., 0., 0., true),
            _ => (7., 0., 0., false),
        };
        Self {
            owner,
            slot,
            p,
            v: dir * steps * 300.,
            bounce,
            damage: gun.damage,
            range: ARMS[slot].range * 10.,
            turn,
            radius,
            age: 0.,
            puff: 0.,
        }
    }
}
impl Match {
    pub fn fly_rockets(&mut self, dt: f32) {
        if self.rockets.is_empty() {
            return;
        }
        let arena = Arena::new(self.cfg.map);
        let mut rockets = std::mem::take(&mut self.rockets);
        rockets.retain_mut(|m| {
            m.age += dt;
            if m.turn > 0. {
                let nearest = self
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(j, a)| a.hp > 0 && self.enemy(m.owner, *j) && !self.stats[*j].hidden)
                    .map(|(_, a)| a.center() - m.p)
                    .filter(|v| v.length_squared() < m.radius * m.radius)
                    .min_by_key(|v| v.length_squared() as i32);
                if let Some(to) = nearest {
                    let limit = m.turn.to_radians() * 30. * dt;
                    let angle = m.v.perp_dot(to).atan2(m.v.dot(to)).clamp(-limit, limit);
                    m.v = Vec2::from_angle(angle).rotate(m.v);
                }
            } else {
                m.v.y -= if m.bounce { 2160. } else { 630. } * dt;
            }
            let n = (m.v.length() * dt / 4.).ceil().max(1.) as usize;
            let mut hit = m.bounce && m.age >= 1.5;
            for _ in 0..n {
                let d = m.v * (dt / n as f32);
                let q = m.p + d;
                if arena.solid(q) {
                    if !m.bounce {
                        hit = true;
                        break;
                    }
                    if arena.solid(m.p + Vec2::X * d.x) {
                        m.v *= Vec2::new(-0.6, 0.7);
                    } else {
                        m.v *= Vec2::new(0.8, -0.5);
                    }
                    continue;
                }
                m.p = q;
                m.range -= d.length();
                m.puff -= d.length();
                if m.puff <= 0. && !m.bounce {
                    m.puff += 12.;
                    if (q - self.camera).abs().cmple(Vec2::new(620., 390.)).all() {
                        self.events.burst(q, 1901);
                    }
                }
                if self.actors.iter().enumerate().any(|(j, a)| {
                    a.hp > 0
                        && self.enemy(m.owner, j)
                        && (a.center() - q)
                            .abs()
                            .cmple(Vec2::new(15., if a.crouch { 21. } else { 33. }))
                            .all()
                }) {
                    hit = true;
                    break;
                }
                if !m.bounce && m.range <= 0. {
                    hit = true;
                    break;
                }
            }
            if hit {
                self.events.burst(m.p, 2003);
                self.events.sounds.blast(m.p);
                let radius = ARMS[m.slot].splash;
                for d in &mut self.corpses {
                    d.blast(m.p, radius, m.slot);
                }
                for j in 0..self.actors.len() {
                    let d = self.actors[j].center().distance(m.p);
                    if d < radius {
                        self.damage(
                            m.owner,
                            j,
                            (m.damage as f32 * (1. - 0.65 * d / radius)) as i32,
                            true,
                        );
                    }
                }
            }
            !hit && m.age < 5.
        });
        self.rockets = rockets;
    }
}
