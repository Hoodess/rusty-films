//! 강철 구: Rust가 물리·먼지·연출을 계산하고, C++가 레이트레이싱으로 촬영한다.
mod film; mod geom; mod sim; mod smoke; mod sound; mod xmas;
use film::*; use geom::*; use rapier3d::math::{Rotation, Vector as V}; use rayon::prelude::*; use sim::*;
use std::{ffi::c_void, io::Write, process::{Command, Stdio}, sync::mpsc, time::Instant};
#[repr(C)] #[derive(Clone, Copy)] struct Inst { r: [[f32; 4]; 3], mesh: u32, mat: u32, seed: u32, p: f32 }
#[repr(C, align(16))] #[derive(Clone, Copy)] struct Cam { pos: [f32; 4], right: [f32; 4], up: [f32; 4], fwd: [f32; 4] }
#[repr(C, align(16))] #[derive(Clone, Copy)] struct FrameU { w: u32, h: u32, spp: u32, subs: u32, frame: u32, sub: u32, nmesh: u32, flags: u32, sun: [f32; 4], lo: [f32; 4], hi: [f32; 4], misc: [f32; 4], x: [f32; 4], g: [f32; 4] }
unsafe extern "C" {
    fn rt_new(w: i32, h: i32, slots: i32, src: *const i8) -> *mut c_void;
    fn rt_mesh(r: *mut c_void, p: *const f32, n: *const f32, nv: i32, i: *const u32, ni: i32) -> i32;
    fn rt_commit(r: *mut c_void, max: i32, subs: i32, x: i32, y: i32, z: i32) -> i32;
    fn rt_volume(r: *mut c_void, x: i32, y: i32, z: i32);
    fn rt_trace(r: *mut c_void, slot: i32, f: *const FrameU, c: *const Cam, i: *const Inst, n: i32, vol: *const u16) -> i32;
    fn rt_finish(r: *mut c_void, slot: i32, out: *mut u8) -> i32;
}
#[derive(Clone, Copy)] struct Rt(*mut c_void);
// SAFETY: 렌더러는 슬롯별로 버퍼가 나뉘어 있고, 한 슬롯은 한 번에 한 스레드만 쓴다.
unsafe impl Send for Rt {}
impl Rt { fn mesh(&self, m: &Mesh) -> u32 { unsafe { rt_mesh(self.0, m.pos.as_ptr().cast(), m.nrm.as_ptr().cast(), m.pos.len() as i32, m.idx.as_ptr(), m.idx.len() as i32) as u32 } } }
fn inst(mesh: u32, mat: u32, p: V, q: Rotation, s: V, seed: u32, prm: f32) -> Inst { let (x, y, z) = (q * V::X * s.x, q * V::Y * s.y, q * V::Z * s.z); Inst { r: [[x.x, y.x, z.x, p.x], [x.y, y.y, z.y, p.y], [x.z, y.z, z.z, p.z]], mesh, mat, seed, p: prm } }
const AWAY: V = V::new(0., -60., 0.);

struct World { sim: Sim, stat: Vec<Inst>, rocks: Vec<(V, f32, Rotation, u32)>, sparks: Vec<Chip>, ball: u32, bricks: [u32; 8], halves: [u32; 9], barrels: [u32; 4], rock: [u32; 6], pane: u32, shard0: u32, spark: u32, floor: [u32; 2], wood0: u32, beam0: u32, splinter: u32, crate_: u32, grain: Vec<f32>, xm: xmas::Xmas, xm0: u32 }
fn build(rt: Rt, sim: Sim) -> World {
    let mut r = Rng(5); let mut stat = vec![]; let mut stat2 = vec![]; let id = Rotation::IDENTITY; let one = V::ONE;
    let mut put = |rt: Rt, h: V, bevel: f32, mat: u32, ps: Vec<V>, prm: f32, s: u32| { let m = rt.mesh(&Mesh::bevel_box(h, bevel, 1, 0., 0.)); for p in ps { stat.push(inst(m, mat, p, id, one, s.wrapping_add(p.x.to_bits()), prm)); } };
    let bays = || (-8..16).map(|k| k as f32 * 5.);
    put(rt, V::new(63., 0.1, 4.6), 0.01, 0, vec![V::new(13., -0.1, 0.)], 0., 1);
    put(rt, V::new(63., 0.15, 4.75), 0.02, 1, vec![V::new(YARD - 63., 4.75, 0.)], 0., 2); put(rt, V::new(63., 2.35, 0.1), 0.01, 1, vec![V::new(YARD - 63., 2.3, -4.35)], 0., 3);
    put(rt, V::new(0.25, 2.35, 0.25), 0.025, 1, bays().flat_map(|x| [V::new(x, 2.3, -4.), V::new(x, 2.3, 4.)]).collect(), 1., 4);
    put(rt, V::new(0.2, 0.24, 4.4), 0.02, 1, bays().map(|x| V::new(x, 4.38, 0.)).collect(), 0., 5); put(rt, V::new(63., 0.13, 0.12), 0.03, 1, vec![V::new(YARD - 63., 0.05, 4.55)], 0., 6);
    // 격납고 둘레의 땅
    let (px, pw) = ((PIT_X[0] + PIT_X[1]) * 0.5, (PIT_X[1] - PIT_X[0]) * 0.5); put(rt, V::new(2., 0.1, 27.), 0.01, 0, vec![V::new(78., -0.098, 0.)], 0., 12);
    put(rt, V::new(135., 0.2, 200.), 0.01, 10, vec![V::new(PIT_X[0] - 135., -0.32, 204.4), V::new(PIT_X[0] - 135., -0.32, -204.6)], 0., 13); put(rt, V::new(pw, 0.2, 190.), 0.01, 10, vec![V::new(px, -0.32, 190. + PIT_Z + 1.), V::new(px, -0.32, -190. - PIT_Z - 1.)], 0., 7); put(rt, V::new(80., 0.2, 400.), 0.01, 10, vec![V::new(PIT_X[1] + 81., -0.32, 0.)], 0., 8);
    // 땅에 묻힌 강철 격납고: 벽, 보강 기둥, 띠 조명, 통로, 격납문
    let hy = -PIT * 0.5; put(rt, V::new(0.5, hy + 0.15, PIT_Z + 1.), 0.03, 16, vec![V::new(PIT_X[0] - 0.5, -hy - 0.13, 0.), V::new(PIT_X[1] + 0.5, -hy - 0.13, 0.)], 0., 20); put(rt, V::new(pw + 1., hy + 0.15, 0.5), 0.03, 16, vec![V::new(px, -hy - 0.13, PIT_Z + 0.5), V::new(px, -hy - 0.13, -PIT_Z - 0.5)], 0., 21);
    let bz: Vec<f32> = (-4..=4).map(|k| k as f32 * 6.4).collect(); let bx: Vec<f32> = (0..10).map(|k| PIT_X[0] + 3.2 + k as f32 * 6.2).collect();
    put(rt, V::new(0.30, hy - 0.1, 0.34), 0.05, 16, bz.iter().filter(|z| z.abs() > 6.).flat_map(|&z| [V::new(PIT_X[0] + 0.28, -hy, z), V::new(PIT_X[1] - 0.28, -hy, z)]).collect(), 0., 22); put(rt, V::new(0.34, hy - 0.1, 0.30), 0.05, 16, bx.iter().flat_map(|&x| [V::new(x, -hy, -PIT_Z + 0.28), V::new(x, -hy, PIT_Z - 0.28)]).collect(), 0., 23);
    put(rt, V::new(0.035, 1.55, 0.05), 0.01, 17, bz.iter().filter(|z| z.abs() > 6.).map(|&z| V::new(PIT_X[0] + 0.60, PIT + 2.3, z)).collect(), 0., 24); put(rt, V::new(0.05, 1.55, 0.035), 0.01, 17, bx.iter().map(|&x| V::new(x, PIT + 2.3, -PIT_Z + 0.60)).collect(), 0., 25);
    put(rt, V::new(2.35, 0.045, 0.05), 0.01, 17, bx.iter().map(|&x| V::new(x + 3.1, -1.35, -PIT_Z + 0.06)).collect(), 0., 26); put(rt, V::new(0.05, 0.045, 2.45), 0.01, 17, bz.iter().filter(|z| z.abs() > 6.).map(|&z| V::new(PIT_X[0] + 0.06, -1.35, z + 3.2)).collect(), 0., 27);
    put(rt, V::new(0.22, 3.3, 5.3), 0.05, 16, vec![V::new(PIT_X[0] + 0.10, PIT + 3.3, 0.)], 2., 28); put(rt, V::new(0.30, 0.22, 5.8), 0.04, 16, vec![V::new(PIT_X[0] + 0.22, PIT + 6.8, 0.)], 1., 29); put(rt, V::new(0.30, 3.4, 0.24), 0.04, 16, vec![V::new(PIT_X[0] + 0.22, PIT + 3.4, -5.6), V::new(PIT_X[0] + 0.22, PIT + 3.4, 5.6)], 1., 30); put(rt, V::new(0.05, 0.06, 0.9), 0.02, 17, vec![V::new(PIT_X[0] + 0.56, PIT + 7.25, -2.4), V::new(PIT_X[0] + 0.56, PIT + 7.25, 2.4)], 1., 31);
    put(rt, V::new(pw - 1., 0.05, 0.62), 0.02, 16, vec![V::new(px, -4.55, -PIT_Z + 1.2)], 0., 32); put(rt, V::new(pw - 1., 0.018, 0.018), 0.006, 9, vec![V::new(px, -3.48, -PIT_Z + 1.78), V::new(px, -4.0, -PIT_Z + 1.78)], 0., 33); put(rt, V::new(0.016, 0.53, 0.016), 0.005, 9, (0..40).map(|k| V::new(PIT_X[0] + 1.5 + k as f32 * 1.5, -4.0, -PIT_Z + 1.78)).collect(), 0., 34);
    put(rt, V::new(0.018, 0.018, PIT_Z - 1.), 0.006, 9, vec![V::new(PIT_X[0] - 0.35, 1.05, 0.), V::new(PIT_X[0] - 0.35, 0.55, 0.)], 0., 35); put(rt, V::new(0.02, 0.54, 0.02), 0.005, 9, (-13..=13).map(|k| V::new(PIT_X[0] - 0.35, 0.52, k as f32 * 2.)).collect(), 0., 36);
    for (x, z, y, c) in [(92., -22.5, 0., 3.), (92.4, -22.3, 1., 4.), (99.5, -23., 0., 5.), (113., -22.8, 0., 4.), (113.3, -22.6, 1., 3.), (120.5, -21.8, 0., 5.), (88., 20., 0., 4.), (87.5, 23., 0., 3.)] { put(rt, V::new(3.0, 1.28, 1.22), 0.03, 16, vec![V::new(x, PIT + 1.29 + y * 2.58, z)], c, (x * 7. + z) as u32); }
    { let tank = rt.mesh(&Mesh::lathe(&(0..=24).map(|k| { let a = k as f32 / 24.; if a < 0.25 { let q = a / 0.25 * 1.5708; (1.6 * q.sin(), 0.6 - 0.6 * q.cos()) } else if a > 0.75 { let q = (1. - a) / 0.25 * 1.5708; (1.6 * q.sin(), 5.6 + 0.6 * q.cos()) } else { (1.6, 0.6 + 5. * (a - 0.25) / 0.5) } }).collect::<Vec<_>>(), 48, 0., 0.)); for x in [103.5f32, 107.2] { stat2.push(inst(tank, 16, V::new(x, PIT + 0.05, -23.6), id, one, 77, 5.)); } }
    { let prof: Vec<(f32, f32)> = (0..=48).map(|k| { let x = RAMP[0] + (RAMP[1] - RAMP[0]) * k as f32 / 48.; (x, ramp_y(x) + 0.002) }).collect(); let m = rt.mesh(&Mesh::ramp(&prof, 2.3)); stat2.push(inst(m, 1, V::ZERO, id, one, 0, 1.)); }
    for bk in 0..88 { let (w, h, d) = (r.r(6., 17.), r.r(4., 26.), r.r(6., 12.)); let z = r.r(75., 190.) * if bk < 46 { 1. } else { -1. }; let x = r.r(-150., 230.); put(rt, V::new(w, h * 0.5, d), 0.05, 11, vec![V::new(x, h * 0.5, z)], 0., (r.f() * 1e8) as u32); }
    for x in PANES { put(rt, V::new(0.035, 2.05, 0.04), 0.006, 9, vec![V::new(x, 2.05, -2.55), V::new(x, 2.05, 2.55)], 0., 8); put(rt, V::new(0.035, 0.04, 2.55), 0.006, 9, vec![V::new(x, 3.51, 0.)], 0., 9); }
    put(rt, V::new(0.62, 0.035, 0.07), 0.01, 9, bays().map(|x| V::new(x - 2.5, 4.02, 1.3)).collect(), 0., 10);
    let pipe = |rad: f32| Mesh::lathe(&[(rad, -63.), (rad, 63.)], 20, 0., 0.); for (rad, y, z) in [(0.085, 3.95, -3.35), (0.05, 4.05, -3.08), (0.05, 4.05, -2.92), (0.13, 3.85, 2.9)] { let m = rt.mesh(&pipe(rad)); stat.push(inst(m, 9, V::new(YARD - 63., y, z), Rotation::from_rotation_z(1.5707964), one, 0, 0.)); }
    let rock: [u32; 6] = std::array::from_fn(|k| rt.mesh(&Mesh::stone(k as u32 + 1)));
    let floor = [false, true].map(|h| rt.mesh(&Mesh::floor(PIT_X[0] - lx(), PIT_X[1] - lx(), PIT_Z, h)));
    stat.extend(stat2); let mut rocks = vec![]; for i in 0..3600 { let near = i < 420; let (x, z) = if near { (r.r(-4.5, -0.15), r.r(-0.9, 1.1)) } else { (r.r(-40., 79.), { let a = r.f(); if r.f() < 0.5 { -4.1 + a * a * 2.5 } else { 4.3 - a * a * 2.8 } }) }; let s = if near { 0.003 + 0.016 * r.f().powi(3) } else { 0.004 + 0.035 * r.f().powi(6) }; rocks.push((V::new(x, s * 0.45, z), s, Rotation::from_scaled_axis(r.dir() * r.r(0., 3.)), (r.f() * 1e8) as u32)); }
    let mut sparks = vec![]; let mut spark = |r: &mut Rng, t: f32, p: V, v: V, k: f32| sparks.push(Chip { t, p, v, size: k * r.r(0.0016, 0.0042), axis: V::Y, spin: r.r(0.22, 0.75), mat: 8, var: 0 });
    for e in sim.events.iter().filter(|e| e.kind == Kind::Barrel && e.dv > 5.) { for _ in 0..7 { let v = e.v * r.r(0.2, 0.9) + r.dir() * 5.; spark(&mut r, e.t, e.p, v, 1.); } }
    for _ in 0..460 { let a = r.r(0., std::f32::consts::TAU); let o = V::new(a.cos(), 0., a.sin()); let v = V::new(3.0, r.r(0.5, 8.5), 0.) + o * r.r(3., 18.); let (t, k) = (hit() + r.r(0., 0.016), r.r(1.4, 2.8)); spark(&mut r, t, V::new(lx(), PIT + 0.06, 0.) + o * 0.5, v, k); }
    let bricks = std::array::from_fn(|k| rt.mesh(&Mesh::bevel_box(V::new(BRICK[0], BRICK[1], BRICK[2]), 0.004, 9, 0.005, k as f32 + 1.))); let halves = std::array::from_fn(|k| rt.mesh(&Mesh::bevel_box(V::new(BRICK[0], BRICK[1], HALF[k % 3]), 0.004, 8, 0.008, k as f32 + 21.)));
    let barrels = std::array::from_fn(|k| { let mut p = vec![(0.0, -0.405), (0.255, -0.405), (0.268, -0.44), (0.288, -0.44), (0.29, -0.425), (0.282, -0.41)]; for i in 0..=60 { let y = -0.40 + 0.80 * i as f32 / 60.; let rib = |c: f32| (-((y - c) / 0.012).powi(2)).exp() * 0.012; p.push((0.279 + rib(-0.15) + rib(0.15), y)); } p.extend([(0.282, 0.41), (0.29, 0.425), (0.288, 0.44), (0.268, 0.44), (0.255, 0.405), (0.0, 0.405)]); rt.mesh(&Mesh::lathe(&p, 72, if k == 0 { 0.02 } else { 0.10 }, k as f32)) });
    let ball = rt.mesh(&Mesh::sphere(6, |_| 1., true)); let spark = rt.mesh(&Mesh::sphere(1, |_| 1., true)); let pane = rt.mesh(&Mesh::prism(&[(-2.5, 0.06), (2.5, 0.06), (2.5, 3.46), (-2.5, 3.46)], PANE_T));
    let mut shard0 = 0; for (i, s) in sim.shards.iter().enumerate() { let m = rt.mesh(&Mesh::prism(s, PANE_T)); if i == 0 { shard0 = m; } }
    let mut wood0 = 0; for (i, p) in sim.pieces.iter().enumerate() { let m = rt.mesh(&Mesh::timber(p.half, p.jag, i as f32 * 0.37)); if i == 0 { wood0 = m; } }
    let mut beam0 = u32::MAX; for b in &sim.beams { let k = rt.mesh(&Mesh::timber(b.half, [0., 0.], 0.)); beam0 = beam0.min(k); }
    let splinter = rt.mesh(&Mesh::bevel_box(V::new(0.16, 0.10, 1.), 0.03, 4, 0.05, 3.)); let crate_ = rt.mesh(&Mesh::bevel_box(V::new(0.62, 0.45, 0.45), 0.02, 1, 0., 0.));
    // 토막의 나뭇결이 통짜일 때와 이어지도록 각목 안에서의 위치를 넘긴다(음수만 쓴다: 양수는 부스러기 크기)
    let grain = { let mut g = vec![0f32; sim.bodies.len()]; for (bi, bm) in sim.beams.iter().enumerate() { let mut z = -bm.half.z; for i in bm.first.. { if i >= sim.bodies.len() || sim.bodies[i].kind != Kind::Wood || sim.bodies[i].pane != bi { break; } let l = sim.pieces[sim.bodies[i].shard].half.z; g[i] = -(z + l + 10.); z += 2. * l; } if bm.breaks > 1e8 { g[bm.first] = 0.; } } g };
    let xm = xmas::build(usize::MAX); let mut xm0 = u32::MAX; for m in &xm.mesh { xm0 = xm0.min(rt.mesh(m)); }
    World { xm, xm0, sim, stat, rocks, sparks, ball, bricks, halves, barrels, rock, pane, shard0, spark, floor, wood0, beam0, splinter, crate_, grain }
}
impl World {
    fn conv(&self, l: Vec<xmas::It>) -> impl Iterator<Item = Inst> + '_ { l.into_iter().map(|i| inst(if i.mesh == usize::MAX { self.ball } else { self.xm0 + i.mesh as u32 }, i.mat, i.p, i.q, i.s, i.seed, i.prm)) }
    fn night(&self, ts: &[f32], eye: V) -> (Vec<Inst>, usize) { let per: Vec<Vec<Inst>> = ts.par_iter().map(|&t| self.conv(self.xm.night(t, eye)).collect()).collect(); let n = per[0].len(); (per.concat(), n) }
    /// 셔터가 열린 동안의 순간들(ts)에 대해 같은 순서의 인스턴스 목록을 만든다
    fn instances(&self, ts: &[f32], shot: usize, cam_step: V) -> (Vec<Inst>, usize) {
        let end = ts[ts.len() - 1]; let s = &self.sim; let chips: Vec<&Chip> = s.chips.iter().filter(|c| c.t <= end).collect(); let sparks: Vec<&Chip> = self.sparks.iter().filter(|c| c.t <= end && ts[0] < c.t + c.spin).collect();
        let per: Vec<Vec<Inst>> = ts.par_iter().map(|&t| { let mut o = self.stat.clone(); let one = V::ONE;
            let dirt = 0.12 + 0.42 * ((t - 3.75) / 0.3).clamp(0., 1.) + 0.24 * ((t - 4.65) / 0.3).clamp(0., 1.); o.push(inst(self.ball, 3, ball_p(t) + V::Y * (0.012 * (noise(V::new(t * 30., 0., 0.)) - 0.5) * (ball_v(t) / 16.) * if airborne(t) { 0. } else { 1. }), Rotation::from_rotation_z(ball_angle(t)), one, 1, dirt));
            for (i, b) in s.bodies.iter().enumerate() { let (p, q) = s.pose(i, t); let k = b.seed as usize; o.push(match b.kind { Kind::Brick => inst(self.bricks[k % 8], 2, p, q, one, b.seed, 0.1497), Kind::Half => inst(self.halves[b.shard + 3 * (k % 3)], 2, p, q, one, b.seed, HALF[b.shard]), Kind::Barrel => { let hit = t > 2.86; inst(self.barrels[if hit { 1 + k % 3 } else { 0 }], 4, p, q, one, b.seed, hash(b.seed)) } Kind::Wood => { let bm = &s.beams[b.pane]; inst(self.wood0 + b.shard as u32, 18, if t < bm.breaks && bm.breaks < 1e8 { AWAY } else { p }, q, one, bm.seed, self.grain[i]) } Kind::Drum => inst(self.barrels[(k % 2) * 2], 4, p, q, one, b.seed, hash(b.seed)), Kind::Crate => inst(self.crate_, 16, p, q, one, b.seed, 3. + (k % 3) as f32),
                Kind::Shard => inst(self.shard0 + b.shard as u32, 5, if t < s.shatter[b.pane] { AWAY } else { p }, q, one, b.seed, ((s.poses[0][i][2] + 3.) * 100.).round() * 8. + 1. + s.poses[0][i][1]) }); }
            for (k, bm) in s.beams.iter().enumerate().filter(|(_, b)| b.breaks < 1e8) { let (p, q) = s.pose(bm.first, t); o.push(inst(self.beam0 + k as u32, 18, if t < bm.breaks { p - q * bm.off } else { AWAY }, q, one, bm.seed, 0.)); }
            let u = t - hit(); o.push(inst(self.floor[(u >= 0.) as usize], 12, V::new(lx(), PIT, 0.), Rotation::IDENTITY, one, 0, if u < 0. { 0. } else { u + 1e-4 }));
            for (i, x) in PANES.iter().enumerate() { o.push(inst(self.pane, 5, if t < s.shatter[i] { V::new(*x, 0., 0.) } else { AWAY }, Rotation::IDENTITY, one, 0, 2401.)); }
            for c in &chips { let (p, q) = c.at(t).map_or((AWAY, Rotation::IDENTITY), |(p, a)| (p, Rotation::from_axis_angle(c.axis, a))); o.push(inst(if c.mat == 18 { self.splinter } else { self.rock[c.var as usize % 6] }, c.mat, p, q, if c.mat == 5 || c.mat == 13 { V::new(1., 0.28, 0.75) } else if c.mat == 18 { V::new(1., 1., 2.0 + (c.var % 5) as f32) } else { one } * c.size, c.t.to_bits(), if c.mat == 18 { c.size } else { 0. })); }
            for c in &sparks { let age = (t - c.t) / c.spin; let p = c.at(t).filter(|_| age < 1.).map_or(AWAY, |x| x.0); let dt = (ts[1] - ts[0]).max(1e-5); let v = c.at(t + dt).map_or(V::ZERO, |x| x.0) - p - cam_step; /* 카메라 기준 속도로 늘여야 화면에서 이어진 선이 된다 */ let (q, l) = if age < 1. && p != AWAY && v.length() > 1e-6 { (Rotation::from_rotation_arc(V::X, v.normalize()), v.length() * 0.62) } else { (Rotation::IDENTITY, 0.) }; o.push(inst(self.spark, 8, p, q, V::new(c.size + l, c.size, c.size), 0, 700. * (1. - age.clamp(0., 1.)).powi(2))); }
            let shake = if shot == 0 { 0.042 * (1. - ((-ball_x(t) - 1.) / 27.).clamp(0., 1.)).powi(2) } else { 0. };
            for (i, &(p, sz, q, sd)) in self.rocks.iter().enumerate() { let (mut p, mut q) = (p, q); if i < 420 && shake > 0. { let f = 9. + 9. * hash(sd); let ph = t * f + hash(sd.wrapping_add(1)); let hop = (4. * ph.fract() * (1. - ph.fract())) * shake * (0.3 + hash(sd + ph.floor() as u32)); p.y += hop; p.x += 0.012 * (noise(V::new(ph, sd as f32 % 97., 0.)) - 0.5) * shake * 30.; q = Rotation::from_scaled_axis(V::new(1., 0.4, 0.7) * noise(V::new(ph * 0.7, sd as f32 % 89., 3.)) * shake * 90.) * q; } o.push(inst(self.rock[sd as usize % 6], 7, p, q, one * sz, sd, 0.)); }
            if shot >= 7 { o.extend(self.conv(self.xm.day(t, end))); }
            o }).collect(); let n = per[0].len(); (per.concat(), n) }
}
fn camera(v: &View, aspect: f32) -> Cam { let f = (v.at - v.pos).normalize(); let r0 = f.cross(V::Y).normalize(); let u0 = r0.cross(f); let (s, c) = v.roll.sin_cos(); let (r, u) = (r0 * c + u0 * s, u0 * c - r0 * s); let w = |a: V, k: f32| [a.x, a.y, a.z, k]; Cam { pos: w(v.pos, (v.fov.to_radians() * 0.5).tan() / aspect), right: w(r, v.lens), up: w(u, v.focus), fwd: w(f, v.expo) } }

fn main() {
    let mut a: std::collections::HashMap<String, String> = Default::default(); let v: Vec<String> = std::env::args().skip(1).collect(); for p in v.chunks(2) { a.insert(p[0].clone(), p.get(1).cloned().unwrap_or_default()); }
    let g = |k: &str, d: f32| a.get(k).map_or(d, |s| s.parse().unwrap()); let w = g("-w", 1920.) as usize; let tall = a.contains_key("-tall"); film::TALL.store(tall, std::sync::atomic::Ordering::Relaxed); let h = (w as f32 / if tall { 0.5625 } else { 2.388 } / 2.).round() as usize * 2; let (spp, subs) = (g("-spp", 8.) as usize, g("-subs", 8.) as usize);
    if let Some(p) = a.get("-sound") { sound::render(&sim::run(), p, a.get("-ring").map_or(1.0, |s| s.parse().unwrap())); return; }
    // 점검: 화면에 그려지는 목재가 한 순간에 건너뛰는지(구보다 훨씬 빠르게 움직이는지) 잰다
    if a.contains_key("-woodcheck") { let s = sim::run(); let (mut worst, mut jump) = ((0f32, 0f32), (0f32, 0f32)); let w: Vec<usize> = (0..s.bodies.len()).filter(|&i| s.bodies[i].kind == Kind::Wood).collect();
        for k in 1100..1300 { let t = k as f32 / HZ; if (t - 5.22).abs() < 0.01 { continue; } for &i in &w { let d = (s.pose(i, t + 1. / HZ).0 - s.pose(i, t).0).length(); if d * HZ > worst.0 { worst = (d * HZ, t); } } }
        for bm in s.beams.iter().filter(|b| b.breaks < SIM_END) { let e = 1e-4; let (p, q) = s.pose(bm.first, bm.breaks - e); let c = p - q * bm.off; let mut z = -bm.half.z; for i in bm.first.. { if i >= s.bodies.len() || s.bodies[i].kind != Kind::Wood || s.bodies[i].pane != s.bodies[bm.first].pane { break; } let l = s.pieces[s.bodies[i].shard].half.z; let d = (c + q * V::new(0., 0., z + l) - s.pose(i, bm.breaks + e).0).length(); z += 2. * l; if d > jump.0 { jump = (d, bm.breaks); } } }
        println!("부러지는 순간 가장 크게 튄 거리 {:.4} m, 가장 빠른 토막 {:.1} m/s ({:.3}초), 부러진 각목 {}", jump.0, worst.0, worst.1, s.beams.iter().filter(|b| b.breaks < SIM_END).count()); return; }
    let src = format!("#include <metal_stdlib>\nusing namespace metal;\n{}{}\0", include_str!("../native/shared.h"), include_str!("../native/scene.metal")); let rt = Rt(unsafe { rt_new(w as i32, h as i32, 3, src.as_ptr().cast()) }); assert!(!rt.0.is_null());
    let t0 = Instant::now(); let world = build(rt, sim::run()); eprintln!("물리와 형상 {:.1}초, 물체 {}개", t0.elapsed().as_secs_f32(), world.sim.bodies.len());
    assert_eq!(unsafe { rt_commit(rt.0, 60000, subs as i32, 8, 8, 8) }, 1);
    let times: Vec<(usize, f32)> = if let Some(s) = a.get("-strip") { s.split(',').map(|x| { let t: f32 = x.parse().unwrap(); ((t * FPS).round() as usize, t) }).collect() } else { ((g("-from", 0.) * FPS).round() as usize..(g("-to", DUR) * FPS).round() as usize).map(|n| (n, n as f32 / FPS)).collect() };
    let strip = a.contains_key("-strip"); let out = a.get("-o").cloned().unwrap_or("out.mp4".into()); let (tx, rx) = mpsc::channel::<(i32, usize)>(); let (fx, fr) = mpsc::channel::<i32>(); for s in 0..3 { fx.send(s).unwrap(); }
    let total = times.len(); let done = std::thread::spawn(move || { let rt = rt; let rt = &rt; let size = format!("{w}x{h}"); let mut buf = vec![0u8; w * h * 4]; let mut ff = None; let t0 = Instant::now();
        for (k, (slot, n)) in rx.into_iter().enumerate() { assert_eq!(unsafe { rt_finish(rt.0, slot, buf.as_mut_ptr()) }, 1); fx.send(slot).ok();
            let spawn = |args: &[&str]| Command::new("ffmpeg").args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &size, "-r", "24", "-i", "-"]).args(args).stdin(Stdio::piped()).spawn().unwrap();
            if strip { let mut c = spawn(&["-frames:v", "1", &format!("{out}_{n:04}.png")]); c.stdin.take().unwrap().write_all(&buf).unwrap(); c.wait().unwrap(); }
            else { let c = ff.get_or_insert_with(|| spawn(&["-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-c:v", "libx264", "-preset", "medium", "-crf", "9", "-movflags", "+faststart", &out])); c.stdin.as_mut().unwrap().write_all(&buf).unwrap(); }
            if k % 24 == 0 || k + 1 == total { eprintln!("프레임 {}/{} {:.1}초", k + 1, total, t0.elapsed().as_secs_f32()); } }
        if let Some(mut c) = ff { drop(c.stdin.take()); c.wait().unwrap(); } });
    let mut smoke = smoke::Smoke::hall(); let mut pit = false; let mut steam = false; let vol = |s: &smoke::Smoke| unsafe { rt_volume(rt.0, s.n[0] as i32, s.n[1] as i32, s.n[2] as i32) }; vol(&smoke); let aspect = w as f32 / h as f32;
    for (n, t) in times { let i = shot_of(t); let u = t - SHOTS[i].from; let ut: Vec<f32> = (0..subs).map(|s| u + 0.5 / FPS * (s as f32 + 0.5) / subs as f32).collect(); let ts: Vec<f32> = ut.iter().map(|&u| sim_time(i, u)).collect();
        let xm = i == 9; let (insts, count) = if xm { let e = view(i, ut[0], ts[0]).pos; world.night(&ut.iter().map(|u| u + SHOTS[9].from).collect::<Vec<_>>(), e) } else { world.instances(&ts, i, (view(i, ut[subs - 1], ts[subs - 1]).pos - view(i, ut[0], ts[0]).pos) / (subs - 1) as f32) }; let cams: Vec<Cam> = ut.iter().zip(&ts).map(|(&u, &s)| camera(&view(i, u, s), aspect)).collect(); if i >= 7 && !pit { smoke = smoke::Smoke::pit(); vol(&smoke); pit = true; } if xm && !steam { smoke = smoke::Smoke::steam(); vol(&smoke); steam = true; } smoke.advance(&world.sim, ts[0]); let l = |v: V| [v.x, v.y, v.z, 0.];
        let (sun, sw) = if xm { xmas::sun(t) } else { (film::sun(i), g("-sun", 7.)) }; let c0 = xmas::c0(); let m = xmas::mood(t); let mut lo = l(smoke.lo); lo[3] = fade(t); let f = FrameU { w: w as u32, h: h as u32, spp: spp as u32, subs: subs as u32, frame: n as u32, sub: 0, nmesh: if xm { world.xm.lamps() as u32 } else { 0 }, flags: if xm { 2 } else if i >= 7 { 1 } else { 0 }, sun: [sun.x, sun.y, sun.z, sw], lo, hi: { let mut h = l(smoke.hi()); h[3] = if xm { xmas::storm(t) } else { 0. }; h }, misc: [ts[0], if i >= 7 { xmas::fog(t) } else { 0.007 }, if xm { 1.6 } else { g("-dust", 2.6) }, 0.035], x: if xm { m } else { [ts[0] - hit(), 1., 0., 0.] }, g: if xm { [c0.x, c0.y + xmas::CY, c0.z, xmas::RI] } else { [c0.x, c0.y, c0.z, 1.] } };
        let slot = fr.recv().unwrap(); assert_eq!(unsafe { rt_trace(rt.0, slot, &f, cams.as_ptr(), insts.as_ptr(), count as i32, smoke.half().as_ptr()) }, 1); tx.send((slot, n)).unwrap(); }
    drop(tx); done.join().unwrap();
}
