use super::*;
fn shop_list(page: usize, cfg: Config) -> Vec<usize> {
    weapons(if page == 19 { cfg.role(0) } else { 9 })
}
use view::{rgb, CYAN, GOLD, INK, WHITE};
#[derive(Resource)]
pub struct Hub {
    pub page: usize,
    pub inspect: usize,
    pub inspect_results: bool,
    board: usize,
    scroll: usize,
    pub rows: [usize; 2],
    pub demo: bool,
    pub preview: bool,
    pub cfg: Config,
    pub dirty: bool,
    pub just_started: bool,
    pub waiting: bool,
    pub audio: bool,
    pub volume: u8,
    pub feedback: bool,
    pub voices: bool,
    pub radar: bool,
    pub quality: bool,
    pub settings: bool,
    pub dolls: bool,
    pub blood: u8,
    pub unlocked: usize,
    pub stage: usize,
    pub scene: usize,
    pub post: bool,
    pub wins: u32,
    pub kills: u32,
    pub notice: String,
}
fn save_path() -> std::path::PathBuf {
    std::env::current_exe()
        .unwrap()
        .with_file_name("sfh-progress.txt")
}
impl Hub {
    pub fn new() -> Self {
        let data = std::fs::read_to_string(save_path()).unwrap_or_default();
        let mut it = data
            .split_whitespace()
            .map(|s| s.parse::<u32>().unwrap_or_default());
        let unlocked = (it.next().unwrap_or(0) as usize).min(14);
        let mut hub = Self {
            page: 0,
            inspect: 8,
            inspect_results: false,
            board: 0,
            scroll: 0,
            rows: [0; 2],
            demo: false,
            preview: false,
            cfg: Config::default(),
            dirty: true,
            just_started: false,
            waiting: false,
            audio: true,
            voices: true,
            radar: true,
            volume: 8,
            feedback: true,
            quality: true,
            settings: false,
            dolls: true,
            blood: 2,
            unlocked,
            stage: unlocked,
            scene: 0,
            post: false,
            wins: it.next().unwrap_or(0),
            kills: it.next().unwrap_or(0),
            notice: String::new(),
        };
        if !cfg!(test) {
            if let Ok(v) = std::fs::read(save_path().with_file_name("sfh-options.bin")) {
                if let [1, audio, volume, voices, quality, feedback, radar, dolls, blood] = v[..] {
                    hub.audio = audio != 0;
                    hub.volume = volume.min(10);
                    hub.voices = voices != 0;
                    hub.quality = quality != 0;
                    hub.feedback = feedback != 0;
                    hub.radar = radar != 0;
                    hub.dolls = dolls != 0;
                    hub.blood = blood.min(2);
                }
            }
        }
        hub
    }
    pub fn save(&mut self) {
        if std::fs::write(
            save_path(),
            format!("{} {} {}", self.unlocked, self.wins, self.kills),
        )
        .is_err()
        {
            self.notice = "Progress could not be saved".into();
        }
    }
    fn launch(&mut self, g: &mut Match, r: &Rules, cfg: Config) {
        self.board = 0;
        self.inspect_results = false;
        *g = Match::new(r, cfg);
        g.blood = self.blood;
        self.page = 100;
        self.waiting = true;
        self.just_started = true;
        self.dirty = true;
    }
    fn finish(&mut self, g: &Match) {
        self.page = if let Some(n) = g.cfg.stage {
            self.stage = if g.winner == Some(0) {
                self.unlocked
            } else {
                n
            };
            49
        } else {
            9
        };
    }
    pub fn act(&mut self, id: usize, g: &mut Match, r: &Rules) {
        self.dirty = true;
        self.notice.clear();
        if matches!(id, 0 | 101 | 102 | 103 | 104 | 110) {
            self.settings = false;
        }
        let cfg = &mut self.cfg;
        match id {
            0 | 4 | 9 | 14 | 29 | 34 | 39 | 44 | 49 | 74 => self.page = id,
            19 | 24 => {
                self.page = id;
                self.inspect = if id == 19 { cfg.primary } else { cfg.secondary };
                let list = shop_list(id, *cfg);
                self.scroll = list
                    .iter()
                    .position(|&k| k == self.inspect)
                    .unwrap_or(0)
                    .min(list.len() - 3);
            }
            900 | 901 => {
                self.board = if id == 900 {
                    self.board.saturating_sub(12)
                } else {
                    (self.board + 12).min((g.actors.len() - 1) / 12 * 12)
                };
                self.inspect_results = g.winner.is_some();
            }
            902 => self.inspect_results = !self.inspect_results,
            350 => self.scroll = self.scroll.saturating_sub(1),
            351 => self.scroll = (self.scroll + 1).min(shop_list(self.page, *cfg).len() - 3),
            352 => {
                if self.page == 19 {
                    cfg.primary = self.inspect
                } else {
                    cfg.secondary = self.inspect
                }
                cfg.slot = self.inspect;
                self.page = 14;
            }
            353 => self.page = 34,
            400..=465 => self.inspect = id - 400,
            470..=474 => {
                cfg.reward = id - 470;
                cfg.streaks = cfg.reward != 0;
            }
            480..=484 => {
                cfg.outfit = id - 480;
                if cfg.mode >= 2 {
                    cfg.set_color(cfg.side, cfg.outfit);
                }
            }
            500..=501 => {
                if !cfg.add_bot(id - 500) {
                    self.notice = "Player limit reached".into();
                }
            }
            502..=503 => {
                let team = id - 502;
                if let Some(i) = (1..cfg.count)
                    .rev()
                    .find(|&i| cfg.mode < 2 || (cfg.team(i) == team))
                {
                    cfg.remove_bot(i);
                }
            }
            504..=505 => {
                let t = id - 504;
                cfg.set_color(t, (cfg.dyes[t] + 1) % 5);
            }
            506..=507 => cfg.join(id - 506),
            510 => cfg.join(1 - cfg.side),
            520..=569 | 2000..=2127 => {
                let i = if id >= 2000 { id - 2000 } else { id - 520 };
                if i == 0 {
                    self.page = 14;
                } else if i < cfg.count {
                    let next = (cfg.role(i) + 1) % 4;
                    if cfg.class != 0 {
                        cfg.skin = cfg.role(0);
                        cfg.bots[1..cfg.count].fill(cfg.class - 1);
                    }
                    cfg.class = 0;
                    cfg.bots[i] = next;
                }
            }
            600..=649 => cfg.remove_bot(id - 600),
            2200..=2327 => cfg.remove_bot(id - 2200),

            101 => {
                if cfg.count < 2 || cfg.mode >= 2 && cfg.count <= cfg.allies + 1 {
                    self.notice = "Add an opponent to start".into();
                    return;
                }
                let settings = *cfg;
                self.launch(g, r, settings)
            }
            102 => {
                let settings = g.cfg;
                self.launch(g, r, settings)
            }
            103 => self.finish(g),
            104 if g.winner.is_none() => {
                g.paused = !g.paused;
                self.just_started = !g.paused;
            }
            110 if g.winner.is_none() => {
                g.paused = false;
                self.just_started = true;
            }

            105 => {
                self.audio = !self.audio;
                if self.audio && self.volume == 0 {
                    self.volume = 1;
                }
            }
            117 => self.voices = !self.voices,
            118 => self.radar = !self.radar,
            120..=130 => {
                self.volume = (id - 120) as u8;
                self.audio = self.volume > 0;
            }
            1050 => {
                self.audio = true;
                self.volume = 8;
                self.voices = true;
                self.quality = true;
                self.feedback = true;
                self.radar = true;
                self.dolls = true;
                self.blood = 2;
                g.blood = 2;
            }
            111 => {
                self.blood = (self.blood + 1) % 3;
                g.blood = self.blood;
            }
            112 => self.settings = !self.settings,
            113 => self.feedback = !self.feedback,
            114 => self.quality = !self.quality,
            115 => {
                self.volume = self.volume.saturating_sub(1);
                if self.volume == 0 {
                    self.audio = false;
                }
            }
            116 => {
                self.volume = (self.volume + 1).min(10);
                self.audio = true
            }
            106 => self.dolls = !self.dolls,
            107 => {
                self.scene = 0;
                self.post = false;
                if STAGES[self.stage].pre.is_empty() {
                    self.launch(g, r, self.cfg.mission(self.stage));
                } else {
                    self.page = 80;
                }
            }
            108 => {
                let n = self.stage;
                let seq = if self.post {
                    STAGES[n].post
                } else {
                    STAGES[n].pre
                };
                if self.scene + 1 < seq.len() {
                    self.scene += 1;
                } else if self.post {
                    self.finish(g);
                } else {
                    self.launch(g, r, self.cfg.mission(n));
                }
            }
            109 => self.scene = self.scene.saturating_sub(1),
            110 => {
                if let Some(n) = g.cfg.stage {
                    if g.winner == Some(0) && !STAGES[n].post.is_empty() {
                        self.stage = n;
                        self.page = 80;
                        self.post = true;
                        self.scene = 0;
                    } else {
                        self.finish(g)
                    }
                } else {
                    self.finish(g)
                }
            }
            200..=204 => {
                cfg.mode = id - 200;
                cfg.goal = [10, 10, 25, 3, 50][cfg.mode];
            }
            210..=235 => {
                let plus = id % 2 == 1;
                let cycle = |x: usize, n: usize| if plus { (x + 1) % n } else { (x + n - 1) % n };
                match (id - 210) / 2 {
                    0 => {
                        let old = cfg.map;
                        cfg.map = cycle(old, 14);
                        if !cfg.custom_colors && cfg.map == 10 && cfg.dyes == [1, 2] {
                            cfg.dyes = [2, 1]
                        } else if !cfg.custom_colors && old == 10 && cfg.dyes == [2, 1] {
                            cfg.dyes = [1, 2]
                        }
                    }
                    1 => {
                        let scores = GOALS[cfg.mode];
                        cfg.goal = scores[cycle(
                            scores.iter().position(|&x| x == cfg.goal).unwrap_or(0),
                            scores.len(),
                        )];
                    }
                    2 => cfg.class = cycle(cfg.class, 5),
                    3 => cfg.skills = !cfg.skills,
                    4 => cfg.streaks = !cfg.streaks,
                    5 => cfg.modifier = cycle(cfg.modifier, 6),
                    6 => {
                        cfg.limit = if plus {
                            (cfg.limit + 1).min(MAX_PLAYERS)
                        } else {
                            cfg.limit.saturating_sub(1).max(2)
                        };
                        while cfg.count > cfg.limit {
                            let i = if cfg.allies > 0 && cfg.count - cfg.allies <= 2 {
                                cfg.allies
                            } else {
                                cfg.count - 1
                            };
                            cfg.remove_bot(i);
                        }
                    }
                    7 => cfg.join(1 - cfg.side),
                    8 => cfg.difficulty = cycle(cfg.difficulty, 5),
                    9 => cfg.skin = cycle(cfg.skin, 4),
                    10 => cfg.skill = cycle(cfg.skill, 5),
                    11 => {
                        let list = weapons(cfg.role(0));
                        let k = list.iter().position(|&j| j == cfg.primary).unwrap_or(0);
                        cfg.primary = list[cycle(k, list.len())];
                        cfg.slot = cfg.primary;
                    }
                    _ => {}
                }
            }
            300..=314 if id - 300 <= self.unlocked => self.stage = id - 300,
            320..=323 => {
                cfg.skin = id - 320;
                cfg.class = 0;
            }
            330..=338 => self.inspect = id - 330,
            340..=344 => {
                cfg.skill = id - 340;
                cfg.skills = cfg.skill != 0;
            }
            _ => {}
        }
        if matches!(id,105|106|111|113..=118|120..=130|1050) && !cfg!(test) && !self.preview {
            let bytes = [
                1,
                self.audio as u8,
                self.volume,
                self.voices as u8,
                self.quality as u8,
                self.feedback as u8,
                self.radar as u8,
                self.dolls as u8,
                self.blood,
            ];
            if std::fs::write(save_path().with_file_name("sfh-options.bin"), bytes).is_err() {
                self.notice = "Could not save options".into();
            }
        }
        self.cfg.normalize();
        for t in 0..2 {
            let max = self.cfg.column(t).len().saturating_sub(6);
            self.rows[t] = if id == 500 + t {
                max
            } else {
                self.rows[t].min(max)
            };
        }
    }
}
#[derive(Component)]
pub struct Page;
#[derive(Component)]
pub struct Button(pub usize, Vec2, Vec2, Color);
pub fn input(
    mut hub: ResMut<Hub>,
    mut game: ResMut<Match>,
    r: Res<Rules>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    w: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(&Button, &mut Sprite)>,
    mut wheel: EventReader<bevy::input::mouse::MouseWheel>,
) {
    let h = &mut *hub;
    if h.waiting {
        return;
    }
    h.just_started = false;
    if h.preview {
        if h.page == 9 && std::env::args().nth(2).as_deref() == Some("hover") {
            for (b, mut sprite) in &mut buttons {
                sprite.color = button_color(b, Some(Vec2::new(677., 520.)));
            }
        }
        return;
    }
    let Ok(win) = w.get_single() else { return };
    if h.page == 100 && !win.focused && !game.paused && game.winner.is_none() {
        game.paused = true;
        h.dirty = true;
    }
    let pos = cursor_offset(win).map(|p| p + Vec2::new(400., 300.));
    let mut action = None;
    if (h.page == 39 || (h.page == 100 && h.settings)) && mouse.pressed(MouseButton::Left) {
        if let Some(p) = pos.filter(|p| (p.y - 215.).abs() < 12. && (185.0..304.).contains(&p.x)) {
            let n = 1 + ((p.x - 185.) / 11.9).floor() as usize;
            if n != h.volume as usize || !h.audio {
                action = Some(120 + n.min(10));
            }
        }
    }
    let column = pos
        .filter(|p| (338.0..742.).contains(&p.x) && (287.0..413.).contains(&p.y))
        .map(|p| (p.x >= 539.) as usize);
    if let (9, Some(t), Some(p)) = (h.page, column, pos) {
        if mouse.pressed(MouseButton::Left) && p.x > 529. + t as f32 * 202. {
            let max = h.cfg.column(t).len().saturating_sub(6);
            h.rows[t] = (((p.y - 297.) / 106.).clamp(0., 1.) * max as f32).round() as usize;
            h.dirty = true;
        }
    }
    for ev in wheel.read() {
        if h.page == 100 && (game.paused || game.winner.is_some()) && !h.settings {
            let last = game.actors.len().saturating_sub(12);
            h.board = if ev.y > 0. {
                h.board.saturating_sub(3)
            } else {
                (h.board + 3).min(last)
            };
            h.inspect_results = game.winner.is_some();
            h.dirty = true;
        }
        if let (9, Some(t)) = (h.page, column) {
            let max = h.cfg.column(t).len().saturating_sub(6);
            h.rows[t] = if ev.y > 0. {
                h.rows[t].saturating_sub(1)
            } else {
                (h.rows[t] + 1).min(max)
            };
            h.dirty = true;
        }
        if matches!(h.page, 19 | 24) && ev.y != 0. {
            action = Some(if ev.y > 0. { 350 } else { 351 });
        }
    }
    if matches!(h.page, 19 | 24) && mouse.pressed(MouseButton::Left) {
        if let Some(p) = pos.filter(|p| (p.x - 285.).abs() < 12. && (206.0..501.).contains(&p.y)) {
            let index = (((p.y - 221.) / 264.).clamp(0., 1.)
                * (shop_list(h.page, h.cfg).len() - 3) as f32)
                .round() as usize;
            if index != h.scroll {
                h.scroll = index;
                h.dirty = true;
            }
        }
    }
    for (b, mut s) in &mut buttons {
        let hover = pos.is_some_and(|p| (p - b.1).abs().cmple(b.2 * 0.5).all());
        s.color = button_color(b, pos);
        if hover && mouse.just_pressed(MouseButton::Left) {
            action = Some(b.0);
        }
    }
    if keys.just_pressed(KeyCode::Escape)
        || h.page == 100 && game.winner.is_none() && keys.just_pressed(KeyCode::KeyP)
    {
        action = Some(match h.page {
            100 if game.winner.is_some() => 110,
            100 if h.settings => 112,
            100 => 104,
            19 | 24 | 29 | 34 => 14,
            80 => 49,
            _ => 0,
        });
    }
    if h.page == 100 && game.paused && !h.settings && game.winner.is_none() {
        if keys.just_pressed(KeyCode::KeyR) {
            action = Some(102);
        }
        if keys.just_pressed(KeyCode::KeyM) {
            action = Some(103);
        }
        if keys.just_pressed(KeyCode::KeyH) {
            action = Some(0);
        }
    }
    if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))
        && !keys.pressed(KeyCode::AltLeft)
        && !keys.pressed(KeyCode::AltRight)
    {
        action = match h.page {
            0 => Some(4),
            4 => Some(9),
            9 => Some(101),
            19 | 24 => Some(352),
            49 => Some(107),
            80 => Some(108),
            100 if game.winner.is_some() => Some(110),
            100 if h.settings => Some(112),
            100 if game.paused => Some(110),
            _ => None,
        };
    }
    if h.page != 100 && h.page != 80 {
        if keys.just_pressed(KeyCode::KeyQ) {
            action = Some(229)
        }
        if keys.just_pressed(KeyCode::KeyE) {
            action = Some(231)
        }
        if keys.just_pressed(KeyCode::KeyC) {
            action = Some(49)
        }
        if keys.just_pressed(KeyCode::KeyM) {
            action = Some(9)
        }
    }
    if let Some(id) = action {
        h.act(id, &mut game, &r);
        if !matches!(id, 350 | 351) {
            game.events.sounds.menu(!h.notice.is_empty());
        }
    }
}

struct Canvas<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    assets: &'a AssetServer,
}
impl Canvas<'_, '_, '_> {
    fn pos(x: f32, y: f32, z: f32) -> Transform {
        Transform::from_xyz(x - 400., 300. - y, z)
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, col: Color) {
        self.c.spawn((
            Page,
            Sprite::from_color(col, Vec2::new(w, h)),
            Self::pos(x, y, z),
        ));
    }
    fn pic(&mut self, path: String, x: f32, y: f32, w: f32, h: f32, z: f32) {
        self.c.spawn((
            Page,
            Sprite {
                image: self.assets.load(path),
                custom_size: Some(Vec2::new(w, h)),
                ..default()
            },
            Self::pos(x, y, z),
        ));
    }
    fn gun(&mut self, slot: usize, x: f32, y: f32, w: f32) {
        self.pic(format!("ui/icon{slot}.png"), x, y, w, w * 112. / 384., 38.);
    }
    fn text(&mut self, x: f32, y: f32, size: f32, col: u32, label: impl Into<String>) {
        self.c.spawn((
            Page,
            Text2d::new(label),
            TextFont {
                font: self
                    .assets
                    .load(if size < 15. { "book.ttf" } else { "title.ttf" }),
                font_size: size * 0.85,
                ..default()
            },
            TextColor(rgb(col)),
            Self::pos(x, y, 39.),
        ));
    }
    fn btn(&mut self, id: usize, x: f32, y: f32, w: f32, h: f32, label: &str, sel: bool) {
        let color = if label.is_empty() {
            Color::NONE
        } else if sel {
            rgb(0x17617a)
        } else {
            rgb(0x1c2731)
        };
        self.c.spawn((
            Page,
            Button(id, Vec2::new(x, y), Vec2::new(w, h), color),
            Sprite::from_color(color, Vec2::new(w, h)),
            Self::pos(x, y, 37.),
        ));
        if !label.is_empty() {
            self.text(
                x,
                y,
                if h < 26. { 13. } else { 15. },
                if sel { GOLD } else { WHITE },
                label,
            );
        }
    }
    fn cycle(&mut self, n: usize, x: f32, y: f32, w: f32, label: &str) {
        self.btn(210 + n * 2, x - w / 2. + 12., y, 24., 23., "<", false);
        self.btn(211 + n * 2, x + w / 2. - 12., y, 24., 23., ">", false);
        self.text(x, y, 13., CYAN, label);
    }
    fn scoreboard(&mut self, h: &Hub, g: &Match) {
        let end = g.winner.is_some();
        let own = g.stats[0].team;
        let win = g.winner == Some(own);
        let teams = g.cfg.mode >= 2;
        self.pic("fx/r1541_14.png".into(), 400., 300., 800., 600., 32.);
        self.text(
            400.,
            76.,
            40.,
            if !end {
                WHITE
            } else if win {
                0xccffff
            } else {
                0xffcc99
            },
            if !end {
                "Paused"
            } else if win {
                "Victory"
            } else {
                "Defeat"
            },
        );
        self.text(
            400.,
            110.,
            14.,
            WHITE,
            format!("{}     /     {}", MAPS[g.cfg.map], MODES[g.cfg.mode]),
        );
        let mut order: Vec<_> = (0..g.actors.len()).collect();
        order.sort_by_key(|&i| {
            (
                -g.personal[i],
                std::cmp::Reverse(g.stats[i].kills),
                g.deaths[i],
                i,
            )
        });
        let best = order[0];
        let mvp = g.stats[best].kills > 0 || g.personal[best] > 0;
        if teams {
            order.sort_by_key(|&i| (std::cmp::Reverse(g.score[g.stats[i].team]), g.stats[i].team));
        }
        let name = |i: usize| {
            if i == 0 {
                "YOU".into()
            } else {
                format!("CPU {:02}", i)
            }
        };
        for (x, s) in [
            (195., "Player"),
            (296., "Score"),
            (351., "Kills"),
            (407., "Deaths"),
        ] {
            self.text(x, 143., 13., WHITE, s);
        }
        for (row, &i) in order.iter().skip(h.board).take(12).enumerate() {
            let s = &g.stats[i];
            let a = &g.actors[i];
            let y = 165. + 20. * row as f32;
            let frame = match (teams, s.team, i == 0) {
                (false, _, true) => 4,
                (false, _, false) => 11,
                (true, 0, true) => 20,
                (true, 0, false) => 28,
                (_, _, true) => 44,
                _ => 36,
            };
            self.pic(format!("fx/r1556_{frame}.png"), 300., y, 316., 21., 34.);
            self.rect(148., y, 5., 16., 35., rgb(g.bar_color(i)));
            self.pic(
                format!("fx/r682_{}.png", [0, 1, 3, 2][a.skin]),
                162.,
                y,
                15.,
                15.,
                37.,
            );
            let ink = if i == 0 { INK } else { WHITE };
            self.text(208., y, 13., ink, name(i));
            self.text(296., y, 13., ink, g.personal[i].to_string());
            self.text(351., y, 13., ink, s.kills.to_string());
            self.text(407., y, 13., ink, g.deaths[i].to_string());
            if a.hp == 0 {
                self.pic("fx/r682_4.png".into(), 443., y, 16., 16., 37.);
            }
            if mvp && i == best {
                self.pic("fx/r682_8.png".into(), 254., y, 16., 16., 37.);
            }
        }
        self.text(
            300.,
            424.,
            13.,
            WHITE,
            format!(
                "{} - {}   /   {}",
                h.board + 1,
                (h.board + 12).min(order.len()),
                order.len()
            ),
        );
        if order.len() > 12 {
            self.btn(900, 190., 424., 68., 23., "< Prev", false);
            self.btn(901, 410., 424., 68., 23., "Next >", false);
        }
        self.text(565., 147., 13., GOLD, "Match Score");
        let opponent = if teams {
            1 - own
        } else {
            order.iter().copied().find(|&i| i != 0).unwrap_or(1)
        };
        for (k, t) in [own, opponent].into_iter().enumerate() {
            let y = 171. + 36. * k as f32;
            let tint = if teams {
                COLORS[g.cfg.dyes[t]]
            } else if k == 0 {
                CYAN
            } else {
                GOLD
            };
            let label = if teams {
                NAMES[g.cfg.dyes[t]].to_string()
            } else {
                name(t)
            };
            self.text(
                565.,
                y,
                13.,
                WHITE,
                format!("{}   {} / {}", label, g.score[t], g.cfg.goal),
            );
            let w = 144. * (g.score[t] as f32 / g.cfg.goal.max(1) as f32).min(1.);
            self.rect(565., y + 12., 144., 6., 34., rgb(0x36393b));
            if w > 0. {
                self.rect(493. + w * 0.5, y + 12., w, 6., 35., rgb(tint));
            }
        }
        self.pic("fx/r682_8.png".into(), 514., 285., 38., 38., 37.);
        self.text(585., 263., 16., GOLD, "MVP");
        self.text(
            585.,
            287.,
            14.,
            WHITE,
            if mvp { name(best) } else { "--".into() },
        );
        self.text(
            565.,
            319.,
            12.,
            WHITE,
            if mvp {
                format!("{} kills   {} deaths", g.stats[best].kills, g.deaths[best])
            } else {
                "No score yet".into()
            },
        );
        if end {
            self.btn(
                902,
                565.,
                372.,
                151.,
                31.,
                if h.inspect_results {
                    "Resume timer"
                } else {
                    "View results"
                },
                false,
            );
        } else {
            self.btn(112, 565., 372., 151., 31., "Options", false);
        }
        self.btn(0, 565., 412., 151., 27., "Home", false);
        self.btn(
            110,
            226.,
            468.,
            160.,
            31.,
            if end { "Continue" } else { "Resume" },
            true,
        );
        self.btn(
            102,
            400.,
            468.,
            158.,
            31.,
            if end { "Rematch" } else { "Restart" },
            false,
        );
        self.btn(
            103,
            568.,
            468.,
            150.,
            31.,
            if g.cfg.stage.is_some() {
                "Campaign"
            } else {
                "Match Setup"
            },
            false,
        );
    }
    fn options(&mut self, h: &Hub) {
        // Keep the original frame, credits and title. Cover the baked Flash checkboxes.
        self.rect(264.5, 357., 255., 362., 34., rgb(0x101a22));
        for row in 0..50 {
            let inset = 49. - row as f32;
            self.rect(
                264.5 + inset * 0.5,
                126.5 + row as f32,
                255. - inset,
                1.02,
                34.,
                rgb(0x101a22),
            );
        }
        self.rect(285., 142., 185., 1., 35., rgb(0x436170));
        self.rect(265., 267., 222., 1., 35., rgb(0x436170));
        self.rect(265., 480., 222., 1., 35., rgb(0x436170));
        let toggle = |on| if on { "ON" } else { "OFF" };
        for (idx, (label, id, value, on)) in [
            ("Sound", 105, toggle(h.audio), h.audio),
            ("Voices", 117, toggle(h.voices), h.voices),
            (
                "Graphics",
                114,
                if h.quality { "4x MSAA" } else { "No AA" },
                h.quality,
            ),
            ("Hit feedback", 113, toggle(h.feedback), h.feedback),
            ("Radar", 118, toggle(h.radar), h.radar),
            ("Ragdolls", 106, toggle(h.dolls), h.dolls),
            (
                "Blood",
                111,
                ["OFF", "LOW", "HIGH"][h.blood as usize],
                h.blood > 0,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = [181., 249., 314., 350., 386., 422., 458.][idx];
            self.text(211., y, 14., WHITE, label);
            self.btn(id, 328., y, 96., 28., value, on);
        }
        self.text(266., 156., 14., GOLD, "AUDIO");
        self.text(266., 284., 14., GOLD, "DISPLAY & EFFECTS");
        self.btn(115, 169., 215., 24., 24., "-", false);
        self.btn(116, 317., 215., 24., 24., "+", false);
        for k in 0..10 {
            let x = 191. + k as f32 * 11.9;
            self.rect(
                x,
                215.,
                9.,
                13.,
                36.,
                rgb(if k < h.volume as usize && h.audio {
                    0x78d5ef
                } else {
                    0x34424f
                }),
            );
            self.btn(121 + k, x, 215., 11.9, 24., "", false);
        }
        self.text(
            354.,
            215.,
            13.,
            WHITE,
            if h.audio {
                format!("{}%", 10 * h.volume)
            } else {
                "MUTE".into()
            },
        );
        self.btn(1050, 265., 507., 181., 28., "Restore defaults", false);
    }
    fn preview(&mut self, map: usize, x: f32, y: f32) {
        self.pic(format!("maps/card{map}.png"), x, y, 390., 105., 35.);
        self.text(x, y + 41., 14., WHITE, MAPS[map]);
    }
}
pub fn draw(
    mut commands: Commands,
    mut hub: ResMut<Hub>,
    g: Res<Match>,
    r: Res<Rules>,
    assets: Res<AssetServer>,
    old: Query<Entity, With<Page>>,
) {
    if hub.waiting || !hub.dirty {
        return;
    }
    // Keep the previous page intact while its replacement reaches the renderer.
    let page = hub.page;
    if page != 100 && page != 0 && !hub.preview {
        let image = match page {
            14 | 19 | 24 => format!("ui/shop{page}.png"),
            80 => {
                let s = &STAGES[hub.stage];
                let seq = if hub.post { s.post } else { s.pre };
                format!("ui/scene{}.png", seq[hub.scene])
            }
            _ => format!("ui/{page}.png"),
        };
        let handle: Handle<Image> = assets.load(image);
        if matches!(
            assets.load_state(handle.id()),
            bevy::asset::LoadState::Loading
        ) {
            return;
        }
    }
    hub.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let h = &*hub;
    let cfg = h.cfg;
    let mut d = Canvas {
        c: &mut commands,
        assets: &assets,
    };
    let page = h.page;
    if page == 100 {
        if g.paused || g.winner.is_some() {
            d.rect(
                400.,
                300.,
                1060.,
                600.,
                30.,
                Color::srgba(0.01, 0.02, 0.04, 0.67),
            );
            if h.settings {
                d.rect(
                    400.,
                    300.,
                    576.,
                    564.,
                    32.,
                    Color::srgba(0.02, 0.04, 0.06, 0.93),
                );
                d.c.spawn((
                    Page,
                    Sprite {
                        image: assets.load("ui/39.png"),
                        rect: Some(Rect::new(130., 30., 670., 540.)),
                        custom_size: Some(Vec2::new(540., 510.)),
                        ..default()
                    },
                    Canvas::pos(400., 285., 33.),
                ));
                if !h.notice.is_empty() {
                    d.text(400., 109., 13., GOLD, h.notice.clone());
                }
                d.options(h);
                d.btn(112, 400., 560., 220., 30., "Back to Pause", true);
                return;
            }
            d.scoreboard(h, &g);
        }
        return;
    }
    d.rect(400., 300., 1060., 600., 25., rgb(0x090f17));
    if page == 80 {
        let s = &STAGES[h.stage];
        let seq = if h.post { s.post } else { s.pre };
        d.pic(
            format!("ui/scene{}.png", seq[h.scene]),
            400.,
            300.,
            800.,
            600.,
            30.,
        );
        d.rect(400., 21., 800., 42., 34., rgb(0x080b0e));
        d.text(400., 22., 18., GOLD, s.title);
        d.rect(400., 575., 800., 50., 34., rgb(0x080b0e));
        if h.scene > 0 {
            d.btn(109, 80., 574., 140., 34., "Previous", false);
        }
        d.btn(
            108,
            715.,
            574.,
            150.,
            34.,
            if h.scene + 1 < seq.len() {
                "Next"
            } else if h.post {
                "Continue"
            } else {
                "Start Game"
            },
            true,
        );
        return;
    }
    d.pic(
        format!("maps/{}.png", if page <= 4 { 764 } else { 774 }),
        400.,
        300.,
        1262.,
        600.,
        27.,
    );
    d.rect(
        400.,
        300.,
        1060.,
        600.,
        28.,
        Color::srgba(0., 0., 0., if page <= 4 { 0.05 } else { 0.38 }),
    );
    d.pic(
        if matches!(page, 14 | 19 | 24) {
            format!("ui/shop{page}.png")
        } else {
            format!("ui/{page}.png")
        },
        400.,
        300.,
        800.,
        600.,
        29.,
    );
    for (id, x, w) in [
        (4, 122., 106.),
        (14, 255., 150.),
        (39, 411., 142.),
        (44, 555., 142.),
        (74, 680., 94.),
    ] {
        d.btn(id, x, 582., w, 28., "", false);
    }
    if page > 4 {
        d.btn(0, -65., 42., 97., 32., "Home", false);
    }
    let panel = rgb(0x101a24);
    let cl = if cfg.class == 0 {
        cfg.skin
    } else {
        cfg.class - 1
    };
    match page {
        0 | 4 => {
            d.rect(633., 534., 232., 34., 32., panel);
            d.text(630., 535., 16., WHITE, "Player");
            if page == 4 {
                d.rect(637., 304., 292., 228., 32., panel);
                d.text(637., 226., 22., GOLD, "QUICK MATCH");
                d.text(
                    637.,
                    287.,
                    16.,
                    WHITE,
                    "Build a local battle\nChoose teams, map, skills\nand victory conditions.",
                );
                d.btn(9, 637., 369., 222., 39., "Quick Match", true);
                d.btn(49, 164., 457., 180., 32., "", false);
                d.btn(9, 164., 534., 180., 32., "", false);
                d.rect(165., 495., 187., 36., 34., rgb(INK));
                d.text(165., 495., 14., 0x919caa, "Challenges  /  Later");
            } else {
                d.btn(9, 132., 521., 185., 40., "Quick Match", true);
                d.btn(49, 132., 476., 185., 35., "Campaign", false);
            }
        }
        9 => {
            d.rect(179., 343., 262., 390., 32., panel);
            d.rect(540., 328., 418., 356., 32., panel);
            d.text(179., 164., 18., GOLD, MODES[cfg.mode]);
            for (j, frame) in [4, 8, 5, 6, 7].into_iter().enumerate() {
                let x = 83. + 48. * j as f32;
                if cfg.mode == j {
                    d.rect(x, 197., 44., 43., 34., rgb(GOLD));
                }
                d.rect(
                    x,
                    197.,
                    42.,
                    41.,
                    35.,
                    rgb(if cfg.mode == j { 0x20556b } else { 0x1e303f }),
                );
                d.btn(200 + j, x, 197., 44., 43., "", false);
                d.pic(format!("ui/mode{frame}.png"), x, 197., 51., 51., 38.);
            }
            d.text(
                179.,
                233.,
                12.,
                WHITE,
                [
                    "Every player for themselves",
                    "Kill the boss to become it",
                    "Fight for your team",
                    "Steal their flag and return",
                    "Hold zones to earn points",
                ][cfg.mode],
            );
            let opt = |v| if v { "On" } else { "Off" };
            for (n, (key, value)) in [
                ("Goal", cfg.goal.to_string()),
                (
                    "Soldiers",
                    ["All", "Assassin", "Medic", "Tank", "Commando"][cfg.class].into(),
                ),
                ("Skills", opt(cfg.skills).into()),
                ("Streaks", opt(cfg.streaks).into()),
                (
                    "Modifier",
                    [
                        "Normal",
                        "Sky9",
                        "Pack Mule",
                        "Bottomless",
                        "Party Time",
                        "Tin Man",
                    ][cfg.modifier]
                        .into(),
                ),
                ("Max Players", cfg.limit.to_string()),
                (
                    "Your side",
                    if cfg.mode < 2 {
                        "Solo".into()
                    } else {
                        ["Left", "Right"][cfg.side].into()
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 274. + 35. * n as f32;
                d.rect(179., y, 250., 28., 34., rgb(0x15222d));
                d.text(99., y, 14., WHITE, key);
                d.cycle(n + 1, 225., y, 153., &value);
            }
            d.btn(14, 179., 517., 227., 30., "Edit Soldier", false);
            d.preview(cfg.map, 540., 206.);
            d.btn(210, 370., 206., 48., 80., "", false);
            d.btn(211, 710., 206., 48., 80., "", false);
            d.teams(cfg, h.rows);
            d.text(389., 441., 13., WHITE, "Difficulty");
            d.cycle(
                8,
                602.,
                441.,
                220.,
                ["Very Easy", "Easy", "Medium", "Hard", "Insane"][cfg.difficulty],
            );
            d.rect(410., 475., 103., 30., 34., rgb(0x90a7ad));
            d.btn(14, 410., 475., 103., 30., "", false);
            d.gun(cfg.slot, 410., 475., 94.);
            d.text(
                588.,
                475.,
                13.,
                WHITE,
                format!(
                    "{}  /  {}",
                    r.guns[cfg.slot].name,
                    if cfg.skills {
                        SKILLS[cl][cfg.skill]
                    } else {
                        "No Skills"
                    }
                ),
            );
            d.btn(4, 376., 520., 93., 36., "", false);
            d.btn(101, 677., 520., 169., 36., "START GAME", true);
        }
        49 => {
            let s = &STAGES[h.stage];
            d.rect(179., 352., 254., 364., 32., panel);
            d.rect(539., 328., 418., 354., 32., panel);
            for (i, m) in STAGES.iter().enumerate() {
                d.btn(
                    300 + i,
                    179.,
                    185. + 23.8 * i as f32,
                    247.,
                    22.,
                    &format!(
                        "{:02}  {}",
                        i + 1,
                        if i <= h.unlocked { m.title } else { "Locked" }
                    ),
                    h.stage == i,
                );
            }
            d.preview(s.map, 540., 208.);
            d.text(540., 279., 19., GOLD, s.title);
            let mut msg = String::new();
            let mut len = 0;
            for word in s.desc.split_whitespace() {
                if len + word.len() > 45 {
                    msg.push('\n');
                    len = 0;
                }
                msg.push_str(word);
                msg.push(' ');
                len += word.len() + 1;
            }
            d.text(540., 358., 14., WHITE, msg);
            d.text(
                540.,
                446.,
                16.,
                CYAN,
                format!("{}    /    {}", MODES[s.mode], s.goal),
            );
            d.btn(4, 370., 520., 90., 37., "", false);
            d.btn(107, 680., 520., 158., 37., "START GAME", true);
        }
        14 => d.loadout(h, &r, cl),
        19 | 24 => d.shop(h, &r),
        29 | 34 => {
            let passive = page == 29;
            d.rect(400., 334., 690., 415., 32., panel);
            for j in 0..5 {
                let (name, frame, n) = if passive {
                    (SKILLS[cl][j], TRAITS[cl][j], 0)
                } else {
                    REWARDS[cl][j]
                };
                let y = 174. + 76. * j as f32;
                d.btn(
                    if passive { 340 + j } else { 470 + j },
                    211.,
                    y,
                    280.,
                    70.,
                    " ",
                    if passive {
                        j == cfg.skill
                    } else {
                        j == cfg.reward
                    },
                );
                d.pic(format!("ui/s759_{frame}.png"), 122., y, 100., 47., 38.);
                d.text(252., y, 14., WHITE, name);
                if n > 0 {
                    d.text(
                        251.,
                        y + 19.,
                        11.,
                        GOLD,
                        format!(
                            "{} kills",
                            n - ((cl == 1 && cfg.skill == 3 && cfg.skills) as u8)
                        ),
                    );
                }
            }
            let j = if passive { cfg.skill } else { cfg.reward };
            let (name, frame, _) = if passive {
                (SKILLS[cl][j], TRAITS[cl][j], 0)
            } else {
                REWARDS[cl][j]
            };
            d.text(548., 205., 19., GOLD, name);
            d.pic(format!("ui/s759_{frame}.png"), 548., 283., 200., 93., 38.);
            d.text(
                548.,
                363.,
                13.,
                WHITE,
                if passive {
                    skill_desc(cl, j)
                } else {
                    reward_desc(frame)
                },
            );
            if !passive {
                d.text(548., 403., 13., CYAN, "Press E when ready");
            }
            d.btn(14, 548., 474., 173., 36., "Back", true);
        }
        39 => d.options(h),
        44 => {
            d.rect(400., 338., 530., 408., 32., panel);
            d.text(400., 174., 20., GOLD, "CAREER");
            for (row, (key, value)) in [
                ("Victories", h.wins),
                ("Eliminations", h.kills),
                ("Missions unlocked", (h.unlocked + 1).min(15) as u32),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 232. + row as f32 * 64.;
                d.rect(400., y, 450., 49., 34., rgb(0x1c2c39));
                d.text(298., y, 16., WHITE, key);
                d.text(543., y, 20., CYAN, value.to_string());
            }
            for j in 0..15 {
                d.rect(
                    190. + j as f32 * 30.,
                    415.,
                    26.,
                    7.,
                    35.,
                    rgb(if j <= h.unlocked { GOLD } else { 0x34424f }),
                );
            }
            d.btn(49, 400., 476., 218., 39., "Campaign", true);
        }
        74 => {
            d.rect(400., 338., 530., 408., 32., panel);
            for (row, (key, label)) in [
                ("A / D", "Move or steer your parachute"),
                ("W / SPACE", "Jump and hold toward a ledge to climb"),
                ("S / SHIFT", "Crouch"),
                ("LMB / R", "Fire or reload"),
                ("1 / 2 / Q", "Switch weapons"),
                ("G / E / CTRL", "Blast / use ammo / killstreak"),
                ("ESC / P", "Pause and view the scoreboard"),
                ("F11", "Toggle full screen"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 164. + row as f32 * 36.;
                d.rect(232., y, 124., 27., 34., rgb(0x224153));
                d.text(232., y, 14., CYAN, key);
                d.text(472., y, 14., WHITE, label);
            }
            d.rect(400., 445., 450., 1., 35., rgb(0x436170));
            d.text(400., 468., 14., GOLD, "TEAM RADAR");
            d.text(400.,502.,14.,WHITE,"Full Radar reveals enemies for 10 seconds.\nSmoke blocks enemy radar and reports for 3 seconds.");
        }
        _ => {}
    }
    if !h.notice.is_empty() {
        d.text(400., 115., 15., GOLD, h.notice.clone());
    }
}
fn skill_desc(c: usize, s: usize) -> &'static str {
    if s == 0 {
        return "No passive equipped";
    }
    [
        [
            "Extra aim and critical chance",
            "Laser sight, +25% crit and headshot",
            "Crouch to hide until firing",
            "Dodge for 2 s below 30% HP",
        ],
        [
            "HP, ammo, aim and critical bonus",
            "Immediate regeneration",
            "Surge needs one fewer kill",
            "Recover half health once per 30 s",
        ],
        [
            "20 additional HP",
            "Triple health regeneration",
            "Extra protection with shield",
            "Reduce a hit by 70% every 5 s",
        ],
        [
            "20% more ammo",
            "40% less explosive damage",
            "No reload for any machine gun",
            "Explode on death once per 30 s",
        ],
    ][c][s - 1]
}
impl Canvas<'_, '_, '_> {
    fn left(&mut self, x: f32, y: f32, size: f32, color: u32, text: impl Into<String>) {
        self.c.spawn((
            Page,
            Text2d::new(text),
            bevy::sprite::Anchor::CenterLeft,
            TextFont {
                font: self
                    .assets
                    .load(if size < 12. { "book.ttf" } else { "title.ttf" }),
                font_size: size,
                ..default()
            },
            TextColor(rgb(color)),
            Self::pos(x, y, 39.),
        ));
    }
    fn meter(&mut self, x: f32, y: f32, w: f32, v: f32) {
        self.rect(
            x + w / 2.,
            y,
            w + 2.,
            11.,
            33.,
            Color::srgba(0.76, 0.78, 0.77, 0.5),
        );
        self.rect(x + w / 2., y, w, 9., 34., rgb(0x171619));
        let fill = w * v.clamp(0., 1.);
        self.rect(x + fill / 2., y, fill, 9., 35., rgb(0xa51410));
        self.rect(x + fill / 2., y - 2., fill, 4., 36., rgb(0xd6432b));
    }
    fn weapon_card(
        &mut self,
        id: usize,
        r: &Rules,
        slot: usize,
        x: f32,
        y: f32,
        selected: bool,
        status: &str,
    ) {
        self.pic(
            format!("ui/card{}.png", if selected { 2 } else { 0 }),
            x,
            y,
            198.,
            94.,
            33.,
        );
        if !selected {
            self.rect(x, y, 191., 86., 34., Color::srgba(0.41, 0.43, 0.43, 0.27));
        }
        self.btn(id, x, y, 193., 89., "", false);
        self.left(
            x - 91.,
            y - 32.,
            12.,
            if selected { 0x26282a } else { WHITE },
            &r.guns[slot].name,
        );
        self.gun(slot, x, y + 2., 180.);
        self.left(
            x - 91.,
            y + 34.,
            10.,
            if selected { 0x343630 } else { GOLD },
            status,
        );
    }
    fn weapon_stats(&mut self, cfg: Config, r: &Rules, slot: usize, y: f32, heading: &str) {
        let gun = &r.guns[slot];
        let lvl = if ARMS[slot].class == 9 {
            level(cfg.primary, slot)
        } else {
            level(slot, cfg.secondary)
        };
        let mag = load_mag(
            gun,
            cfg.role(0),
            lvl,
            if cfg.skills { cfg.skill } else { 0 },
        );
        let acc = ARMS[slot].accuracy;
        let range = ARMS[slot].range / 2.;
        let rate = (1. / gun.delay).ceil();
        self.left(340., y, 13., WHITE, heading);
        self.left(458., y, 10., GOLD, format!("Move  {:.0}%", gun.speed / 2.5));
        for (i, (label, val, f)) in [
            ("Damage", gun.damage.to_string(), gun.damage as f32 / 65.),
            ("Accuracy", format!("{acc}%"), acc as f32 / 100.),
            ("Range", format!("{range} ft"), range as f32 / 50.),
            ("Fire Rate", format!("{rate} rps"), rate / 15.),
            (
                "Ammo",
                if matches!(ARMS[slot].kind, "Melee" | "Shield") {
                    "-".into()
                } else if cfg.skills && cfg.skill == 3 && ARMS[slot].kind == "Machine Gun" {
                    format!("{} belt", mag.rounds + mag.spare)
                } else {
                    format!("{}+{}", mag.rounds, mag.spare)
                },
                gun.cap as f32 / 60.,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let cy = y + 21. + i as f32 * 14.5;
            self.left(340., cy, 10.5, 0xd0cfca, label);
            self.meter(408., cy, 79., f);
            self.left(493., cy, 10., WHITE, val);
        }
    }
    fn loadout(&mut self, h: &Hub, r: &Rules, cl: usize) {
        let cfg = h.cfg;
        for (j, k) in [1, 0, 3, 2].into_iter().enumerate() {
            let x = 110. + j as f32 * 44.;
            if k == cl {
                self.rect(x, 157., 39., 39., 32., Color::srgba(0.93, 0.72, 0.25, 0.37));
            }
            self.btn(320 + k, x, 157., 42., 42., "", false);
            self.pic(
                format!("ui/class{j2}.png", j2 = [0, 1, 3, 2][k]),
                x,
                157.,
                105.,
                105.,
                38.,
            );
        }
        self.left(68., 193., 13., WHITE, rig::CLASSES[cl].0);
        self.text(251., 193., 13., GOLD, format!("{} HP", rig::CLASSES[cl].1));
        rig::portrait(self.c, self.assets, r, cl, cfg.slot, cfg.dye(0));
        for k in 0..5 {
            let y = 253. + k as f32 * 31.;
            if k == cfg.dye(0) {
                self.rect(79., y, 27., 27., 33., rgb(GOLD));
            }
            self.pic(format!("ui/s917_{k}.png"), 79., y, 23., 23., 35.);
            self.btn(480 + k, 79., y, 27., 27., "", false);
        }
        for (i, v) in [
            rig::CLASSES[cl].1 as f32 / 130.,
            [0.5, 0.3, 0.1, 0.2][cl],
            [0.8, 0.7, 0.55, 0.6][cl],
            [0.65, 0.9, 1., 1.][cl],
        ]
        .into_iter()
        .enumerate()
        {
            self.meter(125., 467. + 17.5 * i as f32, 130., v);
        }
        self.text(660., 156., 14., GOLD, "Free Loadout");
        for (page, k, y, name) in [
            (19, cfg.primary, 193., "Primary"),
            (24, cfg.secondary, 314., "Secondary"),
        ] {
            self.weapon_stats(h.cfg, r, k, y, name);
            self.weapon_card(
                page,
                r,
                k,
                639.,
                y + 38.,
                false,
                if k == cfg.slot {
                    "Starting weapon"
                } else {
                    "Equipped"
                },
            );
            self.btn(page, 436., y + 38., 194., 90., "", false);
        }
        for (id, x, title, sub) in [
            (29, 436., SKILLS[cl][cfg.skill], "Change Skill"),
            (
                353,
                640.,
                if cfg.streaks {
                    REWARDS[cl][cfg.reward].0
                } else {
                    "Off"
                },
                "Change Killstreak",
            ),
        ] {
            self.pic("ui/card0.png".into(), x, 484., 198., 94., 33.);
            self.btn(id, x, 484., 193., 89., "", false);
            let frame = if id == 29 {
                TRAITS[cl][cfg.skill]
            } else {
                REWARDS[cl][cfg.reward].1
            };
            self.pic(format!("ui/s759_{frame}.png"), x, 483., 108., 50., 36.);
            self.text(x, 452., 13., WHITE, title);
            self.text(x, 516., 12., GOLD, sub);
        }
        self.btn(9, 400., 548., 188., 27., "Quick Match", true);
    }
    fn shop(&mut self, h: &Hub, r: &Rules) {
        let list = shop_list(h.page, h.cfg);
        let equipped = if h.page == 19 {
            h.cfg.primary
        } else {
            h.cfg.secondary
        };
        for (row, &k) in list.iter().skip(h.scroll).take(3).enumerate() {
            self.weapon_card(
                400 + k,
                r,
                k,
                160.,
                225. + 95. * row as f32,
                k == h.inspect,
                if k == equipped { "Equipped" } else { "" },
            );
        }
        let max = list.len() - 3;
        if max > 0 {
            self.rect(
                285.,
                354.,
                23.,
                347.,
                32.,
                Color::srgba(0.56, 0.56, 0.56, 0.4),
            );
            self.rect(
                285.,
                221. + 264. * h.scroll as f32 / max as f32,
                21.,
                34.,
                34.,
                Color::srgba(0.8, 0.8, 0.8, 0.48),
            );
            for (id, y, sign) in [(350, 193., 1.), (351, 514., -1.)] {
                self.btn(id, 285., y, 24., 25., "", false);
                for n in 0..6 {
                    self.rect(
                        285.,
                        y + (n as f32 - 2.5) * sign * 1.6,
                        2. + n as f32 * 2.,
                        1.8,
                        38.,
                        rgb(WHITE),
                    );
                }
            }
            self.text(
                160.,
                498.,
                13.,
                WHITE,
                format!("{} - {}   /   {}", h.scroll + 1, h.scroll + 3, list.len()),
            );
        }
        let k = h.inspect;
        let gun = &r.guns[k];
        self.text(
            660.,
            156.,
            14.,
            GOLD,
            format!(
                "Ammo Lv. {}",
                if ARMS[k].class == 9 {
                    level(h.cfg.primary, k)
                } else {
                    level(k, h.cfg.secondary)
                }
            ),
        );
        self.weapon_stats(h.cfg, r, k, 193., &gun.name);
        self.weapon_card(352, r, k, 638., 231., false, ARMS[k].kind);
        self.left(
            340.,
            336.,
            12.,
            WHITE,
            if gun.auto { "Automatic" } else { "Single Fire" },
        );
        self.left(
            340.,
            358.,
            11.,
            WHITE,
            format!("Reload    {:.2} s", gun.reload_time),
        );
        self.left(
            340.,
            386.,
            11.,
            GOLD,
            format!("Equipped    {}", r.guns[equipped].name),
        );
        self.btn(14, 416., 518., 104., 33., "", false);
        self.btn(352, 668., 518., 146., 34., "", false);
        self.text(
            668.,
            518.,
            19.,
            if k == equipped { WHITE } else { GOLD },
            if k == equipped { "Equipped" } else { "Equip" },
        );
    }
}
impl Canvas<'_, '_, '_> {
    fn teams(&mut self, cfg: Config, rows: [usize; 2]) {
        let solo = cfg.mode < 2;
        for t in 0..2 {
            let x = 438. + t as f32 * 202.;
            let list = cfg.column(t);
            let dye = cfg.dyes[t];
            if !solo {
                self.btn(504 + t, x - 84., 273., 24., 21., "", false);
                self.pic(format!("ui/s917_{dye}.png"), x - 84., 273., 20., 20., 36.);
                self.btn(
                    506 + t,
                    x - 17.,
                    273.,
                    104.,
                    21.,
                    &format!(
                        "{}   {}",
                        if cfg.side == t { "YOU" } else { "JOIN" },
                        list.len()
                    ),
                    cfg.side == t,
                );
            } else {
                self.text(
                    x - 25.,
                    273.,
                    13.,
                    GOLD,
                    format!("SOLO   {}/{}", cfg.count, cfg.limit),
                );
            }
            self.btn(502 + t, x + 55., 273., 25., 21., "-", false);
            self.btn(500 + t, x + 83., 273., 25., 21., "+", cfg.count < cfg.limit);
            let height = 20.0_f32;
            let max = list.len().saturating_sub(6);
            if max > 0 {
                self.rect(x + 95., 349., 6., 120., 35., rgb(0x374757));
                self.rect(
                    x + 95.,
                    299. + 100. * rows[t] as f32 / max as f32,
                    6.,
                    20.,
                    36.,
                    rgb(GOLD),
                );
            }
            for (row, i) in list.into_iter().skip(rows[t]).take(6).enumerate() {
                let y = 289. + height * (row as f32 + 0.5);
                let role = cfg.role(i);
                let icon = [0, 1, 3, 2][role];
                self.rect(
                    x,
                    y,
                    194.,
                    height - 1.,
                    34.,
                    rgb(if row % 2 == 0 { 0x213241 } else { 0x182530 }),
                );
                self.btn(2000 + i, x - 12., y, 169., height - 1., "", false);
                self.pic(
                    format!("ui/class{icon}.png"),
                    x - 83.,
                    y,
                    height * 2.3,
                    height * 2.3,
                    38.,
                );
                let name = if i == 0 {
                    "YOU".into()
                } else {
                    format!("CPU {i:02}")
                };
                self.text(
                    x - 3.,
                    y,
                    (height * 0.89).min(13.),
                    COLORS[cfg.dye(i)],
                    format!("{}   {}", name, rig::CLASSES[role].0),
                );
                if i > 0 {
                    self.btn(2200 + i, x + 80., y, 18., height - 1., "", false);
                    self.text(x + 80., y, 12., 0xffab95, "x");
                }
            }
        }
        self.text(
            540.,
            421.,
            11.,
            0xbed0da,
            "Scroll roster   /   Click class to edit   /   x removes   /   Click color",
        );
    }
}

fn reward_desc(frame: usize) -> &'static str {
    match frame {
        32 => "Damage +30% and protection for 5 s",
        33 => "Attack chopper for 10 s outdoors",
        34 => "Rapid team healing for 8 s",
        35 => "Give teammates 40 armor",
        36 => "Reposition and jam enemy radar for 3s",
        37 => "Reveal enemies to your team for 10 s",
        38 => "Bomb an enemy area outdoors",
        39 => "Plant a proximity mine",
        40 => "Reduce enemy aim for 8 s",
        41 => "Reflect bullets for 5 s",
        42 => "Burn nearby enemies for 10 s",
        _ => "No killstreak equipped",
    }
}

fn button_color(b: &Button, pos: Option<Vec2>) -> Color {
    let hover = pos.is_some_and(|p| (p - b.1).abs().cmple(b.2 * 0.5).all());
    if hover && matches!(b.0, 101 | 107) {
        rgb(0x248cb1)
    } else if hover {
        Color::srgba(0.19, 0.55, 0.71, 0.62)
    } else {
        b.3
    }
}

// The original end timeline runs from frame 105 through 255 at 30 Hz.
pub fn reveal(
    g: Res<Match>,
    h: Res<Hub>,
    mut q: Query<
        (
            &Transform,
            Option<&mut Sprite>,
            Option<&mut TextColor>,
            Option<&Button>,
        ),
        With<Page>,
    >,
) {
    if h.page != 100 || g.winner.is_none() {
        return;
    }
    let alpha = (g.ending * 2.).min(1.);
    for (tr, s, t, b) in &mut q {
        if let Some(mut s) = s {
            if tr.translation.z == 30. {
                s.color.set_alpha(0.69 * alpha);
            } else if b.is_none() {
                s.color.set_alpha(alpha);
            } else {
                let a = s.color.alpha();
                s.color.set_alpha(a.min(alpha));
            }
        }
        if let Some(mut t) = t {
            t.0.set_alpha(alpha);
        }
    }
}
