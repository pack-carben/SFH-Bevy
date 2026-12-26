use super::*;
use bevy::audio::Source;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
include!("sound_bank.rs");

const RATE: usize = 44100;
const BLOCK: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lane {
    Radio,
    Notice,
    Own,
    Gun,
    Blast,
    Detail,
}
use Lane::*;
// slots, minimum onset spacing (ms), maximum waiting time (ms), gain
impl Lane {
    fn policy(self) -> (usize, u64, u64, f32) {
        match self {
            Radio => (1, 180, 1300, 0.65),
            Notice => (2, 65, 300, 0.36),
            Own => (3, 16, 55, 0.44),
            Gun => (5, 36, 75, 0.21),
            Blast => (2, 95, 130, 0.32),
            Detail => (3, 55, 105, 0.20),
        }
    }
}
#[derive(Clone, Copy)]
struct Cue {
    clip: Clip,
    lane: Lane,
    at: Option<Vec2>,
    rank: i32,
    born: Instant,
    pan: f32,
    gain: f32,
}
impl Cue {
    fn place(&mut self, listener: Vec2) -> bool {
        let Some(p) = self.at else { return true };
        let v = p - listener;
        let range = match self.lane {
            Blast => 1050.,
            Gun => 850.,
            _ => 510.,
        };
        if v.length_squared() >= range * range {
            return false;
        }
        let d = v.length();
        self.rank += (100. * (1. - d / range)) as i32;
        self.pan = (v.x / 440.).clamp(-0.85, 0.85);
        self.gain *= (1. - d / range).powf(1.45);
        true
    }
    fn stale(self, now: Instant) -> bool {
        now.duration_since(self.born) > Duration::from_millis(self.lane.policy().2)
    }
}
#[derive(Default)]
pub struct Effects(Vec<Cue>);
impl Effects {
    fn push(&mut self, clip: Clip, lane: Lane, at: Option<Vec2>, rank: i32) {
        self.0.push(Cue {
            clip,
            lane,
            at,
            rank,
            born: Instant::now(),
            pan: 0.,
            gain: lane.policy().3,
        });
    }
    pub fn gun(&mut self, own: bool, p: Vec2, k: usize, fire: bool, incoming: bool) {
        let pair = GUNS[k];
        let lane = if own {
            Own
        } else if fire {
            Gun
        } else {
            Detail
        };
        let rank = if !fire {
            0
        } else if incoming {
            40
        } else {
            20
        };
        self.push(
            if fire { pair.0 } else { pair.1 },
            lane,
            (!own).then_some(p),
            rank,
        );
    }
    pub fn heli_gun(&mut self, p: Vec2) {
        self.push(S_assaultFire, Gun, Some(p), 20)
    }
    pub fn landing(&mut self) {
        self.push(S_Pan, Own, None, 60);
        self.push(S_Mine1, Detail, None, 45);
    }
    pub fn flyover(&mut self) {
        self.push(S_Heli, Detail, None, 35)
    }
    pub fn missile(&mut self, p: Vec2) {
        self.push(S_Missile, Detail, Some(p), 20)
    }
    pub fn melee(&mut self, p: Vec2, k: usize) {
        self.push(GUNS[k].2, Detail, Some(p), 30)
    }
    pub fn reflect(&mut self, p: Vec2) {
        self.push(
            [S_Reflect1, S_Reflect2, S_Reflect3][p.x.abs() as usize % 3],
            Detail,
            Some(p),
            3,
        )
    }
    pub fn death(&mut self, p: Vec2, head: bool, local: bool) {
        let k = p.x.abs() as usize;
        let clip = if head {
            [S_Headshot1, S_Headshot2, S_Headshot3][k % 3]
        } else {
            [S_Die1, S_Die2, S_Die6, S_Die7, S_Die8, S_Die9][k % 6]
        };
        self.push(clip, Detail, Some(p), if local { 65 } else { 8 });
    }
    pub fn blast(&mut self, p: Vec2) {
        self.push(S_rocketExplode, Blast, Some(p), 20)
    }
    pub fn fire(&mut self, p: Vec2) {
        self.push(S_Fire, Detail, Some(p), 0)
    }
    pub fn mine(&mut self, p: Vec2) {
        self.push(S_Beep, Detail, Some(p), 75)
    }
    pub fn radio(&mut self, id: u8, own: bool) {
        self.push(
            RADIO[id as usize - 1],
            Radio,
            None,
            if own { 100 } else { 50 },
        )
    }
    pub fn skill(&mut self, id: usize, p: Vec2, own: bool) {
        let clip = match id {
            33 => S_Heli,
            34 => S_Heal,
            35 | 41 => S_Ice,
            36 => S_Smoke,
            37 => S_Radar,
            38 => S_Jet,
            39 => S_Mine1,
            40 => S_Smoke,
            _ => S_Skill,
        };
        if own || matches!(id, 33..=35 | 37 | 38) {
            self.push(clip, Notice, None, if own { 75 } else { 25 })
        } else {
            self.push(clip, Detail, Some(p), 35)
        }
    }
    pub fn pickup(&mut self, hp: bool) {
        self.push(if hp { S_Heal } else { S_Equip }, Notice, None, 45)
    }
    pub fn ready(&mut self) {
        self.push(S_Killstreak, Notice, None, 80)
    }
    pub fn empty(&mut self) {
        self.push(S_GunClick, Own, None, 0)
    }
    pub fn menu(&mut self, error: bool) {
        self.push(if error { S_Error } else { S_Click }, Notice, None, 12)
    }
    pub fn capture(&mut self) {
        self.push(S_Powerup, Notice, None, 55)
    }
    pub fn result(&mut self, win: bool) {
        self.push(if win { S_Medal } else { S_Error }, Notice, None, 150)
    }
}

#[derive(Default)]
struct Inbox {
    q: Vec<Cue>,
    volume: f32,
    voices: bool,
    reset: bool,
    submitted: u64,
    played: u64,
    peak: usize,
}
fn offer(q: &mut Vec<Cue>, c: Cue) {
    // Collapse simultaneous copies in the same direction before ranking.
    if let Some(old) = q.iter_mut().find(|a| {
        a.lane == c.lane
            && a.clip == c.clip
            && (a.pan - c.pan).abs() < 0.55
            && c.born.duration_since(a.born) < Duration::from_millis(c.lane.policy().1)
    }) {
        if c.rank > old.rank {
            *old = c
        }
        return;
    }
    let cap = c.lane.policy().0 * 2 + 1;
    let mut n = 0;
    let mut worst = None;
    for (i, a) in q.iter().enumerate() {
        if a.lane == c.lane {
            n += 1;
            if worst.is_none_or(|(_, r)| a.rank < r) {
                worst = Some((i, a.rank))
            }
        }
    }
    if n >= cap {
        let (idx, r) = worst.unwrap();
        if c.rank >= r {
            q[idx] = c
        }
    } else {
        q.push(c)
    }
}
#[derive(Resource, Asset, TypePath, Clone)]
pub struct Bus {
    bank: Arc<Vec<Vec<f32>>>,
    inbox: Arc<Mutex<Inbox>>,
}
impl Bus {
    pub fn load(root: &std::path::Path) -> Self {
        let bank = FILES
            .iter()
            .map(|name| {
                let bytes = std::fs::read(root.join("audio").join(name)).expect(name);
                let decoder = AudioSource {
                    bytes: bytes.into(),
                }
                .decoder();
                let step = decoder.sample_rate() as f32 / RATE as f32;
                let n = decoder.channels() as usize;
                let raw: Vec<_> = decoder.collect();
                let mono: Vec<f32> = raw
                    .chunks_exact(n)
                    .map(|s| s.iter().map(|&v| v as f32).sum::<f32>() / (n as f32 * 32768.))
                    .collect();
                let first = mono
                    .iter()
                    .position(|v| v.abs() > 0.002)
                    .expect(name)
                    .saturating_sub(60);
                let last = mono.iter().rposition(|v| v.abs() > 0.002).unwrap();
                let mono = &mono[first..=(last + 120).min(mono.len() - 1)];
                let peak = mono.iter().fold(0.32f32, |m, v| m.max(v.abs()));
                (0..(mono.len() as f32 / step) as usize)
                    .map(|i| {
                        let x = i as f32 * step;
                        let j = x as usize;
                        mono[j].lerp(mono[(j + 1).min(mono.len() - 1)], x.fract()) / peak
                    })
                    .collect()
            })
            .collect();
        Self {
            bank: Arc::new(bank),
            inbox: Arc::new(Mutex::new(Inbox {
                q: Vec::with_capacity(48),
                ..default()
            })),
        }
    }
    pub fn stats(&self) {
        let a = self.inbox.lock().unwrap();
        println!(
            "AUDIO submitted={} played={} peak={}",
            a.submitted, a.played, a.peak
        )
    }
}
pub fn setup(mut c: Commands, b: Res<Bus>, mut data: ResMut<Assets<Bus>>) {
    c.spawn(AudioPlayer(data.add(b.as_ref().clone())));
}
pub fn submit(mut g: ResMut<Match>, h: Res<menu::Hub>, bus: Res<Bus>, mut live: Local<bool>) {
    let active = h.page == 100 && !g.paused;
    let listener = g.actors[0].center();
    let mut a = bus.inbox.lock().unwrap();
    a.volume = if h.audio { h.volume as f32 * 0.1 } else { 0. };
    a.voices = h.voices;
    if active != *live || h.just_started || a.volume == 0. {
        a.reset = true;
        a.q.clear()
    }
    *live = active;
    let now = Instant::now();
    a.q.retain(|c| !c.stale(now));
    for mut c in g.events.sounds.0.drain(..) {
        a.submitted += 1;
        if a.volume > 0.
            && (active || c.lane == Notice)
            && (a.voices || c.lane != Radio)
            && !c.stale(now)
            && c.place(listener)
        {
            offer(&mut a.q, c)
        }
    }
}
struct Playing {
    cue: Cue,
    pos: usize,
    left: f32,
    right: f32,
    fade: bool,
}
pub struct Mixer {
    bus: Bus,
    pending: Vec<Cue>,
    active: Vec<Playing>,
    next: [usize; 6],
    recent: [usize; FILES.len()],
    frame: usize,
    buffer: [f32; BLOCK * 2],
    index: usize,
    volume: f32,
    duck: f32,
    played: u64,
    peak: usize,
}
impl Decodable for Bus {
    type DecoderItem = f32;
    type Decoder = Mixer;
    fn decoder(&self) -> Mixer {
        Mixer {
            bus: self.clone(),
            pending: Vec::with_capacity(48),
            active: Vec::with_capacity(16),
            next: [0; 6],
            recent: [0; FILES.len()],
            frame: 0,
            buffer: [0.; BLOCK * 2],
            index: BLOCK * 2,
            volume: 0.,
            duck: 1.,
            played: 0,
            peak: 0,
        }
    }
}
impl Mixer {
    fn render(&mut self) {
        let now = Instant::now();
        // Never wait on the game thread. No file reads, decoding or heap growth here.
        if let Ok(mut a) = self.bus.inbox.try_lock() {
            if a.reset {
                self.active.clear();
                self.pending.clear();
                self.next.fill(0);
                self.recent.fill(0);
                a.reset = false
            }
            self.volume = a.volume;
            if !a.voices {
                a.q.retain(|c| c.lane != Radio);
                self.active.retain(|p| p.cue.lane != Radio);
                self.pending.retain(|c| c.lane != Radio)
            }
            self.pending.retain(|c| !c.stale(now));
            for c in a.q.drain(..) {
                if !c.stale(now) {
                    offer(&mut self.pending, c)
                }
            }
            a.played = self.played;
            a.peak = self.peak;
        }
        self.pending.retain(|c| !c.stale(now));
        self.pending
            .sort_unstable_by_key(|c| (std::cmp::Reverse(c.rank), c.born));
        let mut counts = [0usize; 6];
        for v in &self.active {
            counts[v.cue.lane as usize] += 1
        }
        self.pending.retain(|c| {
            let l = c.lane as usize;
            let id = c.clip as usize;
            let (cap, gap, _, _) = c.lane.policy();
            if (c.lane != Own || c.clip == S_GunClick) && self.frame < self.recent[id] {
                return false;
            }
            if self.frame < self.next[l] {
                return true;
            }
            if counts[l] >= cap {
                if c.lane == Radio {
                    return true;
                }
                let weak = self
                    .active
                    .iter_mut()
                    .filter(|v| v.cue.lane == c.lane)
                    .min_by_key(|v| v.cue.rank - (v.pos * 140 / RATE) as i32)
                    .unwrap();
                if weak.cue.rank - (weak.pos * 140 / RATE) as i32 > c.rank {
                    return false;
                }
                // Fade the displaced voice over one block, admit its replacement next block.
                self.next[l] = self.frame + BLOCK;
                weak.fade = true;
                return true;
            }
            let pan = c.pan;
            self.active.push(Playing {
                cue: *c,
                fade: false,
                pos: 0,
                left: c.gain * (1. - pan).sqrt(),
                right: c.gain * (1. + pan).sqrt(),
            });
            self.played += 1;
            counts[l] += 1;
            let spacing = if c.lane == Gun && c.rank < 65 {
                gap + 23
            } else {
                gap
            };
            self.next[l] = self.frame + spacing as usize * RATE / 1000;
            self.recent[id] = self.frame
                + match c.clip {
                    S_GunClick => RATE / 4,
                    S_Fire | S_Missile => RATE / 2,
                    S_Jet | S_Heli => RATE * 2,
                    S_Radar | S_Smoke | S_Ice => RATE,
                    _ if c.lane == Gun => RATE / 16,
                    S_Heal => RATE / 3,
                    _ => gap as usize * RATE / 1000,
                };
            false
        });
        self.peak = self.peak.max(self.active.len());
        let target = if counts[Radio as usize] > 0 {
            0.39
        } else if counts[Notice as usize] > 0 {
            0.69
        } else {
            1.
        };
        self.duck += (target - self.duck) * if target < self.duck { 0.22 } else { 0.018 };
        self.buffer.fill(0.);
        self.active.retain_mut(|v| {
            let pcm = &self.bus.bank[v.cue.clip as usize];
            let gain = self.volume
                * match v.cue.lane {
                    Radio | Notice => 1.,
                    Own => 0.7 + 0.3 * self.duck,
                    _ => self.duck,
                };
            let stop = v.fade;
            for (i, pair) in self.buffer.chunks_exact_mut(2).enumerate() {
                if v.pos >= pcm.len() {
                    break;
                }
                let fade = if stop {
                    1. - i as f32 / BLOCK as f32
                } else {
                    1.
                };
                let x = pcm[v.pos] * gain * fade;
                pair[0] += x * v.left;
                pair[1] += x * v.right;
                v.pos += 1;
            }
            !stop && v.pos < pcm.len()
        });
        for v in &mut self.buffer {
            *v /= 1. + 0.55 * v.abs();
            *v = v.clamp(-0.97, 0.97)
        }
        self.frame += BLOCK;
        self.index = 0;
    }
}
impl Iterator for Mixer {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.index >= BLOCK * 2 {
            self.render()
        }
        let v = self.buffer[self.index];
        self.index += 1;
        Some(v)
    }
}
impl Source for Mixer {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE as u32
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_bus() -> Bus {
        Bus {
            bank: Arc::new(vec![vec![0.5; RATE]; FILES.len()]),
            inbox: Arc::new(Mutex::new(Inbox {
                volume: 1.,
                voices: true,
                ..default()
            })),
        }
    }
    fn send(b: &Bus, fx: &mut Effects) {
        let mut a = b.inbox.lock().unwrap();
        for mut c in fx.0.drain(..) {
            if c.place(Vec2::ZERO) {
                offer(&mut a.q, c)
            }
        }
    }
    #[test]
    fn crowded_audio() {
        let b = test_bus();
        let mut m = b.decoder();
        let mut e = Effects::default();
        for n in 0..200 {
            for i in 1..=128 {
                let p = Vec2::X * (i as f32 * 6.);
                e.gun(false, p, i % 40, true, false);
                e.blast(p);
                e.reflect(p)
            }
            e.gun(true, Vec2::ZERO, 1, true, false);
            e.radio(1, false);
            e.radio(2, true);
            e.capture();
            send(&b, &mut e);
            m.render();
            assert!(m.active.len() <= 16 && m.pending.len() <= 38);
            assert!(m.buffer.iter().all(|x| x.abs() <= 0.97));
            if n == 0 {
                assert!(m.active.iter().any(|v| v.cue.lane == Own));
                assert!(m
                    .active
                    .iter()
                    .any(|v| v.cue.lane == Gun && v.cue.at.unwrap().x == 6.));
                assert!(m.active.iter().any(|v| v.cue.clip == V_k2));
            }
        }
        assert!(m.peak >= 10);
        assert!(m.duck < 0.45);
    }
    #[test]
    fn expire_pan_and_reset() {
        let b = test_bus();
        let mut m = b.decoder();
        let mut e = Effects::default();
        e.gun(false, Vec2::X * 60., 2, true, false);
        e.0[0].born -= Duration::from_millis(90);
        e.gun(false, Vec2::X * 880., 1, true, false);
        send(&b, &mut e);
        m.render();
        assert_eq!(m.played, 0);
        e.gun(false, Vec2::X * -300., 1, true, false);
        send(&b, &mut e);
        m.render();
        assert!(m.buffer[0] > m.buffer[1] && m.buffer[1] > 0.);
        b.inbox.lock().unwrap().reset = true;
        m.render();
        assert!(m.buffer.iter().all(|&v| v == 0.));
    }
    #[test]
    fn incoming_and_voice_filter() {
        let b = test_bus();
        let mut m = b.decoder();
        let mut e = Effects::default();
        e.gun(false, Vec2::X * 130., 2, true, false);
        e.gun(false, Vec2::X * 160., 3, true, true);
        e.radio(1, true);
        send(&b, &mut e);
        b.inbox.lock().unwrap().voices = false;
        m.render();
        assert_eq!(m.active.len(), 1);
        assert_eq!(m.active[0].cue.clip, GUNS[3].0);
    }
    #[test]
    fn bank_decodes() {
        let b = Bus::load(std::path::Path::new("assets"));
        assert_eq!(b.bank.len(), 78);
        assert!(b
            .bank
            .iter()
            .all(|clip| clip.len() > 100 && clip.iter().any(|v| v.abs() > 0.05)));
    }
}
