use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Head,
    Chest,
    Abdomen,
    Arm,
    Leg,
}
impl Hit {
    pub fn multiplier(self, crit: bool, vital: bool, slot: usize) -> f32 {
        let extra = if vital { 0.25 } else { 0. };
        if self == Hit::Head {
            return 1.45 + extra + HEAD_BONUS[slot];
        }
        let part = match self {
            Hit::Abdomen => 1.1,
            Hit::Arm => 0.9,
            Hit::Leg => 0.8,
            _ => 1.,
        };
        part * if crit {
            1.35 + extra + ARMS[slot].bonus
        } else {
            1.
        }
    }
}
pub fn hit_zone(start: Vec2, dir: Vec2, b: &Soldier, limit: f32) -> Option<(f32, Hit)> {
    let center = b.center();
    let rel = center - start;
    if rel.perp_dot(dir).abs() > 48. || rel.dot(dir) < -35. || rel.dot(dir) > limit + 38. {
        return None;
    }
    let mut best = None;
    let mut nearest = limit;
    let h = if b.crouch { 0.63 } else { 1. };
    for (part, c, r) in [
        (Hit::Head, b.head(), 10.5),
        (Hit::Chest, center + Vec2::Y * 5. * h, 11.),
        (Hit::Abdomen, center - Vec2::Y * 7. * h, 9.),
        (Hit::Leg, b.pos + Vec2::Y * 12. * h, 11.),
        (Hit::Arm, b.shoulder() + b.aim * 19., 5.),
    ] {
        let v = c - start;
        let along = v.dot(dir);
        let d2 = r * r - v.perp_dot(dir).powi(2);
        if d2 < 0. {
            continue;
        }
        let half = d2.sqrt();
        let t = (along - half).max(0.);
        if along + half >= 0. && t < nearest {
            nearest = t;
            best = Some((t, part));
        }
    }
    best
}
fn scatter(seed: &mut u32, dir: Vec2, (left, right): (f32, f32)) -> Vec2 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    Vec2::from_angle((*seed >> 8) as f32 / 16777216. * (left + right) - left).rotate(dir)
}
pub fn look_at(a: &Soldier, mouse: Vec2) -> Vec2 {
    let focus = a.pos + Vec2::Y * 20.;
    let pan = mouse * OPTICS[a.slot].vision;
    Arena::new(a.map).camera(focus + pan.clamp(Vec2::new(-490., -200.), Vec2::new(490., 215.)))
}
pub fn play(
    mut c: Commands,
    r: Res<Rules>,
    mut game: ResMut<Match>,
    mut ui: ResMut<menu::Hub>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    let g = &mut *game;
    if ui.page != 100 || ui.just_started {
        return;
    }
    let Ok(win) = window.get_single() else { return };
    let demo = ui.demo;
    if ui.preview && !demo {
        return;
    }
    if !win.focused && !demo {
        g.paused = true;
    }
    if g.paused && !demo {
        return;
    }
    if g.winner.is_some() {
        if !keys.pressed(KeyCode::Tab) && !ui.inspect_results {
            g.ending += time.delta_secs().min(0.1);
        }
        if ui.inspect_results || keys.pressed(KeyCode::Tab) {
            g.ending = g.ending.clamp(0.5, 4.4);
        }
        if g.ending >= 5. && !demo {
            ui.act(110, g, &r);
            return;
        }
    }
    if g.ending >= 5. {
        return;
    }
    let dt = if demo {
        1. / 30.
    } else {
        time.delta_secs().min(0.05)
    };
    let mouse = if demo {
        Vec2::new(180., 0.)
    } else {
        cursor_offset(win)
            .map(|p| Vec2::new(p.x, -p.y))
            .unwrap_or_default()
    };
    g.events.pointer = Some(mouse);
    let entering = !g.fighting(0);
    if g.deploying() {
        if keys.just_pressed(KeyCode::Enter)
            && !keys.pressed(KeyCode::AltLeft)
            && !keys.pressed(KeyCode::AltRight)
        {
            g.deploy(deploy::END)
        } else {
            g.steer_entry(&r, dt, &keys, mouse);
            if buttons.just_pressed(MouseButton::Left) && g.entry_shot() {
                let p = &g.actors[0];
                view::shot(&mut c, p.muzzle(), Vec2::new(2534., -639.), 0);
                g.events.sounds.gun(true, p.pos, 0, true, false);
            }
        }
        if !(0..g.actors.len()).any(|i| g.fighting(i)) {
            for v in &mut g.hits {
                *v = (*v - dt).max(0.);
            }
            return;
        }
    }
    let was_over = g.winner.is_some();
    let use_ammo = keys.just_pressed(KeyCode::KeyE) && !entering && g.at_ammo();
    if use_ammo {
        g.collect(false, true);
    }
    g.update(&r, dt);
    let arena = Arena::new(g.cfg.map);
    let target = look_at(&g.actors[0], mouse);
    if g.fighting(0) && !entering {
        g.camera = g.camera.lerp(
            target,
            if g.cfg.map == 10 {
                1. - (-10. * dt).exp()
            } else {
                1. - 0.3_f32.powf(30. * dt)
            },
        );
    }
    nav::report_player(g);
    for i in 0..g.actors.len() {
        if (i == 0 && entering) || !g.fighting(i) || g.actors[i].hp == 0 {
            continue;
        }
        if g.stats[i].ready
            && (i > 0
                || !use_ammo && keys.just_pressed(KeyCode::KeyE)
                || keys.just_pressed(KeyCode::ControlLeft)
                || keys.just_pressed(KeyCode::ControlRight))
        {
            g.activate(i);
        }
        let mut pull;
        let reload;
        let throw;
        let skill = g.stats[i].skill;
        if i == 0 {
            let carrying = g.flag.contains(&Some(0));
            let p = &mut g.actors[0];
            let old_slot = p.slot;
            if !carrying && ARMS[p.primary].kind != "Shield" {
                for (slot, k) in [(p.primary, KeyCode::Digit1), (p.secondary, KeyCode::Digit2)] {
                    if keys.just_pressed(k) && p.slot != slot {
                        p.slot = slot;
                        p.reload = 0.;
                        p.has_fired = false;
                        p.flash = 0.;
                    }
                }
                if keys.just_pressed(KeyCode::KeyQ) {
                    p.slot = if p.slot == p.primary {
                        p.secondary
                    } else {
                        p.primary
                    };
                    p.reload = 0.;
                    p.flash = 0.;
                    p.has_fired = false;
                }
            }
            if old_slot != p.slot {
                p.swap = 0.2;
                p.recoil = 0.;
                g.events.sounds.pickup(false)
            }
            let axis = if demo && p.chute {
                0
            } else if demo {
                1
            } else {
                keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32
            };
            let jump = demo && (g.time < 0.04 || (g.time - 1.9).abs() < 0.016)
                || keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::KeyW);
            let crouch = keys.pressed(KeyCode::ShiftLeft) && p.ground && !jump;
            let steps = (dt * 60.).ceil().max(1.) as usize;
            for k in 0..steps {
                p.walk(
                    &r,
                    dt / steps as f32,
                    axis as f32,
                    jump && k == 0,
                    crouch || keys.pressed(KeyCode::KeyS),
                );
            }
            if win.cursor_position().is_some() {
                let point = mouse + g.camera;
                p.aim = (point - p.shoulder()).try_normalize().unwrap_or(Vec2::X);
            }
            if demo {
                p.aim = Vec2::X;
            }

            pull = if r.guns[p.slot].auto {
                buttons.pressed(MouseButton::Left)
            } else {
                buttons.just_pressed(MouseButton::Left)
            };
            pull |= demo;
            reload = keys.just_pressed(KeyCode::KeyR);
            throw = keys.just_pressed(KeyCode::KeyG);
        } else {
            (pull, reload, throw) = nav::control(g, &r, i, dt);
        }
        if throw && g.stats[i].grenade <= 0. {
            g.stats[i].grenade = 8.;
            let at = g.actors[i].center()
                + g.actors[i].aim * arena.trace(g.actors[i].center(), g.actors[i].aim, 180.);

            g.blast(i, at);
        }
        if g.actors[i].hp == 0 {
            continue;
        }
        let hostile = i != 0 && g.enemy(i, 0);
        let listener = g.actors[0].center();
        let a = &mut g.actors[i];
        if g.flag.contains(&Some(i)) {
            a.slot = a.secondary;
        }
        if ARMS[a.primary].kind == "Shield" && !g.flag.contains(&Some(i)) {
            a.slot = a.primary;
        }
        let equipped = a.slot;
        g.stats[i].shield = ARMS[equipped].kind == "Shield";
        let cone = a.spread();
        if g.stats[i].shield {
            a.slot = a.secondary;
        }
        let slot = a.slot;
        let arm = &ARMS[slot];
        let gun = &r.guns[slot];
        let was = a.reload > 0.;
        let before = a.mags[slot];
        let fired = a.fire_weapon(&r, dt, pull, reload, skill, g.cfg.modifier);
        a.slot = equipped;
        if fired || !was && a.reload > 0. {
            let to = listener - a.center();
            let incoming = hostile && to.dot(a.aim) > 0. && to.perp_dot(a.aim).abs() < 38.;
            g.events
                .sounds
                .gun(i == 0, a.center(), slot, fired, incoming);
        } else if i == 0 && buttons.just_pressed(MouseButton::Left) && before.rounds == 0 && !was {
            g.events.sounds.empty()
        }
        if !fired {
            continue;
        }
        if i > 0 {
            let cadence = if gun.auto {
                0.19 - 0.025 * g.cfg.difficulty as f32
            } else if arm.kind == "Melee" {
                0.22
            } else {
                0.48 - 0.07 * g.cfg.difficulty as f32
            };
            a.cooldown = a.cooldown.max(cadence);
        }
        g.stats[i].reveal = 2.;
        g.stats[i].fade = 0.;
        g.stats[i].stealth_time = 0.;
        if i > 0 {
            g.brains[i].fired();
        }
        let cloaked = g.stats[i].hidden;
        g.stats[i].hidden = false;
        let start = a.shoulder();
        let direction = a.aim;

        let muzzle = a.muzzle();
        let skin = a.skin;
        if arm.kind == "Explosive" {
            let direction = scatter(&mut g.seed, direction, cone);
            g.rockets
                .push(projectile::Rocket::new(i, slot, gun, start, direction));
            continue;
        }
        let pellets = if arm.kind == "Shotgun" { 5 } else { 1 };
        for _ in 0..pellets {
            let dir = scatter(&mut g.seed, direction, cone);
            let reach = if arm.kind == "Melee" {
                78.
            } else {
                (arm.range * 20.).clamp(250., 1700.)
            };
            let mut dist = arena.trace(start, dir, reach);
            let mut victim = None;
            for (j, b) in g.actors.iter().enumerate() {
                if !g.enemy(i, j) || b.hp == 0 {
                    continue;
                }
                if let Some((d, part)) = hit_zone(start, dir, b, dist) {
                    dist = d;
                    victim = Some((
                        j,
                        if arm.kind == "Melee" {
                            Hit::Chest
                        } else {
                            part
                        },
                    ));
                }
            }
            if arm.kind != "Melee"
                && dist > start.distance(muzzle)
                && (start + dir * (g.camera - start).dot(dir).clamp(0., dist) - g.camera)
                    .length_squared()
                    < 680. * 680.
            {
                view::shot(&mut c, muzzle, start + dir * dist, slot);
                if victim.is_none() && dist < reach && arm.kind != "Explosive" {
                    view::spark(&mut c, start + dir * dist, slot);
                    if g.seed % 5 == 0 {
                        g.events.sounds.reflect(start + dir * dist)
                    }
                }
            }
            if ui.dolls {
                for corpse in &mut g.corpses {
                    if let Some(point) = corpse.bullet(start, dir, dist, slot) {
                        doll::spray(&mut g.fx, point, dir, g.blood, &mut g.fx_seed);
                    }
                }
            }
            if let Some((j, part)) = victim {
                let head = part == Hit::Head;
                g.seed = g.seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let chance = [10, 6, 2, 4][skin]
                    + if skill == 1 { [5, 3, 0, 0][skin] } else { 0 }
                    + (arm.crit * 100.) as u32
                    + if cloaked && arm.kind == "Melee" {
                        50
                    } else {
                        0
                    };
                let crit = !head && g.seed % 100 < chance;
                let mult = part.multiplier(crit, skin == 0 && skill == 2, slot);
                let before = g.actors[j].hp;
                if arm.kind == "Melee" && g.stats[j].safe <= 0. {
                    g.events.sounds.melee(g.actors[j].pos, slot)
                }
                g.impact(i, j, (gun.damage as f32 * mult).round() as i32, false, head);
                if i == 0 && g.actors[j].hp < before {
                    g.events
                        .mark_hit(g.actors[j].head(), part, crit, before - g.actors[j].hp);
                }
            }
        }
    }
    if demo || was_over {
        return;
    }
    if let Some(win) = g.winner {
        if win == g.stats[0].team {
            ui.wins += 1;
            if let Some(n) = g.cfg.stage {
                ui.unlocked = ui.unlocked.max((n + 1).min(14));
            }
        }
        ui.kills += g.stats[0].kills as u32;
        ui.save();
        ui.dirty = true;
    }
}
