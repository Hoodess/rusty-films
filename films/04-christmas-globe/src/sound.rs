//! 소리도 물리에서 나온다: 기록된 충돌 하나하나가 벽돌·유리·철통 소리를 낸다. 음원 파일 없음.
use crate::{film::*, geom::Rng, sim::*, xmas}; use std::f32::consts::TAU;
const SR: f32 = 48000.;
/// 유리는 전용 채널(g)에 모아 저음을 걷어내고, 울리는 동안 나머지 소리를 눌러 준다
pub struct Mix { l: Vec<f32>, r: Vec<f32>, s: Vec<f32>, g: [Vec<f32>; 3], rng: Rng }
fn ss(a: f32, b: f32, x: f32) -> f32 { let k = ((x - a) / (b - a)).clamp(0., 1.); k * k * (3. - 2. * k) }
/// 2차 밴드패스
struct Bp { a: f32, b: f32, g: f32, x: [f32; 2], y: [f32; 2] }
impl Bp { fn new(f: f32, q: f32) -> Self { let w = TAU * (f / SR).min(0.45); let al = w.sin() / (2. * q); Bp { a: -2. * w.cos() / (1. + al), b: (1. - al) / (1. + al), g: al / (1. + al), x: [0.; 2], y: [0.; 2] } } fn go(&mut self, x: f32) -> f32 { let y = self.g * (x - self.x[1]) - self.a * self.y[0] - self.b * self.y[1]; self.x = [x, self.x[0]]; self.y = [y, self.y[0]]; y } }
impl Mix {
    fn put_glass(&mut self, i: isize, v: f32, pan: f32, send: f32) { if i < 0 || i as usize >= self.l.len() { return; } let i = i as usize; let a = (pan.clamp(-1., 1.) + 1.) * 0.25 * std::f32::consts::PI; self.g[0][i] += v * a.cos(); self.g[1][i] += v * a.sin(); self.g[2][i] += v * send; }
    fn put(&mut self, i: isize, v: f32, pan: f32, send: f32) { if i < 0 || i as usize >= self.l.len() { return; } let i = i as usize; let a = (pan.clamp(-1., 1.) + 1.) * 0.25 * std::f32::consts::PI; self.l[i] += v * a.cos(); self.r[i] += v * a.sin(); self.s[i] += v * send; }
    fn burst(&mut self, t: f32, f: f32, q: f32, dec: f32, g: f32, pan: f32, send: f32) { let mut b = Bp::new(f, q); let o = (t * SR) as isize; for i in 0..(dec * 6. * SR) as isize { let n = self.rng.r(-1., 1.); let v = b.go(n) * (-(i as f32) / (dec * SR)).exp() * g * q.sqrt() * 2.; self.put(o + i, v, pan, send); } }
    fn modes(&mut self, t: f32, m: &[(f32, f32, f32)], g: f32, pan: f32, send: f32) { let o = (t * SR) as isize; for &(f, d, a) in m { if f > 20000. { continue; } let ph = self.rng.r(0., TAU); for i in 0..(d * 5. * SR) as isize { let u = i as f32 / SR; self.put(o + i, (TAU * f * u + ph).sin() * (-u / d).exp() * a * g * (u * 3000.).min(1.), pan, send); } } }
    /// 유리 한 조각. size 0 = 알갱이, 1 = 손바닥만 한 조각. ring은 맑게 울리는 정도
    fn glass(&mut self, t: f32, size: f32, g: f32, pan: f32, ring: f32) { let size = size.clamp(0., 1.); let o = (t * SR) as isize; let base = (3100. + 5600. * (1. - size).powf(1.2)) * self.rng.r(0.82, 1.28);
        // 부딪히는 순간의 날카로운 '틱': 1ms 이하, 저음 없음
        let cl = self.rng.r(0.00018, 0.0006); let (mut h1, mut x1, mut h2, mut y1) = (0f32, 0f32, 0f32, 0f32);
        for i in 0..(0.005 * SR) as isize { let x = self.rng.r(-1., 1.); h1 = 0.60 * (h1 + x - x1); x1 = x; h2 = 0.60 * (h2 + h1 - y1); y1 = h1; self.put_glass(o + i, h2 * (-(i as f32) / SR / cl).exp() * g * 2.4, pan, 0.3); }
        // 판의 진동: 배음 관계가 아닌 높은 음 여러 개가 짧게 울린다. 높은 음일수록 빨리 사라진다
        let mut f = base; for j in 0..7 { if f > 18500. { break; } let d = self.rng.r(0.007, 0.030) * (0.45 + 1.5 * size) * ring * (5200. / f).powf(0.7).min(1.4); let a = g * self.rng.r(0.25, 1.) * [1., 0.85, 0.7, 0.55, 0.42, 0.32, 0.25][j]; let ph = self.rng.r(0., TAU); let beat = self.rng.r(1.0015, 1.006);
            for i in 0..(d * 6.5 * SR) as isize { let u = i as f32 / SR; let v = ((TAU * f * u + ph).sin() + 0.5 * (TAU * f * beat * u).sin()) * (-u / d).exp() * (u * 9000.).min(1.); self.put_glass(o + i, v * a * 0.55, pan, 0.3); }
            f *= self.rng.r(1.13, 1.47); } }
    /// 큰 조각이 바닥에 닿아 깨지는 소리: 한 번 '챙' 하고 잔조각이 튄다
    fn drop_glass(&mut self, t: f32, size: f32, g: f32, pan: f32, ring: f32) { self.glass(t, size, g, pan, ring); let n = 4 + (size * 12.) as usize; for _ in 0..n { let a = -(self.rng.f().max(1e-3)).ln() * 0.045; let z = self.rng.r(0., 0.35); let v = self.rng.r(0.12, 0.5); let p = pan + self.rng.r(-0.25, 0.25); self.glass(t + 0.004 + a, z, g * v, p, ring); } }
    /// 판유리가 터지는 소리 전체. stretch는 슬로모션에서 늘어나는 정도
    fn shatter(&mut self, t: f32, stretch: f32, g: f32, ring: f32) {
        // 첫 파열: 수 밀리초 안에 겹치는 날카로운 균열음
        for k in 0..26 { let a = self.rng.f().powi(2) * 0.030; let z = self.rng.r(0.2, 1.); let p = self.rng.r(-0.6, 0.6); let v = if k < 5 { 1.0 } else { self.rng.r(0.3, 0.7) }; self.glass(t + a, z, g * v, p, ring * 0.9); }
        let o = (t * SR) as isize; let (mut b1, mut b2) = (Bp::new(6200., 0.5), Bp::new(11500., 0.5)); for i in 0..(0.12 * SR) as isize { let u = i as f32 / SR; let x = self.rng.r(-1., 1.); let v = (b1.go(x) + 1.1 * b2.go(x)) * (-u / 0.014).exp() * g * 3.2; self.put_glass(o + i, v, 0., 0.35); }
        // 쏟아지는 조각: 간격을 두어 하나하나 들리게 한다. 처음엔 촘촘하고 갈수록 성기다
        for _ in 0..230 { let a = -(self.rng.f().max(1e-4)).ln() * 0.15 * stretch; if a > 1.7 { continue; } let big = self.rng.f().powf(3.2); let p = self.rng.r(-0.95, 0.95); let v = self.rng.r(0.35, 1.); self.glass(t + 0.01 + a, big, g * (0.07 + 0.42 * big) * v, p, ring); }
        // 고운 가루의 반짝임(8kHz 이상)
        let mut b = Bp::new(12500., 0.7); let mut e = 0f32; for i in 0..(0.9 * stretch * SR) as isize { let u = i as f32 / SR; if self.rng.f() < 0.004 * (-u * 2.2 / stretch).exp() { e = self.rng.r(0.3, 1.); } e *= 0.985; let x = self.rng.r(-1., 1.) * e; let v = b.go(x) * g * 1.3; self.put_glass(o + i, v, (u * 11.).sin() * 0.5, 0.3); } }
    /// 거대한 징 "데엥": 배음이 어긋난 낮은 울림이 먼저 오고, 0.1~0.5초에 걸쳐 높은 쇳소리가 피어올랐다가 낮은 울림만 길게 남는다
    fn gong(&mut self, t: f32, g: f32) { let o = (t * SR) as isize; let f0 = 114.0f32;
        // (배음비, 세기, 감쇠 초, 피어오르는 시간)
        let parts: [(f32, f32, f32, f32); 20] = [(0.503, 0.34, 4.6, 0.004), (1.0, 0.90, 5.4, 0.003), (1.483, 0.74, 4.8, 0.004), (1.932, 0.92, 4.4, 0.005), (2.546, 0.78, 3.9, 0.008), (2.857, 0.66, 3.6, 0.012), (3.471, 0.62, 3.2, 0.020), (4.118, 0.52, 2.9, 0.035), (4.93, 0.44, 2.5, 0.055), (5.62, 0.38, 2.3, 0.075), (6.71, 0.46, 2.0, 0.07), (7.94, 0.42, 1.8, 0.09), (9.37, 0.37, 1.6, 0.11), (11.2, 0.32, 1.4, 0.13), (13.3, 0.28, 1.25, 0.15), (15.9, 0.24, 1.1, 0.16), (18.7, 0.20, 1.0, 0.18), (22.4, 0.17, 0.9, 0.20), (27.1, 0.13, 0.8, 0.21), (33.8, 0.10, 0.7, 0.22)];
        for (j, &(ra, a, d, rise)) in parts.iter().enumerate() { for (side, det) in [(-1f32, -0.5f32), (1., 0.5)] { let f = f0 * ra; let beat = det * self.rng.r(0.5, 1.5) * (1. + j as f32 * 0.16); let mut ph = self.rng.r(0., TAU); let pan = side * (0.12 + 0.03 * j as f32);
            for i in 0..((d * 5.).min(DUR - t) * SR) as isize { let u = i as f32 / SR; ph += TAU * (f * (1. + 0.011 * (-u / 0.30).exp()) + beat) / SR; let e = (-u / d).exp() * (1. - (-u / rise).exp()) * (1. - 0.88 * ss(15.8, 17.5, t + u)); self.put(o + i, ph.sin() * e * a * g * 0.34, pan, 0.22); } } }
        // 부딪히는 순간의 쇳소리: 짧고 거칠다
        for (f, q, d, a) in [(420., 1.2, 0.030, 0.9), (980., 2.0, 0.045, 0.7), (1870., 2.5, 0.040, 0.5), (3300., 1.8, 0.020, 0.35)] { self.burst(t, f, q, d, a * g, 0., 0.4); } }
    /// 종 하나: 단3도 배음이 섞인 교회종 울림에 맑은 핸드벨 타격음을 얹는다
    fn bell(&mut self, t: f32, f: f32, g: f32, pan: f32, long: f32, next: f32) { // next: 다음 음이 울리는 시각. 그때 손으로 감싸듯 여운을 줄여 선율이 뭉치지 않게 한다
        let g = g * 1.9; let o = (t * SR) as isize; for &(ra, a, d) in &[(0.5f32, 0.30f32, 3.4f32), (1.0, 1.0, 2.7), (1.189, 0.10, 1.7), (1.5, 0.10, 1.4), (2.0, 0.62, 1.7), (2.67, 0.14, 0.9), (3.01, 0.30, 0.95), (4.07, 0.24, 0.62), (5.43, 0.14, 0.40), (6.8, 0.09, 0.27), (8.9, 0.05, 0.16)] { let fr = f * ra; if fr > 15000. { continue; } let ph = self.rng.r(0., TAU); let beat = self.rng.r(0.25, 0.9); let d = d * long * (700. / f).powf(0.35).min(1.3);
            for i in 0..((d * 5.).min(DUR - t) * SR) as isize { let u = i as f32 / SR; let v = ((TAU * fr * u + ph).sin() + 0.35 * (TAU * (fr + beat) * u).sin()) * (-u / d).exp() * (u * 900.).min(1.) * a * g * 0.13 * (1. - 0.86 * ss(next - 0.03, next + 0.05, t + u)); self.put(o + i, v, pan + 0.12 * (ra - 1.).clamp(-1., 1.), 0.16); } } self.burst(t, 4200., 1.4, 0.004, g * 0.10, pan, 0.2); }
    /// 썰매 방울 한 번
    fn jingle(&mut self, t: f32, g: f32) { for _ in 0..9 { let a = self.rng.f() * 0.045; let f = self.rng.r(5200., 9800.); let p = self.rng.r(-0.6, 0.6); let v = g * self.rng.r(0.3, 1.); self.modes(t + a, &[(f, 0.07, 0.5), (f * 1.37, 0.045, 0.35), (f * 0.61, 0.05, 0.15)], v * 0.05, p, 0.25); } }
    /// 마른 나무가 부러지는 소리: 몇 밀리초 간격의 날카로운 파열 여러 번 + 짧은 나무 울림
    fn snap(&mut self, t: f32, g: f32, pan: f32) { let n = 3 + (self.rng.f() * 4.) as usize; let mut a = 0.; let f = self.rng.r(700., 2600.); for k in 0..n { let v = self.rng.r(0.4, 1.) * g * (1. - 0.1 * k as f32); let d = self.rng.r(0.0015, 0.005); let fk = f * self.rng.r(0.7, 1.5); self.burst(t + a, fk, 0.8, d, v * 1.3, pan, 0.3); a += self.rng.r(0.002, 0.013); } let c = self.rng.r(0.7, 1.6); let d = self.rng.r(0.012, 0.035); self.modes(t, &[(240. * c, d * 1.4, 0.6), (510. * c, d, 0.5), (890. * c, d * 0.6, 0.3)], g * 0.55, pan, 0.25); }
    fn boom(&mut self, t: f32, g: f32, lo: f32, len: f32) { let o = (t * SR) as isize; let mut ph = 0.; let mut lp = 0.; for i in 0..(len * SR) as isize { let u = i as f32 / SR; ph += TAU * (lo + 95. * (-u * 17.).exp()) / SR; let n = self.rng.r(-1., 1.); lp += 0.09 * (n - lp); let v = ((ph.sin() * 1.6).tanh() * (-u * 3.6 / len).exp() + lp * 1.7 * (-u * 13.).exp() + n * 0.3 * (-u * 120.).exp()) * g; self.put(o + i, v, 0., 0.22); } }
    fn whoosh(&mut self, t: f32, d: f32, f0: f32, f1: f32, g: f32, p0: f32, p1: f32) { let o = (t * SR) as isize; let n = (d * SR) as isize; let (mut lp, mut bp) = (0., 0.); for i in 0..n { let u = i as f32 / n as f32; let k = 2. * (std::f32::consts::PI * f0 * (f1 / f0).powf(u) / SR).sin(); let hp = self.rng.r(-1., 1.) - lp - 0.7 * bp; bp += k * hp; lp += k * bp; self.put(o + i, bp * g * (u * std::f32::consts::PI).sin().powi(2), p0 + (p1 - p0) * u, 0.3); } }
}
pub fn render(sim: &Sim, path: &str, ring: f32) {
    let n = (DUR * SR) as usize; let mut m = Mix { l: vec![0.; n], r: vec![0.; n], s: vec![0.; n], g: std::array::from_fn(|_| vec![0.; n]), rng: Rng(3) };
    // 필름 시각 <-> 시뮬레이션 시각
    let end = |i: usize| if i + 1 < SHOTS.len() { SHOTS[i + 1].from } else { DUR }; let mut clock = vec![(0usize, 0f32, 1f32); n]; let mut shot_s = 0.; let mut last = usize::MAX;
    for k in 0..n { let t = k as f32 / SR; let i = shot_of(t); if i != last { shot_s = SHOTS[i].sim; last = i; } let sp = speed(i, t - SHOTS[i].from); clock[k] = (i, shot_s, sp); shot_s += sp / SR; }
    // 1) 충돌음
    for i in 0..SHOTS.len() { let (a, b) = ((SHOTS[i].from * SR) as usize, ((end(i) * SR) as usize).min(n)); let (s0, s1) = (clock[a].1, clock[b - 1].1); let ev: Vec<&Event> = sim.events.iter().filter(|e| e.t >= s0 && e.t < s1 && e.dv > 0.8).collect(); let keep = 1100. / ev.len().max(1) as f32; let mut k = a;
        for e in ev { while k < b - 1 && clock[k].1 < e.t { k += 1; } let heavy = e.dv > 9.; if !heavy && m.rng.f() > keep { continue; } let t = k as f32 / SR; let sp = clock[k].2.clamp(0.1, 1.); let v = view(i, t - SHOTS[i].from, e.t); let f = (v.at - v.pos).normalize(); let right = f.cross(rapier3d::math::Vector::Y); let d = e.p - v.pos; let dist = d.length().max(0.8); let pan = (d.dot(right) / dist * 0.9).clamp(-0.9, 0.9); let g = (e.dv / 10.).min(2.).powf(0.9) / (0.7 + dist * 0.45); let pit = sp.powf(0.30); let long = sp.powf(-0.35); let j = m.rng.r(0.75, 1.35);
            match e.kind { Kind::Brick | Kind::Half => { m.burst(t, 850. * j * pit, 1.3, 0.017 * long, g * 0.75, pan, 0.30); m.burst(t, 230. * j * pit, 2.2, 0.030 * long, g * 0.70, pan, 0.2); }
                Kind::Wood => { let c = j * pit; let d = 0.022 * long; m.modes(t, &[(190. * c, d * 1.5, 0.6), (415. * c, d, 0.5), (730. * c, d * 0.7, 0.35), (1180. * c, d * 0.4, 0.2)], g * 0.42, pan, 0.25); m.burst(t, 1500. * c, 0.9, 0.006, g * 0.42, pan, 0.25); }
                Kind::Barrel | Kind::Drum | Kind::Crate => { let c = if e.kind == Kind::Crate { 0.72 } else { 1.0 } * j * pit; m.modes(t, &[(118. * c, 0.30, 0.5), (263. * c, 0.42, 0.5), (427. * c, 0.30, 0.35), (691. * c, 0.2, 0.28), (1130. * c, 0.12, 0.2), (1840. * c, 0.07, 0.15)], g * 0.16, pan, 0.35); m.burst(t, 1500. * j, 0.8, 0.012, g * 0.3, pan, 0.3); }
Kind::Shard => { let size = m.rng.f().powi(2); m.glass(t, size, g * 0.22, pan, ring); } } } }
    // 2) 구르는 소리, 제동 마찰음
    let (mut lp, mut lp2, mut br) = (0f32, 0f32, 0f32); 
    for k in 0..n { let (i, s, sp) = clock[k]; let t = k as f32 / SR; if k % 64 == 0 { /* 제어 신호 */ } let w = if airborne(s) { 0. } else { ball_v(s).abs() / 16. }; let dist = { let bx = ball_x(s); let x = [bx.abs(), 4.6, (36.2 - bx).abs(), 9.0, (47.6 - bx).abs().max(3.), (61.7 - bx).abs().max(3.), (79.1 - bx).hypot(3.0), 20., (lx() + 9.5 - bx).hypot(7.)][i.min(8)]; (x - 1.).max(0.6) }; let near = 1. / (0.55 + dist * 0.17); let white = if k < 29 * 48000 { m.rng.r(-1., 1.) } else { 0. };
        br = (br + white * 0.035) * 0.997; lp += (0.010 + 0.018 * sp) * (white - lp); lp2 += 0.02 * (lp - lp2); let turn = 0.75 + 0.25 * (ball_angle(s) * 2.).sin(); let amp = w * near * turn * (0.45 + 0.55 * sp); let v = (br * 1.15 + lp * 1.5 + lp2) * amp * 0.30; m.put(k as isize, v, 0., 0.10);
 }
    // 3) 큰 충격
    let film = |i: usize, s: f32| { let a = (SHOTS[i].from * SR) as usize; (a..(end(i) * SR) as usize).find(|&k| clock[k].1 >= s).map(|k| k as f32 / SR) };
    if let Some(t) = film(1, 2.86) { m.boom(t, 0.75, 42., 1.0); }
    { let hit = (WALL - 1.07 + 33.6) / 16.; if let Some(t) = film(2, hit) { m.boom(t, 1.35, 30., 2.4); m.burst(t, 380., 0.6, 0.16, 1.2, 0., 0.5); m.burst(t + 0.01, 1700., 0.6, 0.07, 0.8, 0., 0.5); } }
    // 목재 더미: 굵은 각목이 꺾이는 "우지끈"과 이어지는 마른 파열음
    if let Some(t) = film(4, WOOD_T) { m.boom(t, 1.05, 36., 1.5); for (dt, f, d, g) in [(0., 260., 0.09, 1.5), (0.006, 620., 0.05, 1.3), (0.012, 1500., 0.028, 1.1), (0.05, 340., 0.10, 0.8)] { m.burst(t + dt, f, 0.7, d, g, 0., 0.45); }
        for k in 0..85 { let a = if k < 14 { m.rng.f() * 0.035 } else { -(m.rng.f().max(1e-3)).ln() * 0.42 }; let g = (if k < 14 { 0.8 } else { 0.62 }) * m.rng.r(0.3, 1.); let p = m.rng.r(-0.7, 0.7); m.snap(t + a, g, p); } }
    for (k, i, st) in [(0, 5, 1.5)] { if let Some(t) = film(i, sim.shatter[k]) { m.shatter(t, st, 1.0, ring); // 뒤이어 바닥에 떨어져 다시 깨지는 큰 조각들
        for _ in 0..26 { let a = 0.55 + 0.75 * m.rng.f().powf(0.8); let p = m.rng.r(-0.85, 0.85); let z = 0.35 + 0.65 * m.rng.f(); let v = 0.10 + 0.34 * m.rng.f().powi(2); m.drop_glass(t + a, z, v, p, ring); } } }
    // 거대한 강철 벽이 징처럼 운다
    let crash = film(8, hit()).unwrap_or(12.94); m.gong(crash, 1.12); m.boom(crash, 1.25, 28., 2.2); for (k, &(bt, v)) in track().bounces.iter().enumerate() { if let Some(t) = film(8, bt) { if v > 0.6 && k < 3 { m.gong(t, 0.055 * v); m.boom(t, 0.10 * v, 40., 0.6); } } }
    // 도약과 비행: 경사로를 타고 솟는 소리, 공중에서는 바람만 남는다
    if let Some(t) = film(6, track().lip) { m.boom(t, 0.55, 44., 0.7); m.modes(t, &[(92., 0.22, 0.5), (187., 0.16, 0.4), (331., 0.10, 0.25)], 0.5, 0., 0.3); m.whoosh(t - 0.05, 1.15, 260., 1500., 1.0, -0.5, 0.6); }
    { let (a, b) = (SHOTS[7].from - 0.25, crash); let (mut l1, mut b1) = (0f32, 0f32); for i in 0..((b - a) * SR) as isize { let u = i as f32 / ((b - a) * SR); let fc = 240. + 900. * u * u; let kf = 2. * (std::f32::consts::PI * fc / SR).sin(); let hp = m.rng.r(-1., 1.) - l1 - 0.6 * b1; b1 += kf * hp; l1 += kf * b1; let flut = 0.75 + 0.25 * (u * 41.).sin() * (u * 13.).sin(); m.put((a * SR) as isize + i, b1 * flut * (0.10 + 0.62 * u * u) * ss(0., 0.12, u) * (1. - ss(0.985, 1., u)), -0.3 + 0.5 * u, 0.12); } }
    let mut count = 0; for c in sim.chips.iter().filter(|c| c.mat == 13 && c.size > 0.006) { let (l, v) = c.landing(); if let Some(t) = film(8, l) { count += 1; if count > 320 { break; } let f = (3800. * (0.010 / c.size).powf(0.5)).clamp(900., 6500.) * m.rng.r(0.8, 1.25); let p = m.rng.r(-0.8, 0.8); m.burst(t, f, 1.6, 0.004, (c.size / 0.02) * v * 0.0025, p, 0.3); } }
    
    // 4) 긴장감: 저음 맥동과 현, 슬로모션에서는 먹먹해진다
    let bpm = 144.; let step = 60. / bpm / 4.; let notes = [38., 38., 50., 38., 41., 38., 50., 45., 38., 38., 50., 38., 43., 41., 50., 36.]; let mut c1 = 0f32; let mut c2 = 0f32; let mut ph = [0f32; 6]; let mut dr = [0f32; 2];
    for k in 0..n { let t = k as f32 / SR; let (_, _, sp) = clock[k]; let gate = ss(0.9, 2.0, t) * (1. - 0.85 * ss(10.35, 10.75, t)) * (1. - ss(crash - 0.03, crash + 0.01, t)); let q = (t / step) as usize; let u = t / step - q as f32; let f = 440. * 2f32.powf((notes[q % 16] - 69.) / 12.); let mut s = 0.; for (j, dt) in [0.996, 1.0, 1.005, 2.003].iter().enumerate() { ph[j] = (ph[j] + f * dt / SR).fract(); s += ph[j] * 2. - 1.; }
        let env = (u * 40.).min(1.) * (-u * 3.2).exp() * if q % 4 == 0 { 1.25 } else { 0.8 }; let open = 0.02 + 0.16 * ss(0.12, 0.9, sp) * ss(1.5, 9., t).max(0.35); c1 += open * (s * env - c1); c2 += open * (c1 - c2); m.put(k as isize, c2 * gate * 0.15 * (0.45 + 0.55 * sp), if q % 2 == 0 { -0.25 } else { 0.25 }, 0.12);
        let g2 = ss(0., 2.2, t) * (1. - ss(crash - 0.03, crash + 0.01, t)); for j in 0..2 { ph[4 + j] = (ph[4 + j] + 36.7 * (1. + 0.006 * j as f32) / SR).fract(); dr[j] += 0.012 * (ph[4 + j] * 2. - 1. - dr[j]); } m.put(k as isize, (dr[0] + dr[1]) * g2 * 0.12, 0., 0.05); }
    for (i, s) in SHOTS.iter().enumerate().skip(1) { m.boom(s.from, match i { 8 | 9 => 0.0, 5 | 6 | 7 => 0.12, _ => 0.55 }, 38., 0.9); } for b in 0..4 { m.boom(0.30 + b as f32 * 0.42, 0.22 + 0.10 * b as f32, 34., 0.45); }
    m.whoosh(0.5, 1.6, 120., 2600., 1.1, -0.2, 0.1); m.whoosh(3.72, 0.7, 2400., 160., 0.8, 0., 0.); m.whoosh(5.0, 0.55, 500., 1800., 0.8, -0.8, 0.8); m.whoosh(5.55, 0.7, 2200., 130., 0.8, 0., 0.); m.whoosh(6.95, 0.8, 180., 2200., 0.6, 0., 0.);
    // 5) 징글벨: 징의 울림(시♭)을 으뜸음으로 이어받는다. 미미미 미미미 미솔도레 (도미솔도)
    { let hz = |deg: i32| 466.16 * 2f32.powf(deg as f32 / 12.); for (k, &(t, deg)) in xmas::NOTES.iter().enumerate() { let long = if k == 9 { 1.7 } else if k % 3 == 2 && k < 6 { 1.2 } else { 0.9 }; let g = if k == 9 { 1.05 } else { 0.95 }; let pan = [-0.22, 0.0, 0.18][k % 3]; let nx = xmas::NOTES.get(k + 1).map_or(xmas::CHORD, |n| n.0); m.bell(t, hz(deg), g, pan, long, nx); m.bell(t + 0.004, hz(deg + 12), g * 0.30, -pan, long * 0.7, nx); }
      for (t, deg) in [(17.4, -12), (19.4, -12), (21.4, -12), (22.4, -7), (23.15, -5)] { m.bell(t, hz(deg), 0.30, 0., 1.3, if t < 21.9 { t + 2. } else if t < 22.9 { 23.15 } else { xmas::CHORD }); } // 낮은 받침 종
      for k in 0..12 { let t = 17.4 + k as f32 * 0.5; if t < 23.0 { m.jingle(t, if k % 2 == 0 { 0.9 } else { 0.55 }); m.jingle(t + 0.25, 0.35); } }
      for (j, deg) in [-12, 0, 4, 7, 12].into_iter().enumerate() { m.bell(xmas::CHORD + 0.006 * j as f32, hz(deg), if j == 4 { 0.95 } else { 0.80 }, -0.4 + 0.2 * j as f32, 1.75, 99.); } m.jingle(xmas::CHORD, 1.4); for k in 0..7 { m.jingle(xmas::CHORD + 0.10 + 0.085 * k as f32, 0.55 * (1. - k as f32 * 0.11)); }
      // 글자가 새겨지는 동안의 아주 작은 금빛 잔향, 마지막 금빛 눈보라
      for k in 0..34 { let u = (k as f32 + m.rng.f()) / 34.; let t = xmas::CARVE[0] + (xmas::CARVE[1] - xmas::CARVE[0]) * u; let f = 466.16 * [4., 5.04, 6., 8., 10.08, 12.][(m.rng.f() * 6.) as usize]; let g = 0.016 + 0.014 * m.rng.f(); m.modes(t, &[(f, 0.16, 0.6), (f * 2.76, 0.06, 0.2)], g, -0.6 + 1.2 * u, 0.5); }
      // 난수 순서를 이전 판과 똑같이 맞춰 앞부분 소리가 한 표본도 달라지지 않게 한다(소리 없음)
      m.whoosh(xmas::STORM[0] - 0.1, 2.75, 420., 1500., 0., -0.7, 0.4); for k in 0..60 { let u = (k as f32 + m.rng.f()) / 60.; let t = xmas::STORM[0] + 0.2 + 2.1 * u; let f = 466.16 * [4., 5.04, 6., 8., 10.08, 12., 16.][(m.rng.f() * 7.) as usize]; let p = m.rng.r(-0.7, 0.7); m.modes(t, &[(f, 0.22, 0.6), (f * 2.76, 0.07, 0.2)], 0. * u, p, 0.6); }
      // 기관차: 칙칙폭폭. 눈이 갠 뒤 작게 들리다가 유리 밖으로 나가면 사라진다
      for k in 0..15 { let t = 18.5 + k as f32 / 3.; let g = 0.11 * (1. - ss(21.6, 22.4, t)); if g > 0.002 { m.burst(t, if k % 2 == 0 { 900. } else { 1300. }, 0.7, 0.045, g, 0.25, 0.3); } }
      // 눈이 터져 오르고 몰아치는 소리, 유리를 지날 때의 공기
      m.whoosh(crash + 0.02, 1.6, 420., 2400., 0.85, 0., 0.); m.whoosh(13.7, 3.7, 700., 300., 0.95, -0.5, 0.5); m.whoosh(21.75, 1.3, 260., 1500., 0.42, 0., 0.); }
    // 마지막 금빛 눈보라: 오른쪽에서 왼쪽으로
    { let keep = m.rng.0; m.whoosh(xmas::STORM[0] - 0.1, 3.75, 400., 1550., 0.62, 0.7, -0.45); for k in 0..78 { let u = (k as f32 + m.rng.f()) / 78.; let t = xmas::STORM[0] + 0.2 + 2.95 * u; let f = 466.16 * [4., 5.04, 6., 8., 10.08, 12., 16.][(m.rng.f() * 7.) as usize]; let p = 0.6 - 1.1 * u + m.rng.r(-0.3, 0.3); m.modes(t, &[(f, 0.22, 0.6), (f * 2.76, 0.07, 0.2)], 0.030 * (0.4 + u), p, 0.6); } m.rng.0 = keep; }
    // 콘크리트 홀의 잔향
    let d = [2131usize, 2543, 2897, 3271, 3697, 4177, 4673, 5281]; let mut buf: Vec<Vec<f32>> = d.iter().map(|&k| vec![0.; k]).collect(); let mut f = [0f32; 8];
    for k in 0..n { let mut o = [0f32; 8]; for j in 0..8 { f[j] += 0.38 * (buf[j][k % d[j]] - f[j]); o[j] = f[j]; } let sum: f32 = o.iter().sum(); for j in 0..8 { buf[j][k % d[j]] = m.s[k] * 0.33 + 0.89 * (o[j] - sum * 0.25); } m.l[k] += 0.55 * (o[0] - o[2] + o[4] + o[6]); m.r[k] += 0.55 * (o[1] - o[3] + o[5] + o[7]); }
    // 유리 채널: 1.4kHz 아래를 걷어내고, 고음이 살아 있는 짧은 울림을 더한 뒤, 유리가 울리는 동안 다른 소리를 낮춘다
    { let hp = |v: &mut Vec<f32>| for _ in 0..2 { let k = 1. / (1. + TAU * 1400. / SR); let (mut y, mut x0) = (0f32, 0f32); for x in v.iter_mut() { y = k * (y + *x - x0); x0 = *x; *x = y; } }; let mut g = std::mem::take(&mut m.g); g.iter_mut().for_each(hp);
        let d = [887usize, 1103, 1327, 1567, 1801, 2083]; let mut buf: Vec<Vec<f32>> = d.iter().map(|&k| vec![0.; k]).collect(); let mut f = [0f32; 6]; let mut env = 0f32; let mut fast = 0f32;
        for k in 0..n { let mut o = [0f32; 6]; for j in 0..6 { f[j] += 0.86 * (buf[j][k % d[j]] - f[j]); o[j] = f[j]; } let sum: f32 = o.iter().sum(); for j in 0..6 { buf[j][k % d[j]] = g[2][k] * 0.42 + 0.80 * (o[j] - sum / 3.); }
            let (a, b) = (g[0][k] + 0.6 * (o[0] - o[2] + o[4]), g[1][k] + 0.6 * (o[1] - o[3] + o[5])); let p = a.abs().max(b.abs()); env += if p > env { 0.05 } else { 0.00006 } * (p - env); let t = k as f32 / SR; let live = 1. - ss(crash - 0.10, crash - 0.005, t); // 콘크리트 충돌 앞에서는 유리가 자리를 비켜 준다
            let duck = 1. / (1. + 3.6 * env * live); fast += if p > fast { 0.35 } else { 0.0022 } * (p - fast); let swell = 1. + 0.9 * sim.shatter.iter().zip([5]).filter_map(|(&x, i)| film(i, x)).map(|h| if t >= h { (-(t - h) / 0.16).exp() } else { 0. }).sum::<f32>(); let lift = 1.55 * swell / (1. + 5.2 * fast) * (0.12 + 0.88 * live); m.l[k] = m.l[k] * duck + a * lift; m.r[k] = m.r[k] * duck + b * lift; } }
    // 마스터: 느린 컴프레서와 부드러운 리미터
    let mut e = 0f32; let mut pcm = Vec::with_capacity(n * 4); let mut pk = 0f32; for k in 0..n { let t = k as f32 / SR; let p = m.l[k].abs().max(m.r[k].abs()); e += if p > e { 0.02 } else { 0.00012 } * (p - e); let g = 1. / (1. + (e * 1.4).max(0.)).powf(0.42); let fade = 1. - ss(28.7, 29.95, t); m.l[k] = (m.l[k] * g * 1.25).tanh() * fade; m.r[k] = (m.r[k] * g * 1.25).tanh() * fade; pk = pk.max(m.l[k].abs()).max(m.r[k].abs()); }
    for k in 0..n { for v in [m.l[k], m.r[k]] { pcm.extend(((v / pk * 26000.) as i16).to_le_bytes()); } } std::fs::write(path, pcm).unwrap();
}
