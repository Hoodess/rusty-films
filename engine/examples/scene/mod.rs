//! 엔진 기능을 한 번에 쓰는 예제 장면: 삼각형, 털실, 모래알, 유리, 금속, 파일에서 읽은 모형
use rustpp::*; use rustpp::mesh::{Rng, hash}; use std::f32::consts::TAU;
pub const FPS: u32 = 24;
pub struct Scene { floor: u32, knit: u32, ball: u32, vase: Vec<u32>, pile: Vec<Grain>, fall: Vec<(f32, f32, f32, f32, u32)> }
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
fn sand(u: f32, k: f32) -> u32 { let c = [[0.80, 0.26, 0.12], [0.93, 0.62, 0.20], [0.90, 0.80, 0.62], [0.07, 0.30, 0.34]][((u * 3.999) as usize).min(3)]; rgb(c.map(|v| v * (0.7 + 0.5 * k))) }
impl Scene {
    pub fn new(r: &mut Renderer, subs: u32) -> Self {
        let floor = r.mesh(&Mesh::bevel_box(V(40., 0.5, 40.), 0.01, 1, 0., 0.)); let ball = r.mesh(&Mesh::sphere(6, |_| 1., true));
        // 뜨개천: 줄마다 실 한 가닥, 코마다 고리 하나
        let (cols, rows, pp, w) = (46, 44, 18, 0.034f32); let mut c = Curves::default(); let surf = |x: f32, z: f32| V(x, 0.045 + 0.10 * (0.5 + 0.5 * (x * 5.2 + z * 2.1).sin()) * (0.5 + 0.5 * (z * 4.3 - x * 1.7).cos()), z);
        for j in 0..rows { let line: Vec<_> = (0..cols * pp).map(|i| { let t = i as f32 / pp as f32 * TAU; let x = (t + 1.5 * (2. * t).sin()) / TAU * w - 0.78; let z = 0.62 - (j as f32 * 5. + 4. * t.cos()) / TAU * w; let e = 0.01; let n = (surf(x, z + e) - surf(x, z - e)).cross(surf(x + e, z) - surf(x - e, z)).normalize(); let n = if n.y < 0. { -n } else { n };
                let st = (i + pp / 2) / pp; let k = (st as i32 + if (j / 6) % 2 == 0 { j } else { 43 - j } as i32).rem_euclid(12); let col = if k < 3 { [0.88, 0.80, 0.66] } else if k < 6 { [0.80, 0.24, 0.10] } else { [0.05, 0.16, 0.26] }; (surf(x, z) - n * (2. * t).cos() / TAU * w * 1.75, col) }).collect(); c.yarn(&line, 1.72 / TAU * w, 3.4 / w, 30, cols as u32 * 50, j as u32); }
        let knit = r.curves(&c);
        // 도자기: 식으로 만들어 .glb로 저장한 뒤 다시 읽는다. 블렌더 모형도 같은 길로 들어온다
        let prof: Vec<(f32, f32)> = (0..=60).map(|k| { let y = k as f32 / 60.; (0.10 + 0.17 * (y * 2.75 + 0.25).sin().max(0.) - 0.045 * (y * 9. - 7.2).max(0.).min(1.), y * 0.62) }).chain((0..=30).map(|k| { let y = 1. - k as f32 / 30. * 0.8; (0.088 + 0.17 * (y * 2.75 + 0.25).sin().max(0.) - 0.045 * (y * 9. - 7.2).max(0.).min(1.), y * 0.62) })).collect();
        std::fs::create_dir_all("out").unwrap(); model::save("out/vase.glb", &[Part { name: "vase".into(), mesh: Mesh::lathe(&prof, 128, 0., 0.), color: [0.1, 0.3, 0.3], metal: 0., rough: 0.2 }]).unwrap(); let vase = model::load("out/vase.glb").unwrap().iter().map(|p| r.mesh(&p.mesh)).collect();
        // 모래 더미와 그 위로 쏟아지는 알갱이
        let mut g = Rng(3); let mut pile = vec![]; let (h, rad) = (0.26f32, 0.44f32); while pile.len() < 330_000 { let (x, z, y) = (g.r(-rad, rad), g.r(-rad, rad), g.f() * h); let l = (x * x + z * z).sqrt(); let top = h * (1. - l / rad) - 0.016 * hash((l * 40.) as u32); if y > top || y < top - 0.03 { continue; } let s = g.r(0.0020, 0.0032); let u = y / h + 0.10 * (rustpp::mesh::noise(V(x * 9., y * 9., z * 9.)) - 0.5); pile.push(Grain { p: [x + 0.86, y + s, z + 0.02], r: s, v: [0.; 3], col: sand((u * 1.05).clamp(0., 1.), g.f()) }); }
        let fall = (0..9000).map(|_| (g.f(), g.r(-0.016, 0.016), g.r(-0.016, 0.016), g.r(0.002, 0.0032), sand(g.r(0.6, 0.99), g.f()))).collect(); r.commit(include_str!("scene.metal"), 16, 340_000, subs); Scene { floor, knit, ball, vase, pile, fall } }
    pub fn shot(&self, frame: u32, subs: u32) -> Shot {
        let t0 = frame as f32 / FPS as f32; let open = 0.5 / FPS as f32; let at = |k: u32| t0 + open * (k as f32 + 0.5) / subs as f32; let id = Quat::IDENTITY;
        let view = |t: f32| { let a = -0.20 + 0.10 * t; let pos = V(2.75 * a.sin() + 0.10, 0.95, 2.75 * a.cos()); let look = V(0.10, 0.17, 0.); View { pos, at: look, fov: 32., roll: 0., lens: 0.022, focus: (look - pos).length() - 0.12, expo: 0.95 } };
        let insts = |t: f32| { let x = 0.05 + 0.32 * (t * 1.6).sin(); let mut l = vec![place(self.floor, 0, V(0., -0.5, 0.), id, Vec3::ONE), place(self.knit, 1, Vec3::ZERO, id, Vec3::ONE), place(self.ball, 3, V(x, 0.11, 0.86), Quat::from_rotation_z(-(x - 0.05) / 0.11), Vec3::splat(0.11)), place(self.ball, 4, V(0.33, 0.17, 0.42), id, Vec3::splat(0.17))]; l.extend(self.vase.iter().map(|&m| place(m, 5, V(0.16, 0.002, -0.62), id, Vec3::splat(1.15)))); l };
        let mut s = Shot::new(view(t0), insts(t0)); s.views = (0..subs).map(|k| view(at(k))).collect(); s.insts = (0..subs).map(|k| insts(at(k))).collect(); s.grain_mat = 2; s.sun_dir = V(-0.62, 0.66, 0.42); s.sun = 1.6; s.vignette = 0.35; s.grains = self.pile.clone();
        s.grains.extend(self.fall.iter().map(|&(ph, x, z, r, col)| { let y = |t: f32| { let a = (ph + t * 1.9).fract() * 0.53; (1.62 - 4.9 * a * a, a) }; let (y0, a) = y(t0); let vy = -9.8 * a * open; Grain { p: [0.86 + x * (1. + a), y0, 0.02 + z * (1. + a)], r: if y0 > 0.24 { r } else { 1e-5 }, v: [0., vy, 0.], col } })); s }
}
