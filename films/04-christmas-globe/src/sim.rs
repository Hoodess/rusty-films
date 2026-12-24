//! 강체 물리. 결과를 240Hz로 모두 기록해 두고 슬로모션에서도 보간해서 쓴다.
use crate::geom::{Rng, fracture, hash};
use rapier3d::prelude::*;
pub const HZ: f32 = 240.;
pub const SIM_END: f32 = 15.3;
pub const WALL: f32 = 27.5;
pub const PANES: [f32; 1] = [57.5];
/// 목재 더미의 가운데 x, 부딪히는 시각
pub const PILE: f32 = 42.4; pub const WOOD_T: f32 = (PILE - 1.0 - 1. - X0) / V0;
/// 주차장 지붕의 끝, 격납고 가장자리, 격납고 바닥 높이
pub const YARD: f32 = 76.; pub const PIT_X: [f32; 2] = [80., 142.]; pub const PIT_Z: f32 = 28.; pub const PIT: f32 = -9.;
/// 도약 경사로: 시작, 끝, 높이
pub const RAMP: [f32; 3] = [66., 75., 1.46];
pub const BRICK: [f32; 3] = [0.07, 0.0494, 0.1492];
pub const HALF: [f32; 3] = [0.0745, 0.0495, 0.0995];
pub const PANE_T: f32 = 0.006;
const V0: f32 = 16.; const X0: f32 = -33.6;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Brick, Half, Barrel, Shard, Wood, Drum, Crate }
pub struct Body { pub kind: Kind, pub seed: u32, pub shard: usize, pub pane: usize }
#[derive(Clone, Copy)]
pub struct Event { pub t: f32, pub p: Vector, pub dv: f32, pub kind: Kind, pub v: Vector }
pub struct Chip { pub t: f32, pub p: Vector, pub v: Vector, pub size: f32, pub axis: Vector, pub spin: f32, pub mat: u32, pub var: u32 }
/// 각목 하나: 부러지기 전에는 통째로, 부러진 뒤에는 토막으로 그린다
pub struct Beam { pub breaks: f32, pub first: usize, pub off: Vector, pub cross: bool, pub seed: u32, pub half: Vector }
pub struct Piece { pub half: Vector, pub jag: [f32; 2] }
pub struct Sim { pub bodies: Vec<Body>, pub poses: Vec<Vec<[f32; 7]>>, pub events: Vec<Event>, pub chips: Vec<Chip>, pub shards: Vec<Vec<(f32, f32)>>, pub shatter: [f32; 1], pub beams: Vec<Beam>, pub pieces: Vec<Piece> }

/// 구의 궤적: 평지 -> 경사로 -> 포물선 비행 -> 강철 바닥 추락 -> 작은 튐 -> 정지. 한 번 적분해 표로 만든다
pub struct Track { x: Vec<f32>, y: Vec<f32>, a: Vec<f32>, pub lip: f32, pub hit: f32, pub lx: f32, pub bounces: Vec<(f32, f32)>, air: Vec<bool> }
const DT: f32 = 0.0005;
pub fn ramp_y(x: f32) -> f32 { let s = ((x - RAMP[0]) / (RAMP[1] - RAMP[0])).max(0.); RAMP[2] * s * s }
pub fn track() -> &'static Track { static T: std::sync::OnceLock<Track> = std::sync::OnceLock::new(); T.get_or_init(|| {
    let mut k = Track { x: vec![], y: vec![], a: vec![], lip: 0., hit: 0., lx: 0., bounces: vec![], air: vec![] }; let (mut c, mut x, mut y, mut a) = (X0 as f64, X0 as f64, 1f64, -X0 as f64 + 0.6); let (mut vx, mut vy) = (V0 as f64, 0f64); let dt = DT as f64; let floor = PIT as f64 + 1.; let mut mode = 0; let mut sink = 0f64;
    for i in 0..((SIM_END + 1.) / DT) as usize { let t = i as f32 * DT; k.x.push(x as f32); k.y.push(y as f32); k.a.push(a as f32); k.air.push(mode == 1 || mode == 3);
        match mode {
            0 => { let s = ((c - RAMP[0] as f64) / (RAMP[1] - RAMP[0]) as f64).max(0.); let slope = 2. * RAMP[2] as f64 * s / (RAMP[1] - RAMP[0]) as f64; let n = (1. + slope * slope).sqrt(); c += V0 as f64 * dt / n; x = c - slope / n; y = ramp_y(c as f32) as f64 + 1. / n; a -= V0 as f64 * dt; if c >= RAMP[1] as f64 { mode = 1; vx = V0 as f64 / n; vy = V0 as f64 * slope / n; k.lip = t; } }
            1 => { vy -= 9.81 * dt; x += vx * dt; y += vy * dt; a -= 16. * dt; if y <= floor { mode = 2; k.hit = t; k.lx = x as f32; sink = -vy; } }
            // 바닥을 54cm 찌그러뜨리며 멈춘다
            2 => { let acc = sink * sink / (2. * 0.54); vy += acc * dt; y += vy * dt; vx += (0.10 - vx) * (dt * 70.); x += vx * dt; a -= vx * dt; if vy >= 0. { mode = 3; vy = 4.1; } }
            3 => { vy -= 9.81 * dt; x += vx * dt; y += vy * dt; a -= vx * dt; if y <= floor && vy < 0. { y = floor; k.bounces.push((t, -vy as f32)); vy *= -0.32; if vy < 0.35 { mode = 4; } } }
            _ => { y = floor; vx = (vx - 0.95 * dt).max(0.); x += vx * dt; a -= vx * dt; }
        } } k }) }
fn look(v: &[f32], t: f32) -> f32 { let f = (t / DT).clamp(0., v.len() as f32 - 2.); let i = f as usize; v[i] + (v[i + 1] - v[i]) * (f - i as f32) }
pub fn ball_x(t: f32) -> f32 { if t < 6. { X0 + V0 * t } else { look(&track().x, t) } }
pub fn ball_y(t: f32) -> f32 { look(&track().y, t) }
pub fn ball_p(t: f32) -> Vector { Vector::new(ball_x(t), ball_y(t), 0.) }
pub fn ball_v(t: f32) -> f32 { (ball_x(t + 0.002) - ball_x(t - 0.002)) / 0.004 }
pub fn ball_vy(t: f32) -> f32 { (ball_y(t + 0.002) - ball_y(t - 0.002)) / 0.004 }
pub fn ball_angle(t: f32) -> f32 { look(&track().a, t) }
pub fn airborne(t: f32) -> bool { track().air[((t / DT) as usize).min(track().air.len() - 1)] }
pub fn hit() -> f32 { track().hit }
pub fn lx() -> f32 { track().lx }

impl Chip { fn ground(&self) -> f32 { if self.p.y < PIT + 6. { PIT } else { 0. } }
    /// 처음 바닥에 닿는 시각과 속도
    pub fn landing(&self) -> (f32, f32) { let f = self.ground() + self.size * 0.4; let s = (self.v.y * self.v.y + 2. * 9.81 * (self.p.y - f).max(0.)).sqrt(); (self.t + (self.v.y + s) / 9.81, s) }
    /// 포물선과 바닥 튕김을 닫힌 식으로 계산
    pub fn at(&self, t: f32) -> Option<(Vector, f32)> { let mut u = t - self.t; if u < 0. { return None; } let (mut p, mut v) = (self.p, self.v); let f = self.ground() + self.size * 0.4; let mut ang = 0.;
        for _ in 0..5 { let disc = v.y * v.y + 2. * 9.81 * (p.y - f).max(0.); let hit = (v.y + disc.sqrt()) / 9.81; if u <= hit { p += v * u; p.y -= 4.905 * u * u; return Some((p, ang + self.spin * u)); } p += v * hit; p.y = f; ang += self.spin * hit; v = Vector::new(v.x * 0.55, disc.sqrt() * 0.32, v.z * 0.55); u -= hit; if v.y < 0.25 { break; } }
        let s = (1. - (-u * 5.).exp()) / 5.; p.x += v.x * s; p.z += v.z * s; Some((p, ang)) } }

pub fn run() -> Sim {
    let mut w = PhysicsWorld::default(); w.integration_parameters.dt = 1. / HZ; w.gravity = Vector::new(0., -9.81, 0.); let mut rng = Rng(11); let mut bodies = vec![]; let mut handles: Vec<RigidBodyHandle> = vec![];
    let fixed = |w: &mut PhysicsWorld, p: Vector, h: Vector| { w.colliders.insert(ColliderBuilder::cuboid(h.x, h.y, h.z).translation(p).friction(0.75).restitution(0.12).collision_groups(InteractionGroups::new(Group::GROUP_1, Group::ALL, InteractionTestMode::And)).build()); };
    fixed(&mut w, Vector::new(10., -0.5, 0.), Vector::new(70., 0.5, 4.6)); fixed(&mut w, Vector::new(10., -0.62, 40.), Vector::new(70., 0.5, 36.)); fixed(&mut w, Vector::new(8., 2.3, -4.35), Vector::new(68., 2.3, 0.1)); fixed(&mut w, Vector::new(8., 4.75, 0.), Vector::new(68., 0.15, 4.6)); fixed(&mut w, Vector::new(8., 0.05, 4.55), Vector::new(68., 0.13, 0.12));
    fixed(&mut w, Vector::new(111., PIT - 0.5, 0.), Vector::new(40., 0.5, 30.)); fixed(&mut w, Vector::new(PIT_X[0] - 0.5, PIT * 0.5, 0.), Vector::new(0.5, -PIT * 0.5, 30.));
    for k in 0..12 { let (a, b) = (RAMP[0] + k as f32 * 0.75, RAMP[0] + (k + 1) as f32 * 0.75); let (ya, yb) = (ramp_y(a), ramp_y(b)); let th = ((yb - ya) / (b - a)).atan(); w.colliders.insert(ColliderBuilder::cuboid(0.385, 0.05, 2.3).position(Pose::from_parts(Vector::new((a + b) * 0.5, (ya + yb) * 0.5 - 0.05, 0.), Rotation::from_rotation_z(th))).friction(0.6).build()); }
    for k in -8..16 { for z in [-4.0f32, 4.] { fixed(&mut w, Vector::new(k as f32 * 5., 2.3, z), Vector::new(0.25, 2.3, 0.25)); } fixed(&mut w, Vector::new(k as f32 * 5., 4.38, 0.), Vector::new(0.2, 0.225, 4.)); }
    let ball = w.bodies.insert(RigidBodyBuilder::kinematic_position_based().translation(ball_p(0.)).build()); w.colliders.insert_with_parent(ColliderBuilder::ball(1.).friction(0.5).restitution(0.05).build(), ball, &mut w.bodies);
    let mut add = |w: &mut PhysicsWorld, b: Body, p: Vector, yaw: f32, c: ColliderBuilder, fix: bool| { let rb = if fix { RigidBodyBuilder::fixed() } else { RigidBodyBuilder::dynamic().sleeping(true) }; let h = w.bodies.insert(rb.translation(p).rotation(Vector::new(0., yaw, 0.)).linear_damping(0.05).angular_damping(0.25).build()); w.colliders.insert_with_parent(c.build(), h, &mut w.bodies); handles.push(h); bodies.push(b); handles.len() - 1 };
    // 벽돌벽: 길이 방향 z, 반 장씩 어긋난 쌓기. 충격점 근처는 반으로 쪼개 둔다
    { let (wi, wx) = (0, WALL); for row in 0..46 { let y = 0.05 + row as f32 * 0.0995; let mut z = -3.72 + if row % 2 == 0 { 0. } else { -0.15 }; while z < 3.72 { let (a, b) = (z.max(-3.72), (z + 0.30).min(3.72)); z += 0.30; if b - a < 0.05 { continue; } let c = (a + b) * 0.5; let half = b - a < 0.2; let near = ((y - 1.).powi(2) + c * c).sqrt() < 1.5 && rng.f() < 0.55; let sx = rng.r(-0.003, 0.003); let seed = (rng.f() * 1e9) as u32;
            let y0 = rng.f(); let col = |hz: f32| ColliderBuilder::cuboid(BRICK[0], BRICK[1], hz).density(1800.).friction(0.7).restitution(0.08);
            if half || near { for (s, k) in if half { vec![(0.0f32, 0)] } else if y0 < 0.5 { vec![(-0.1f32, 1), (0.05, 2)] } else { vec![(-0.05f32, 2), (0.1, 1)] } { add(&mut w, Body { kind: Kind::Half, seed: seed.wrapping_add(s.to_bits()), shard: k, pane: wi }, Vector::new(wx + sx, y, c + s), 0., col(HALF[k]), true); } }
            else { add(&mut w, Body { kind: Kind::Brick, seed, shard: 0, pane: wi }, Vector::new(wx + sx, y, c), 0., col(BRICK[2]), true); } } } }
    // 드럼통 삼각 대형과 2층
    for layer in 0..2 { for r in 0..(5 - layer * 2) { for c in 0..=r { let p = Vector::new(12.6 + (r + layer) as f32 * 0.60, 0.44 + layer as f32 * 0.885, (c as f32 - r as f32 * 0.5) * 0.66 + 0.05); let yaw = rng.r(0., 6.); add(&mut w, Body { kind: Kind::Barrel, seed: (rng.f() * 1e9) as u32, shard: 0, pane: 0 }, p, yaw, ColliderBuilder::cylinder(0.435, 0.29).density(260.).friction(0.45).restitution(0.25), true); } } }
    // 유리: 파편마다 볼록 껍질
    let mut shards = vec![]; for (i, px) in PANES.iter().enumerate() { for poly in fracture(-2.5, 2.5, 0.06, 3.46, (0., 1.0), 100 + i as u32) { let n = poly.len() as f32; let c = poly.iter().fold((0., 0.), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n)); let local: Vec<_> = poly.iter().map(|p| (p.0 - c.0, p.1 - c.1)).collect(); let pts: Vec<Vector> = local.iter().flat_map(|p| [-PANE_T, PANE_T].map(|x| Vector::new(x, p.1 * 0.97, p.0 * 0.97))).collect();
        let col = ColliderBuilder::convex_hull(&pts).unwrap_or(ColliderBuilder::ball(0.012)).density(2500.).friction(0.35).restitution(0.12).collision_groups(InteractionGroups::new(Group::GROUP_2, Group::GROUP_1 | Group::GROUP_3, InteractionTestMode::And));
        add(&mut w, Body { kind: Kind::Shard, seed: (rng.f() * 1e9) as u32, shard: shards.len(), pane: i }, Vector::new(*px, c.1, c.0), 0., col, true); shards.push(local); } }
    // 목재 더미: 각목을 가로세로로 번갈아 쌓는다. 구가 지나갈 높이의 각목은 토막 낼 자리를 미리 정해 둔다
    let mut beams: Vec<Beam> = vec![]; let mut pieces: Vec<Piece> = vec![]; { let hs = 0.08; for layer in 0..15 { let y = hs + 0.001 + layer as f32 * 0.162; let cross = layer % 2 == 0; let reach = (1. - (y - 1.) * (y - 1.)).max(0.).sqrt(); let n = if cross { 11 } else { 13 };
        for k in 0..n { let off = (k as f32 - (n - 1) as f32 * 0.5) * if cross { 0.182 } else { 0.345 } + rng.r(-0.006, 0.006); let half = if cross { 2.15 + rng.r(-0.10, 0.10) } else { 1.0 + rng.r(-0.05, 0.05) }; let shift = rng.r(-0.05, 0.05); let c = if cross { Vector::new(PILE + off, y, shift) } else { Vector::new(PILE + shift, y, off) }; let yaw = if cross { 0. } else { std::f32::consts::FRAC_PI_2 } + rng.r(-0.012, 0.012); let seed = (rng.f() * 1e9) as u32;
            let hitme = reach > 0.12 && (cross || off.abs() < reach); let mut cuts = vec![]; if hitme { if cross { let m = rng.r(0.25, 1.0) * reach.max(0.5); cuts = vec![-m + rng.r(-0.2, 0.2), m + rng.r(-0.2, 0.2)]; if rng.f() < 0.6 { cuts.insert(1, rng.r(-0.2, 0.2)); } } else { cuts = vec![rng.r(-0.45, 0.45)]; } }
            let front = if cross { PILE + off - hs } else { PILE + shift - half }; let breaks = if hitme { (front - if cross { reach } else { (reach * reach - off * off).max(0.).sqrt() } - X0) / V0 + rng.r(0., 0.004) } else { 1e9 };
            let mut ends = vec![-half]; ends.extend(cuts); ends.push(half); let q = Rotation::from_rotation_y(yaw); let mut idx0 = 0; for w2 in 0..ends.len() - 1 { let (a, b) = (ends[w2], ends[w2 + 1]); let jag = [if w2 == 0 { 0. } else { 0.075 }, if w2 + 2 == ends.len() { 0. } else { 0.075 }]; let ph = Vector::new(hs, hs, (b - a) * 0.5); let local = Vector::new(0., 0., (a + b) * 0.5); let col = ColliderBuilder::cuboid(hs - 0.001, hs - 0.0015, ph.z - 0.004).density(430.).friction(0.62).restitution(0.12);
                let id = add(&mut w, Body { kind: Kind::Wood, seed, shard: pieces.len(), pane: beams.len() }, c + q * local, yaw, col, true); if w2 == 0 { idx0 = id; } pieces.push(Piece { half: ph, jag }); }
            beams.push(Beam { breaks, first: idx0, off: Vector::new(0., 0., (ends[0] + ends[1]) * 0.5), cross, seed, half: Vector::new(hs, hs, half) }); } } }
    // 격납고 바닥에 놓인 드럼통과 강철 상자: 추락 충격에 튀어 오른다
    { let c = lx(); for (dx, dz, crate_) in [(-3.4f32, -4.6f32, false), (-2.7, -5.0, false), (-3.2, -5.4, false), (1.2, -6.4, true), (2.6, -6.9, true), (1.9, -8.3, true), (-6.8, 2.9, false), (-7.5, 2.4, false), (-7.3, 3.4, false), (-8.6, -3.2, true), (-10.2, -2.6, true), (-9.5, 5.4, true), (6.4, -5.2, false), (7.0, -5.8, false), (-5.0, 7.2, false), (-12.5, 0.9, false), (-13.1, 1.7, false), (4.4, -9.8, true), (-1.0, -10.6, false), (-14.6, -7.2, true)] { let seed = (rng.f() * 1e9) as u32; let yaw = rng.r(0., 6.); if crate_ { add(&mut w, Body { kind: Kind::Crate, seed, shard: 0, pane: 0 }, Vector::new(c + dx, PIT + 0.451, dz), yaw, ColliderBuilder::cuboid(0.62, 0.45, 0.45).density(350.).friction(0.5).restitution(0.18), true); } else { add(&mut w, Body { kind: Kind::Drum, seed, shard: 0, pane: 0 }, Vector::new(c + dx, PIT + 0.441, dz), yaw, ColliderBuilder::cylinder(0.435, 0.29).density(260.).friction(0.45).restitution(0.28), true); } } }
    // 부러질 각목은 부러지기 전까지 하나의 강체로 움직인다. 토막 강체는 그때까지 꺼 두고, 부러지는 순간 같은 자리에서 이어받는다
    struct Whole { h: Option<RigidBodyHandle>, ids: Vec<(usize, Vector)>, vel: Vector } let mut wr = Rng(4242);
    let mut whole: Vec<Whole> = beams.iter().enumerate().map(|(bi, bm)| { let ids: Vec<(usize, Vector)> = { let mut z = -bm.half.z; (bm.first..).take_while(|&i| i < bodies.len() && bodies[i].pane == bi).map(|i| { let l = pieces[bodies[i].shard].half.z; let c = z + l; z += 2. * l; (i, Vector::new(0., 0., c)) }).collect() }; if bm.breaks > 1e8 { return Whole { h: None, ids, vel: Vector::ZERO }; }
        let (p, q) = { let rb = &w.bodies[handles[bm.first]]; (rb.translation() - *rb.rotation() * bm.off, *rb.rotation()) }; let h = w.bodies.insert(RigidBodyBuilder::fixed().pose(Pose::from_parts(p, q)).linear_damping(0.05).angular_damping(0.25).build()); w.colliders.insert_with_parent(ColliderBuilder::cuboid(0.079, 0.0785, bm.half.z - 0.004).density(430.).friction(0.62).restitution(0.12).build(), h, &mut w.bodies);
        for &(i, _) in &ids { w.bodies[handles[i]].set_enabled(false); } Whole { h: Some(h), ids, vel: Vector::ZERO } }).collect();
    let shatter = PANES.map(|x| (x - PANE_T - 1. - X0) / V0); let steps = (SIM_END * HZ) as usize; let mut poses = Vec::with_capacity(steps); let mut events = vec![]; let mut chips: Vec<Chip> = vec![]; let mut vel = vec![Vector::ZERO; handles.len()];
    let start: Vec<Vector> = handles.iter().map(|h| w.bodies[*h].translation()).collect();
    for s in 0..steps { let t = (s + 1) as f32 / HZ;
        w.bodies[ball].set_next_kinematic_position(Pose::from_parts(ball_p(t), Rotation::from_rotation_z(ball_angle(t))));
        for (i, b) in bodies.iter().enumerate() { if b.kind == Kind::Shard && !w.bodies[handles[i]].is_dynamic() { let d = ((start[i].y - 1.).powi(2) + start[i].z.powi(2)).sqrt(); let far = ((d - 1.0) / 2.2).clamp(0., 1.); let at = shatter[b.pane] + 0.0015 + d * 0.004 + if d < 1.05 { 0. } else { 0.02 + 0.55 * far * hash(b.seed) };
            if t >= at { let rb = &mut w.bodies[handles[i]]; rb.set_body_type(RigidBodyType::Dynamic, true); let out = Vector::new(0., start[i].y - 1., start[i].z).normalize_or_zero(); let core = (1. - d / 1.15).max(0.); let mid = (1. - (d - 0.9).abs() / 0.8).max(0.);
                // 가운데는 구와 함께 튀어 나가고, 둘레는 끌려 나가다 떨어지고, 바깥은 잠시 서 있다 무너진다
                rb.set_linvel(Vector::new(core * rng.r(9., 24.) + mid * rng.r(0.5, 6.) + 0.2, -0.2, 0.) + out * (core * rng.r(1., 8.) + mid * rng.r(0.3, 3.)) + rng.dir() * (0.15 + 1.6 * core), true); rb.set_angvel(rng.dir() * (0.6 + 22. * core * rng.f() + 7. * mid * rng.f()), true);
                let n = if d < 1.1 { 16 } else { 3 }; for _ in 0..n { let back = rng.f() < 0.22; let vx = if back { -rng.r(1., 7.) } else { rng.r(4., 27.) * (0.25 + core) }; chips.push(Chip { t: at + rng.r(0., 0.012), p: start[i] + Vector::new(0., rng.r(-0.06, 0.06), rng.r(-0.06, 0.06)), v: Vector::new(vx, 0., 0.) + out * rng.r(0., 8.) * (0.2 + core) + rng.dir() * 2.2, size: 0.0022 + 0.011 * rng.f().powi(3), axis: rng.dir(), spin: rng.r(5., 60.), mat: 5, var: (rng.f() * 6.) as u32 }); } } } }
        // 벽과 드럼통은 부딪히기 직전에 깨어나고, 충격점의 벽돌은 제각각 튀어 나간다
        for (i, b) in bodies.iter().enumerate() { if b.kind == Kind::Shard || w.bodies[handles[i]].is_dynamic() || !w.bodies[handles[i]].is_enabled() { continue; } let far = (start[i].x - lx()).hypot(start[i].z); let at = match b.kind { Kind::Barrel => 2.78, Kind::Wood => WOOD_T - 0.012, Kind::Drum | Kind::Crate => hit() + far / 42., _ => (WALL - BRICK[0] - 1. - X0) / V0 - 0.004 }; if t < at { continue; }
            if b.kind == Kind::Wood { w.bodies[handles[i]].set_body_type(RigidBodyType::Dynamic, true); continue; }
            if matches!(b.kind, Kind::Drum | Kind::Crate) { let rb = &mut w.bodies[handles[i]]; rb.set_body_type(RigidBodyType::Dynamic, true); let k = (-far * 0.075).exp() * if b.kind == Kind::Crate { 0.75 } else { 1. }; rb.set_linvel(Vector::new(rng.r(-0.4, 0.4), 5.4 * k * rng.r(0.8, 1.2), rng.r(-0.4, 0.4)), true); rb.set_angvel(rng.dir() * 3.2 * k, true); continue; }
            let rb = &mut w.bodies[handles[i]]; rb.set_body_type(RigidBodyType::Dynamic, true); if b.kind == Kind::Barrel { continue; } let d = ((start[i].y - 1.).powi(2) + start[i].z.powi(2)).sqrt(); let k = (1. - d / 1.30).max(0.); if k <= 0. { continue; }
            let out = Vector::new(0., start[i].y - 1., start[i].z).normalize_or_zero(); rb.set_linvel(Vector::new(rng.r(5., 21.) * k.sqrt(), 0., 0.) + out * rng.r(0., 7.) * k + rng.dir() * rng.r(0., 3.5) * k, true); rb.set_angvel(rng.dir() * rng.r(2., 26.) * k, true); }
        // 화면이 바뀌는 사이(5.13~5.36초)에 유리보다 먼저 유리에 닿을 토막만 치운다. 구 옆과 뒤에서 함께 날던 토막은 다음 컷까지 이어진다
        if (t - 5.22).abs() < 0.5 / HZ { let bx = ball_x(t); for (i, b) in bodies.iter().enumerate() { if b.kind == Kind::Wood { let rb = &mut w.bodies[handles[i]]; let (p, v) = (rb.translation(), rb.linvel()); if p.x + v.x.max(0.) * 0.42 > PANES[0] - 1.6 || (p.x > bx && p.z.hypot(p.y - 1.) < 1.25) { rb.set_body_type(RigidBodyType::Fixed, false); rb.set_position(Pose::from_parts(Vector::new(20., -40., i as f32), Rotation::IDENTITY), false); } } } }
        // 각목이 부러지는 순간: 구에 닿거나 앞의 각목에 세게 떠밀리면 휘다 못해 꺾인다. 토막은 통짜일 때의 자세와 속도를 그대로 이어받는다
        for (bi, bm) in beams.iter_mut().enumerate() { let Some(h) = whole[bi].h else { continue }; if t < WOOD_T - 0.012 { continue; } if !w.bodies[h].is_dynamic() { w.bodies[h].set_body_type(RigidBodyType::Dynamic, true); }
            let (c, q, v0, av) = { let rb = &w.bodies[h]; (rb.translation(), *rb.rotation(), rb.linvel(), rb.angvel()) }; let ax = q * Vector::Z; let bp = ball_p(t); let near = c + ax * (bp - c).dot(ax).clamp(-bm.half.z, bm.half.z); let touch = (near - bp).length() < 1.075; let push = v0.length() > if bm.cross { 2.6 + 1.6 * hash(bm.seed) } else { 9. };
            if !touch && !push { continue; } bm.breaks = s as f32 / HZ; whole[bi].h = None; w.bodies[h].set_enabled(false); let force = if touch { 1. } else { 0.45 };
            for &(i, off) in &whole[bi].ids { let p = c + q * off; let d = Vector::new(0., p.y - 1., p.z); let l = d.length(); let k = (1.25 - 0.62 * l).clamp(0.12, 1.) * force; let out = d.normalize_or_zero(); let vp = v0 + av.cross(q * off); let (hz, jag) = { let pc = &pieces[bodies[i].shard]; (pc.half.z, pc.jag) }; let hold = 1. - 0.55 * (l / 2.2).min(1.); /* 양 끝 토막은 관성 때문에 뒤처진다 */
                let rb = &mut w.bodies[handles[i]]; rb.set_enabled(true); rb.set_body_type(RigidBodyType::Dynamic, true); rb.set_position(Pose::from_parts(p, q), true); let kick = Vector::new(wr.r(2., 10.) * k, wr.r(0., 4.5) * k, 0.) + out * wr.r(2., 8.) * k + wr.dir() * 0.8; rb.set_linvel(vp * hold + kick, true);
                // 가운데가 앞으로 밀리며 꺾이므로 바깥 토막은 부러진 끝이 앞서도록 돈다
                let fold = if bm.cross { Vector::new(0., -off.z.signum() * (off.z.abs() / bm.half.z) * wr.r(2., 7.) * force, 0.) } else { Vector::ZERO }; rb.set_angvel(av + fold + wr.dir() * wr.r(1., 9.) * k, true); vel[i] = vp;
                for (e, &j) in jag.iter().enumerate() { if j == 0. { continue; } let tip = p + q * Vector::new(0., 0., if e == 0 { -hz } else { hz }); for _ in 0..9 { chips.push(Chip { t: bm.breaks + wr.r(0., 0.02), p: tip + wr.dir() * 0.08, v: Vector::new(wr.r(2., 22.) * k, wr.r(-1., 5.) * k.sqrt(), 0.) + out * wr.r(0., 8.) * k + wr.dir() * 2.5, size: 0.004 + 0.020 * wr.f().powi(3), axis: wr.dir(), spin: wr.r(4., 40.), mat: 18, var: (wr.f() * 6.) as u32 }); } } } }
        // 목재에서 난수를 얼마나 쓰든 뒤 장면(유리, 추락)은 그대로 유지한다
        if (t - 5.0).abs() < 0.5 / HZ { rng = Rng(4058114712); }
        w.step();
        let mut frame = Vec::with_capacity(handles.len());
        for (i, h) in handles.iter().enumerate() { let rb = &w.bodies[*h]; let (p, q, v) = (rb.translation(), rb.rotation(), rb.linvel()); frame.push([p.x, p.y, p.z, q.x, q.y, q.z, q.w]); let dv = (v - vel[i]).length(); vel[i] = v;
            if dv > 0.5 && rb.is_dynamic() && rb.is_enabled() { events.push(Event { t, p, dv, kind: bodies[i].kind, v });
                // 바닥에 떨어진 유리는 한 번 더 부서진다
                if bodies[i].kind == Kind::Shard && dv > 2.2 && p.y < 0.35 { for _ in 0..9 { chips.push(Chip { t, p, v: Vector::new(v.x * 0.5, rng.r(0.4, 2.8), v.z * 0.5) + rng.dir() * 1.8, size: 0.002 + 0.008 * rng.f().powi(2), axis: rng.dir(), spin: rng.r(5., 50.), mat: 5, var: (rng.f() * 6.) as u32 }); } }
                if matches!(bodies[i].kind, Kind::Brick | Kind::Half) && dv > 2.0 && t < 4.6 { let n = (dv * 0.35).min(5.) as usize; for _ in 0..n { if chips.len() < 14000 { chips.push(Chip { t: t + rng.r(0., 0.01), p: p + rng.dir() * 0.08, v: v * rng.r(0.3, 1.1) + rng.dir() * rng.r(0.5, 4.), size: 0.005 + 0.034 * rng.f().powi(4), axis: rng.dir(), spin: rng.r(4., 45.), mat: 6, var: (rng.f() * 6.) as u32 }); } } } } }
        // 아직 통짜인 각목의 토막은 통짜의 자세를 따라간다
        for wh in whole.iter_mut() { let Some(h) = wh.h else { continue }; let rb = &w.bodies[h]; let (c, q, v) = (rb.translation(), *rb.rotation(), rb.linvel()); for &(i, off) in &wh.ids { let p = c + q * off; frame[i] = [p.x, p.y, p.z, q.x, q.y, q.z, q.w]; } let dv = (v - wh.vel).length(); wh.vel = v; if dv > 0.5 && rb.is_dynamic() { events.push(Event { t, p: c, dv, kind: Kind::Wood, v }); } }
        poses.push(frame);
        if s % 240 == 0 { eprintln!("물리 {:.0}초: 충돌 {} 파편 {}", t, events.len(), chips.len()); } }
    // 추락 충격에 바닥에서 튀어 오르는 부스러기
    for _ in 0..2600 { let a = rng.r(0., std::f32::consts::TAU); let rad = 0.8 + 14. * rng.f().powf(0.8); let k = (-rad * 0.10).exp(); let out = Vector::new(a.cos(), 0., a.sin()); chips.push(Chip { t: hit() + 0.002 + rad / 42. + rng.r(0., 0.02), p: Vector::new(lx(), PIT + 0.02, 0.) + out * rad, v: out * rng.r(0., 7.) * (-rad * 0.5).exp() + Vector::new(0., rng.r(0.8, 6.0) * k, 0.) + rng.dir() * 0.5, size: 0.003 + 0.016 * rng.f().powi(3), axis: rng.dir(), spin: rng.r(4., 40.), mat: 13, var: (rng.f() * 6.) as u32 }); }
    for (bi, bm) in beams.iter_mut().enumerate() { if whole[bi].h.is_some() { bm.breaks = SIM_END + 1.; } }
    Sim { bodies, poses, events, chips, shards, shatter, beams, pieces }
}
impl Sim { pub fn pose(&self, i: usize, t: f32) -> (Vector, Rotation) { let f = (t * HZ - 1.).clamp(0., self.poses.len() as f32 - 1.001); let (k, u) = (f as usize, f.fract()); let (a, b) = (&self.poses[k][i], &self.poses[k + 1][i]); let q = |a: &[f32; 7]| Rotation::from_xyzw(a[3], a[4], a[5], a[6]);
    (Vector::new(a[0], a[1], a[2]).lerp(Vector::new(b[0], b[1], b[2]), u), q(a).slerp(q(b), u)) } }
