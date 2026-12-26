use super::*;

// Flash registration points are in pixels, with positive Y pointing down.
const DATA: &[u8; (408 * 9 + 607 * 8) * 24] = include_bytes!("../assets/poses.bin");
pub const SCALE: f32 = 1.;
pub const CLASSES: [(&str, i32); 4] = [
    ("Assassin", 70),
    ("Medic", 85),
    ("Tank", 130),
    ("Commando", 100),
];

#[derive(Clone, Copy)]
struct Pose {
    pos: Vec2,
    angle: f32,
    scale: Vec2,
}
fn pose(index: usize) -> Pose {
    let mut bytes = DATA[index * 24..][..24].chunks_exact(4);
    let [x, y, a, b, c, d]: [f32; 6] =
        std::array::from_fn(|_| f32::from_le_bytes(bytes.next().unwrap().try_into().unwrap()));
    let sx = a.hypot(b);
    Pose {
        pos: Vec2::new(x, -y),
        angle: (-b).atan2(a),
        scale: Vec2::new(sx, (a * d - b * c) / sx.max(0.0001)),
    }
}
impl Soldier {
    pub fn choose(&mut self, skin: usize, rules: &Rules) {
        self.skin = skin;
        self.hp = CLASSES[skin].1;
        self.mags = rules
            .guns
            .iter()
            .map(|gun| {
                let percent = [65u32, 90, 100, 130][skin];
                let total = (gun.cap as u32 * (gun.spare as u32 + 1) * percent).div_ceil(100);
                Mag {
                    rounds: gun.cap,
                    spare: total.saturating_sub(gun.cap as u32) as u16,
                }
            })
            .collect();
    }
    pub fn body_frame(&self) -> usize {
        if self.mantle > 0. {
            let (start, len) = if self.big_step { (396, 12) } else { (391, 5) };
            return start + (len - 1).min(((len as f32 - self.mantle * 30.).max(0.)) as usize);
        }
        let n = (self.anim_time * 30.) as usize;
        let back = self.aim.x * self.v.x < 0.;
        if !self.ground && !self.crouch {
            if self.v.y > 0. {
                190 + n.min(17)
            } else if n < 21 {
                208 + n
            } else {
                229 + (n - 21) % 35
            }
        } else if self.crouch {
            if self.v.x.abs() < 5. {
                if n < 4 {
                    301 + n
                } else {
                    305 + (n - 4) % 16
                }
            } else if back {
                354 + n % 33
            } else {
                321 + n % 33
            }
        } else if self.v.x.abs() < 5. {
            if self.landing > 0. {
                264 + (15. - self.landing * 30.).clamp(0., 14.) as usize
            } else {
                n % 20
            }
        } else if self.skin < 2 {
            (if back { 57 } else { 20 }) + n % 18
        } else {
            (if back { 142 } else { 94 }) + n % 24
        }
    }
    pub fn arm_frame(&self, gun: &Gun) -> usize {
        if matches!(gun.pose.as_str(), "knife" | "sword") {
            let (base, len) = if gun.pose == "knife" {
                (536, 12)
            } else {
                (549, 15)
            };
            return if self.cooldown > 0. && self.has_fired {
                base + 1 + (((1. - self.cooldown / gun.delay) * len as f32) as usize).min(len - 1)
            } else {
                base
            };
        }
        let (idle, end_fire, load, end, _) = if gun.pose == "shield" && self.crouch {
            (565, 572, 572, 606, 0)
        } else {
            FRAMES[gun.index]
        };
        let fire = ((0.065 - self.flash) * 30.).max(0.) as usize;
        if self.has_fired && idle + 1 + fire < end_fire && (self.reload <= 0. || self.cooldown > 0.)
        {
            idle + 1 + fire
        } else if self.reload > 0. {
            load + (((1. - self.reload / gun.reload_time).clamp(0., 1.) * (end - load) as f32)
                as usize)
        } else {
            idle
        }
    }
    pub fn joint(&self, k: usize) -> Vec2 {
        let p = pose(self.body_frame() * 9 + k).pos;
        self.pos + Vec2::new(p.x * self.face(), p.y) * SCALE
    }
    pub fn face(&self) -> f32 {
        if self.aim.x < 0. {
            -1.
        } else {
            1.
        }
    }
    pub fn head(&self) -> Vec2 {
        self.joint(7) + Vec2::Y * 6.
    }
    pub fn shoulder(&self) -> Vec2 {
        self.joint(8)
    }
    pub fn muzzle(&self) -> Vec2 {
        self.shoulder()
            + self.aim
                * match ARMS[self.firing_slot()].kind {
                    "Pistol" | "Magnum" | "Machine-Pistol" => 46.,
                    "Sniper" => 66.,
                    "Melee" => 34.,
                    _ => 55.,
                }
                * SCALE
            + self.aim.perp() * self.face() * 6.
    }
}

#[derive(Component)]
pub struct Limb(usize, usize, bool);
pub fn spawn(c: &mut Commands, assets: &AssetServer) {
    let sheet = assets.load("roster.png");
    let glow_sheet: Handle<Image> = assets.load("fx/glow.png");
    for i in 0..MAX_PLAYERS + 50 {
        for part in 0..if i < MAX_PLAYERS { 16 } else { 15 } {
            if i < MAX_PLAYERS && part != 15 {
                c.spawn((
                    Moving,
                    Limb(i, part, true),
                    Sprite {
                        image: glow_sheet.clone(),
                        custom_size: Some(Vec2::splat(96.)),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            }
            c.spawn((
                Moving,
                Limb(i, part, false),
                Sprite {
                    image: if i >= MAX_PLAYERS {
                        assets.load("fallen.png")
                    } else if part == 10 || part == 15 {
                        assets.load("world/weapons.png")
                    } else {
                        sheet.clone()
                    },
                    custom_size: Some(if part == 10 || part == 15 {
                        Vec2::new(192., 96.)
                    } else {
                        Vec2::splat(96.)
                    }),
                    ..default()
                },
                Transform::default(),
            ));
        }
    }
}
pub fn animate(
    g: Res<Match>,
    hub: Res<menu::Hub>,
    r: Res<Rules>,
    mut q: Query<(&Limb, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    // Back arm, legs, torso, head and front arm follow the original layer order.
    const COLUMNS: [usize; 15] = [0, 1, 2, 0, 1, 2, 3, 4, 6, 5, 0, 7, 7, 6, 5];
    const Z: [i32; 15] = [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 12, 13, 14];
    for (limb, mut sprite, mut tr, mut vis) in &mut q {
        let Limb(i, k, glow) = *limb;
        if i >= MAX_PLAYERS {
            *vis = Visibility::Hidden;
            if hub.dolls && k != 10 {
                if let Some(d) = g.corpses.get(i - MAX_PLAYERS) {
                    let min = cell(d.skin * 8 + COLUMNS[k]);
                    sprite.rect = Some(Rect::from_corners(min, min + Vec2::splat(192.)));
                    sprite.flip_x = d.face < 0.;
                    sprite.color = Color::srgba(1., 1., 1., ((5. - d.age) * 2.).min(1.));
                    tr.translation = d.p[k].extend(-3. + Z[k] as f32 * 0.1);
                    tr.rotation = Quat::from_rotation_z(d.angle[k]);
                    *vis = Visibility::Visible;
                }
            }
            continue;
        }
        if i >= g.actors.len() {
            *vis = Visibility::Hidden;
            continue;
        }
        if g.in_aircraft(i)
            || !(g.actors[i].pos - g.camera)
                .abs()
                .cmple(Vec2::new(800., 500.))
                .all()
        {
            *vis = Visibility::Hidden;
            continue;
        }
        let a = &g.actors[i];
        let status = &g.stats[i];
        let burn = if status.active > 0. && REWARDS[a.skin][status.reward].1 == 42 {
            status.active
        } else {
            0.
        };
        let duration = status.surge.max(burn).max(status.mirror).max(status.rapid);
        let lit = duration > 0. && (duration > 10. / 30. || (duration * 30.) as u32 % 2 == 1);
        if glow && (!lit || status.hidden || k == 10) {
            *vis = Visibility::Hidden;
            continue;
        }
        let f = a.face();
        let aim = a.aim.y.atan2(a.aim.x.abs());
        let tilt = if a.reload > 0. && aim > -0.52 {
            0.52 * (a.reload * 9.).min(1.)
        } else if a.mantle > 0. && a.flash <= 0. && a.cooldown <= 0. {
            // Tuck the gun above the lip while stepping up. Keep the fired pose on aim.
            let phase = a.mantle * 30. / if a.big_step { 12. } else { 5. };
            (aim - 0.85).min(0.) * (phase * std::f32::consts::PI).sin() * 0.84
        } else {
            0.
        };
        let shield = ARMS[a.slot].kind == "Shield";
        if k == 15 {
            if a.hp <= 0
                || g.rappelling(i)
                || status.hidden && i != 0 && g.enemy(0, i)
                || g.flag.contains(&Some(i))
            {
                *vis = Visibility::Hidden;
                continue;
            }
            let spare = if shield {
                a.primary
            } else if a.slot == a.primary {
                a.secondary
            } else {
                a.primary
            };
            let (offset, angle, scale, z) = if shield {
                let frame = a.arm_frame(&r.guns[a.slot]);
                let q = pose(408 * 9 + frame * 8 + 7);
                let lean = if a.crouch { aim * 0.55 } else { aim * 0.15 };
                let pos = if a.crouch {
                    Vec2::new(25., 4.)
                } else {
                    Vec2::new(20., 1.)
                };
                let idle = pose(408 * 9 + if a.crouch { 565 } else { 494 } * 8 + 7);
                (
                    a.center() - a.pos
                        + Vec2::from_angle(lean).rotate(pos + (q.pos - idle.pos) * 0.42),
                    lean + (q.angle - idle.angle) * 0.4,
                    if a.crouch { 1.05 } else { 0.97 },
                    1.55,
                )
            } else {
                let side = ARMS[spare].class == 9;
                let stow = Vec2::new(-12., if side { -6. } else { 2. });
                let t = (a.swap / 0.2).clamp(0., 1.);
                (
                    a.center() - a.pos + stow.lerp(Vec2::new(18., 7.), t),
                    (-1.14f32).lerp(aim, t),
                    0.85,
                    -0.12,
                )
            };
            sprite.rect = Some(weapon_rect(spare));
            sprite.flip_x = f < 0.;
            sprite.color = Color::WHITE
                .with_alpha(1. - status.fade * if i != 0 && g.enemy(0, i) { 1. } else { 0.8 });
            tr.translation = (a.pos + offset * Vec2::new(f, 1.)).extend(i as f32 * 0.041 + z);
            tr.rotation = Quat::from_rotation_z(angle * f);
            tr.scale = Vec3::splat(scale);
            *vis = Visibility::Visible;
            continue;
        }
        let tilt = tilt
            + if shield {
                0.
            } else {
                (a.swap / 0.2 * std::f32::consts::PI).sin() * 1.25
            };
        let mut p = if k < 8 {
            pose(a.body_frame() * 9 + k)
        } else {
            pose(408 * 9 + a.arm_frame(&r.guns[a.slot]) * 8 + k - 8)
        };
        if k >= 8 {
            p.pos = pose(a.body_frame() * 9 + 8).pos + Vec2::from_angle(aim - tilt).rotate(p.pos);
            p.angle += aim - tilt;
        } else if k == 7 {
            p.angle = aim * 0.6 - tilt;
        }
        if g.rappelling(i) && k >= 8 {
            if k == 10 {
                *vis = Visibility::Hidden;
                continue;
            }
            let shoulder = pose(a.body_frame() * 9 + 8).pos;
            let rot = if k == 8 || k == 9 || k == 11 {
                1.44
            } else {
                1.18
            };
            p.pos = shoulder + Vec2::from_angle(rot).rotate(p.pos - shoulder);
            p.angle += rot;
        }
        let min = cell(if k == 10 {
            160 + a.firing_slot()
        } else {
            (a.skin + a.dye * 4) * 8 + COLUMNS[k]
        });
        sprite.rect = Some(if k == 10 {
            weapon_rect(a.firing_slot())
        } else {
            Rect::from_corners(min, min + Vec2::splat(192.))
        });
        sprite.flip_x = f < 0.;
        sprite.color = if a.hit > 0. {
            Color::srgb(2., 0.55, 0.45)
        } else {
            Color::WHITE
        };
        tr.scale = (p.scale * SCALE).extend(1.);
        tr.rotation = Quat::from_rotation_z(p.angle * f);
        tr.translation = (a.pos + Vec2::new(p.pos.x * f, p.pos.y) * SCALE)
            .extend(i as f32 * 0.041 + Z[k] as f32 * 0.1);
        if status.fade > 0. {
            let enemy = i != 0 && g.enemy(0, i);
            if enemy && status.hidden {
                *vis = Visibility::Hidden;
                continue;
            }
            sprite.color = Color::WHITE.with_alpha(1. - status.fade * if enemy { 1. } else { 0.8 });
        }
        if glow {
            tr.translation.z -= 3.5;
            sprite.color = view::rgb(if burn > 0. {
                0xffb500
            } else if status.surge > 0. {
                0xff0000
            } else if status.mirror > 0. {
                0x99ffff
            } else {
                0x55ff66
            })
            .with_alpha(0.85);
        }
        *vis = if a.hp > 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
pub fn portrait(
    c: &mut Commands,
    assets: &AssetServer,
    r: &Rules,
    skin: usize,
    slot: usize,
    dye: usize,
) {
    let mut a = Soldier::new(false, r);
    a.skin = skin;
    a.slot = slot;
    let sheet: Handle<Image> = assets.load("roster.png");
    let scale = 2.55;
    for (z, k) in [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 12, 13, 14]
        .into_iter()
        .enumerate()
    {
        let mut p = if k < 8 {
            pose(k)
        } else {
            pose(408 * 9 + a.arm_frame(&r.guns[slot]) * 8 + k - 8)
        };
        if k >= 8 {
            p.pos = pose(8).pos + Vec2::from_angle(-0.33).rotate(p.pos);
            p.angle -= 0.33;
        }
        let col = [0, 1, 2, 0, 1, 2, 3, 4, 6, 5, slot, 7, 7, 6, 5][k];
        let min = cell(if k == 10 {
            160 + slot
        } else {
            (skin + dye * 4) * 8 + col
        });
        let transform = Transform::from_translation(
            (Vec2::new(-258., -114.) + p.pos * scale).extend(34. + z as f32 * 0.1),
        )
        .with_rotation(Quat::from_rotation_z(p.angle))
        .with_scale((p.scale * scale).extend(1.));
        c.spawn((
            menu::Page,
            Portrait(k, slot),
            Sprite {
                image: if k == 10 {
                    assets.load("world/weapons.png")
                } else {
                    sheet.clone()
                },
                rect: Some(if k == 10 {
                    weapon_rect(slot)
                } else {
                    Rect::from_corners(min, min + Vec2::splat(192.))
                }),
                custom_size: Some(if k == 10 {
                    Vec2::new(192., 96.)
                } else {
                    Vec2::splat(96.)
                }),
                ..default()
            },
            transform,
        ));
    }
}

fn weapon_rect(slot: usize) -> Rect {
    let size = Vec2::new(384., 192.);
    let min = Vec2::new((slot % 9) as f32, (slot / 9) as f32) * size;
    Rect::from_corners(min, min + size)
}
fn cell(index: usize) -> Vec2 {
    Vec2::new((index % 14) as f32, (index / 14) as f32) * 192.
}

#[derive(Component)]
pub struct Portrait(usize, usize);
pub fn portrait_motion(time: Res<Time>, r: Res<Rules>, mut q: Query<(&Portrait, &mut Transform)>) {
    let t = time.elapsed_secs();
    let frame = (t * 30.) as usize % 20;
    if q.is_empty() {
        return;
    }
    let mut a = Soldier::new(false, &r);
    for (part, mut tr) in &mut q {
        let Portrait(k, slot) = *part;
        let gun = &r.guns[slot];
        let swing = (t % 4.0) - 2.5;
        a.has_fired = swing >= 0. && swing < gun.delay && ARMS[slot].kind == "Melee";
        a.cooldown = if a.has_fired { gun.delay - swing } else { 0. };
        let aim = -0.33 + (t * 2.3).sin() * 0.04;
        let mut p = if k < 8 {
            pose(frame * 9 + k)
        } else {
            pose(408 * 9 + a.arm_frame(gun) * 8 + k - 8)
        };
        if k >= 8 {
            p.pos = pose(frame * 9 + 8).pos + Vec2::from_angle(aim).rotate(p.pos);
            p.angle += aim;
        }
        if k == 7 {
            p.angle += 0.05 * (t * 1.7).sin();
        }
        tr.translation = (Vec2::new(-258., -114.) + p.pos * 2.55).extend(tr.translation.z);
        tr.rotation = Quat::from_rotation_z(p.angle);
        tr.scale = (p.scale * 2.55).extend(1.);
    }
}

#[test]
fn weapon_art_has_clear_margins() {
    use bevy::image::{CompressedImageFormats, ImageType};
    let data = std::fs::read("assets/world/weapons.png").unwrap();
    let image = Image::from_buffer(
        &data,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        default(),
        default(),
    )
    .unwrap();
    assert_eq!(
        image.data.len(),
        (image.width() * image.height() * 4) as usize
    );
    for slot in 0..ARMS.len() {
        let rect = weapon_rect(slot);
        assert!(rect.max.x <= image.width() as f32 && rect.max.y <= image.height() as f32);
        let mut visible = 0;
        for y in rect.min.y as usize..rect.max.y as usize {
            for x in rect.min.x as usize..rect.max.x as usize {
                if image.data[4 * (y * image.width() as usize + x) + 3] > 5 {
                    visible += 1;
                    assert!(
                        x > rect.min.x as usize
                            && x + 1 < rect.max.x as usize
                            && y > rect.min.y as usize
                            && y + 1 < rect.max.y as usize,
                        "clipped slot {slot}"
                    );
                }
            }
        }
        assert!(visible > 100, "empty slot {slot}");
    }
}
