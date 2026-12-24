//! 먼지: 3차원 유체 격자(반라그랑주 이류 + 압력 투영). 주차장과 격납고에 격자를 따로 둔다
use crate::geom::Rng; use crate::xmas; use crate::sim::*;
use rapier3d::math::Vector as V; use rayon::prelude::*;
pub struct Smoke { pub n: [usize; 3], pub lo: V, pub h: f32, pit: bool, steam: bool, u: [Vec<f32>; 3], pub d: Vec<f32>, p: Vec<f32>, t: f32, ev: usize }
fn samp(f: &[f32], n: [usize; 3], g: V) -> f32 { let [nx, ny, nz] = n; let row = nx * ny; let c = |v: f32, n: usize| v.clamp(0., n as f32 - 1.001); let (x, y, z) = (c(g.x, nx), c(g.y, ny), c(g.z, nz)); let (i, j, k) = (x as usize, y as usize, z as usize); let (a, b, e) = (x.fract(), y.fract(), z.fract()); let q = i + j * nx + k * row; let l = |s: f32, t: f32, w: f32| s + (t - s) * w;
    l(l(l(f[q], f[q + 1], a), l(f[q + nx], f[q + nx + 1], a), b), l(l(f[q + row], f[q + row + 1], a), l(f[q + row + nx], f[q + row + nx + 1], a), b), e) }
impl Smoke {
    fn make(n: [usize; 3], lo: V, h: f32, pit: bool, t: f32) -> Self { let z = || vec![0f32; n[0] * n[1] * n[2]]; Smoke { n, lo, h, pit, steam: false, u: [z(), z(), z()], d: z(), p: z(), t, ev: 0 } }
    pub fn hall() -> Self { Self::make([560, 37, 80], V::new(12., 0., -4.2), 0.125, false, 0.) }
    pub fn pit() -> Self { Self::make([210, 62, 180], V::new(lx() - 17., PIT, -14.4), 0.16, true, hit() - 0.05) }
    pub fn steam() -> Self { let mut s = Self::make([92, 44, 92], xmas::c0() + V::new(-6.9, 0.3, -6.9), 0.15, false, 100.); s.steam = true; s }
    pub fn hi(&self) -> V { self.lo + V::new(self.n[0] as f32, self.n[1] as f32, self.n[2] as f32) * self.h }
    fn splat(&mut self, p: V, r: f32, mut f: impl FnMut(&mut [Vec<f32>; 3], &mut Vec<f32>, usize, f32)) { let n0 = self.n; let g = (p - self.lo) / self.h; let n = (r / self.h).ceil() as i32; for z in -n..=n { for y in -n..=n { for x in -n..=n { let c = [g.x as i32 + x, g.y as i32 + y, g.z as i32 + z]; if c[1] < 0 || (0..3).any(|k| (k != 1 && c[k] < 1) || c[k] >= n0[k] as i32 - 1) { continue; } let w = 1. - (V::new(c[0] as f32, c[1] as f32, c[2] as f32) + V::splat(0.5) - g).length() * self.h / r; if w > 0. { f(&mut self.u, &mut self.d, c[0] as usize + c[1] as usize * n0[0] + c[2] as usize * n0[0] * n0[1], w); } } } } }
    pub fn advance(&mut self, sim: &Sim, to: f32) { while self.t < to - 1e-6 { let dt = (to - self.t).min(1. / 48.); self.step(sim, dt); } }
    fn step(&mut self, sim: &Sim, dt: f32) {
        let [nx, ny, nz] = self.n; let row = nx * ny; let h = self.h; let t = self.t + dt; self.t = t; let b = ball_p(t); let bv = ball_v(t); let mut rng = Rng((t * 1e5) as u32); let mut clear = 0f32;
        if self.steam {
            // 기관차 굴뚝에서 칙칙폭폭 끊어 뿜는 증기
            let ft = t - 100. + xmas::START; let c = xmas::chimney(ft); let puff = if ft > 17.0 + xmas::SH { (0.5 + 0.5 * (ft * std::f32::consts::TAU * 3.).sin()).powi(3) } else { 0. }; self.splat(c + V::Y * 0.1, 0.30, |u, d, q, w| { d[q] = (d[q] + dt * 26. * puff * w).min(1.6); if puff > 0.05 { u[1][q] += (2.6 - u[1][q]) * w * 0.4; } });
        } else if !self.pit {
            if b.x < self.lo.x - 3. { while self.ev < sim.events.len() && sim.events[self.ev].t <= t { self.ev += 1; } return; }
            while self.ev < sim.events.len() && sim.events[self.ev].t <= t { let e = sim.events[self.ev]; self.ev += 1; if e.dv < 0.9 { continue; } let k = match e.kind { Kind::Shard => 0.008, Kind::Barrel => 0.05, Kind::Wood => 0.16, _ => 0.72 } * (e.dv * 0.25).min(2.2); if e.kind != Kind::Shard || e.dv > 3. { self.splat(e.p, 0.36, |u, d, q, w| { d[q] = (d[q] + k * w).min(5.); for a in 0..3 { u[a][q] += (e.v[a] * 0.6 - u[a][q]) * w * 0.10; } }); } }
            if b.x < self.lo.x + 72. { self.splat(b, 1.3, |u, d, q, w| if w > 0.22 { u[0][q] = bv; u[1][q] = 0.; u[2][q] = 0.; d[q] *= 0.6; }); self.splat(b + V::new(-0.6, -0.88, 0.), 0.4, |_, d, q, w| d[q] = (d[q] + dt * 0.9 * w).min(0.5)); }
        } else {
            // 추락: 구 둘레로 먼지가 터지고, 떨리는 강철 바닥 전체에서 먼지가 튀어 오른다
            let u = t - hit(); let c = V::new(lx(), PIT, 0.); let vy = ball_vy(t); self.splat(b, 1.3, |u, d, q, w| if w > 0.22 { u[0][q] = bv; u[1][q] = vy; u[2][q] = 0.; d[q] *= 0.7; });
            if u > 0. && u < 0.09 { for _ in 0..110 { let a = rng.r(0., 6.2832); let rad = rng.r(0.8, 2.0); let o = V::new(a.cos(), 0., a.sin()); let v = o * rng.r(5., 15.) + V::new(0., rng.r(1., 6.), 0.); self.splat(c + o * rad + V::new(0., rng.r(0.05, 0.5), 0.), 0.55, |u, d, q, w| { d[q] = (d[q] + dt * 20. * w).min(2.6); for k in 0..3 { u[k][q] += (v[k] - u[k][q]) * w * 0.35; } }); } }
            if u > 0.02 && u < 0.62 { for _ in 0..760 { let a = rng.r(0., 6.2832); let rad = u * 42. - 4.5 * rng.f(); if rad < 0.8 || rad > 13.6 { continue; } let k = (-rad * 0.045).exp(); let o = V::new(a.cos(), 0., a.sin()); let p = c + o * rad + V::Y * rng.r(0.05, 0.5); let vv = o * 5.5 * k + V::Y * rng.r(4., 10.) * k; self.splat(p, 0.62, |u, d, q, w| { d[q] = (d[q] + dt * 34. * k * w).min(2.8); for i in 0..3 { u[i][q] += (vv[i] - u[i][q]) * w * 0.10; } }); } }
            for &(bt, bvv) in &track().bounces { if t > bt && t < bt + 0.06 && bvv > 0.8 { for _ in 0..26 { let a = rng.r(0., 6.2832); let o = V::new(a.cos(), 0., a.sin()); self.splat(V::new(b.x, PIT + 0.1, 0.) + o * 0.6, 0.4, |u, d, q, w| { d[q] = (d[q] + dt * 9. * w).min(1.2); for k in [0, 2] { u[k][q] += (o[k] * bvv * 1.3 - u[k][q]) * w * 0.3; } }); } } }
            clear = 0.; if clear > 0. { let (uz, uy) = (dt * 2.0 * clear, dt * 1.3 * clear); self.u[2].par_iter_mut().for_each(|v| *v -= uz); self.u[1].par_iter_mut().for_each(|v| *v += uy); }
        }
        // 압력 투영
        let n = self.n;
        let u = &self.u; let div: Vec<f32> = (0..nx * ny * nz).into_par_iter().with_min_len(4096).map(|q| { let (x, y, z) = (q % nx, q / nx % ny, q / row); if x == 0 || x == nx - 1 || z == 0 || z == nz - 1 { return 0.; } let dn = if y == 0 { 0. } else { u[1][q - nx] }; let up = if y == ny - 1 { 0. } else { u[1][q + nx] }; 0.5 * (u[0][q + 1] - u[0][q - 1] + up - dn + u[2][q + row] - u[2][q - row]) }).collect();
        let mut p = std::mem::take(&mut self.p); for v in p.iter_mut() { *v *= 0.8; } let mut p2 = p.clone();
        for _ in 0..22 { p2.par_chunks_mut(row).enumerate().for_each(|(z, out)| { if z == 0 || z == nz - 1 { return; } for y in 0..ny { for x in 1..nx - 1 { let i = x + y * nx; let q = i + z * row; let dn = if y == 0 { p[q] } else { p[q - nx] }; let up = if y == ny - 1 { p[q] } else { p[q + nx] }; let bk = if z == 1 { p[q] } else { p[q - row] }; out[i] = (p[q - 1] + p[q + 1] + dn + up + bk + p[q + row] - div[q]) / 6.; } } }); std::mem::swap(&mut p, &mut p2); }
        for a in 0..3 { let s = [1, nx, row][a]; let p = &p; self.u[a].par_iter_mut().enumerate().with_min_len(4096).for_each(|(q, v)| { let c = [q % nx, q / nx % ny, q / row]; if c[a] == 0 || c[a] == n[a] - 1 { *v = if a == 1 { 0. } else { *v * 0.9 }; } else { *v -= 0.5 * (p[q + s] - p[q - s]); } }); } self.p = p;
        // 이류
        let k = dt / h; let u = &self.u; let adv = |f: &Vec<f32>, damp: f32, sink: f32| -> Vec<f32> { (0..f.len()).into_par_iter().with_min_len(4096).map(|q| { let g = V::new((q % nx) as f32, (q / nx % ny) as f32, (q / row) as f32); let v = V::new(u[0][q], u[1][q], u[2][q]); let m = g - v * k * 0.5; let vm = V::new(samp(&u[0], n, m), samp(&u[1], n, m) - sink, samp(&u[2], n, m)); samp(f, n, g - vm * k) * damp }).collect() };
        let dv = (-0.55 * dt).exp(); let nu = [adv(&u[0], dv, 0.), adv(&u[1], dv, 0.), adv(&u[2], dv, 0.)]; let nd = adv(&self.d, (-(0.10 + 2.0 * clear) * dt).exp(), 0.12); self.u = nu; self.d = nd;
    }
    pub fn half(&self) -> Vec<u16> { self.d.par_iter().map(|&f| { let b = f.max(0.).to_bits(); let e = ((b >> 23) & 255) as i32 - 112; if e <= 0 { 0 } else { ((e as u32) << 10 | (b >> 13) & 1023) as u16 } }).collect() }
}
