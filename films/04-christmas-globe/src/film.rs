//! 컷, 시간 흐름(슬로모션), 카메라
use crate::geom::noise; use crate::sim::*; use rapier3d::math::Vector as V;
pub const FPS: f32 = 24.; pub const DUR: f32 = 30.0;
pub struct Shot { pub from: f32, pub sim: f32, pub speed: &'static [(f32, f32)] } // (컷 안의 시각, 배속)
pub const SHOTS: [Shot; 10] = [
    Shot { from: 0.0, sim: 0.0, speed: &[(0., 1.)] },                                             // 1 자갈이 떨리고 구가 덮쳐 온다
    Shot { from: 2.0, sim: 2.0, speed: &[(0., 1.)] },                                             // 2 추격, 드럼통
    Shot { from: 3.5, sim: 3.5, speed: &[(0., 1.), (0.24, 1.), (0.34, 0.26), (1.5, 0.26)] },      // 3 벽돌벽 정면
    Shot { from: 5.0, sim: 4.07, speed: &[(0., 1.)] },                                            // 4 기둥 밖에서 추격
    Shot { from: 5.5, sim: 4.565, speed: &[(0., 0.9), (0.09, 0.17), (1.6, 0.17), (2.2, 0.70)] },   // 5 목재 더미 초고속 촬영
    Shot { from: 7.7, sim: 5.36, speed: &[(0., 1.), (0.26, 1.), (0.33, 0.17), (1.3, 0.17), (1.6, 1.)] },  // 6 유리
    Shot { from: 9.3, sim: 6.24, speed: &[(0., 1.), (0.46, 1.), (0.58, 0.28), (1.08, 0.28), (1.4, 1.)] },  // 7 경사로 도약
    Shot { from: 10.7, sim: 7.02, speed: &[(0., 0.55), (0.9, 0.55), (1.5, 1.0)] },                // 8 비행, 격납고가 드러난다
    Shot { from: 12.75, sim: 8.67, speed: &[(0., 1.), (0.20, 1.), (0.25, 0.11), (1.0, 0.11), (1.7, 0.8), (2.2, 1.)] }, // 9 강철 바닥 추락, 눈보라가 카메라를 덮는다
    Shot { from: crate::xmas::START, sim: 100., speed: &[(0., 1.)] },                              // 10 스노볼 속 크리스마스
];
pub fn shot_of(t: f32) -> usize { SHOTS.iter().rposition(|s| t >= s.from - 1e-4).unwrap_or(0) }
pub fn speed(i: usize, u: f32) -> f32 { let k = SHOTS[i].speed; if u <= k[0].0 { return k[0].1; } for w in k.windows(2) { if u < w[1].0 { let a = (u - w[0].0) / (w[1].0 - w[0].0); let a = a * a * (3. - 2. * a); return w[0].1 + (w[1].1 - w[0].1) * a; } } k[k.len() - 1].1 }
pub fn sim_time(i: usize, u: f32) -> f32 { let n = (u.max(0.) * 480.).ceil().max(1.) as usize; let h = u / n as f32; SHOTS[i].sim + (0..n).map(|k| speed(i, (k as f32 + 0.5) * h) * h).sum::<f32>() }
pub struct View { pub pos: V, pub at: V, pub fov: f32, pub lens: f32, pub focus: f32, pub expo: f32, pub roll: f32 }
fn ss(a: f32, b: f32, x: f32) -> f32 { let k = ((x - a) / (b - a)).clamp(0., 1.); k * k * (3. - 2. * k) }
/// 컷 i, 컷 안의 시각 u, 시뮬레이션 시각 s
pub fn view(i: usize, u: f32, s: f32) -> View {
    let b = ball_p(s); let v = |x, y, z| V::new(x, y, z);
    let mut c = match i {
        0 => { let k = ss(0.75, 1.45, u); let near = 0.62; let far = (0. - b.x - 0.9).max(near); View { pos: v(0., 0.062, 0.42), at: v(-6., 0.02 + 0.95 * ss(1.0, 1.9, u), 0.12), fov: 42., lens: 0.0042, focus: near + (far - near) * k, expo: 1.0, roll: 0. } }
        1 => { let lag = 4.6 - 1.2 * ss(0., 1.5, u); View { pos: v(b.x - lag + 0.6, 1.05, 3.05 - 0.25 * u), at: b + v(4.2, -0.05, -0.1), fov: 70., lens: 0.004, focus: lag + 0.6, expo: 1.0, roll: 0.05 } }
        2 => View { pos: v(36.2 + 0.5 * u, 0.95, -1.15), at: v(27.5, 1.45, 0.1), fov: 44., lens: 0.016, focus: 36.2 - 28. - 3.0 * ss(0.3, 1.4, u), expo: 1.05, roll: -0.03 },
        3 => View { pos: v(b.x + 0.2 - 1.5 * u, 1.35, 9.4), at: b + v(0.9, 0.35, 0.), fov: 36., lens: 0.010, focus: 9.2, expo: 1.35, roll: 0. },
        4 => View { pos: v(50.9 - 0.25 * u, 1.55 + 0.05 * u, 3.15), at: v(42.9 + 0.45 * u, 1.35, -0.25), fov: 52., lens: 0.012, focus: 8.0 - 0.8 * u, expo: 1.0, roll: 0.02 },
        5 => View { pos: v(61.7, 0.85, -2.55), at: v(57.6 + 1.3 * ss(0.9, 1.65, u), 1.42, 0.25), fov: 58., lens: 0.010, focus: 4.6 - 0.9 * ss(0.4, 1.4, u), expo: 1.08, roll: 0.03 },
        6 => { let p = v(80.8, 2.35, 3.1); View { pos: p, at: v(69.5 + 6.5 * ss(0.5, 1.4, u), 1.45 + 2.6 * ss(0.45, 1.4, u), -0.45), fov: 64., lens: 0.006, focus: (p - b).length().max(2.8) - 0.9, expo: 1.05, roll: 0.03 } }
        7 => { let k = ss(0.0, 2.05, u); let p = v(97.5 + 4.5 * k, 7.2 - 9.0 * k, 24.5 - 3.0 * k); View { pos: p, at: b + v(5.0 - 3.0 * k, -3.6 + 2.0 * k, 0.), fov: 53. - 1. * k, lens: 0.005, focus: (p - b).length(), expo: 1.0, roll: -0.02 } }
        _ => { let k = ss(1.9, 6.6, u); let c = lx(); View { pos: v(c + 9.4 - 0.9 * k, PIT + 1.9 + 1.9 * k, 7.6 - 0.8 * k), at: v(c - 0.4 + 2.0 * k, PIT + 1.55 - 1.05 * k, -0.9 + 0.7 * k), fov: 76. - 12. * k, lens: 0.006, focus: 11.6 - 2.8 * k, expo: 1.12, roll: 0.012 } }
    };
    if TALL.load(std::sync::atomic::Ordering::Relaxed) { c = tall(i, u, s, c); }
    if i == 9 { return c; } // 스노볼 속은 고요하다
    // 손떨림과 충격 흔들림
    let n = |k: f32, f: f32| noise(v(s.min(12.) * f * 0.4 + u * f * 0.6, k, i as f32 * 7.)) - 0.5; let mut amp = 0.012; let d = (c.pos - b).length(); amp += if airborne(s) { 0. } else { 0.11 } * (ball_v(s) / 16.) * (-(d - 1.) / 4.5).exp();
    for (h, m) in [(3.1 - 0.15, 0.10), (3.75, 0.16), (WOOD_T, 0.13), (5.63, 0.07), (track().lip, 0.05), (hit(), 0.50), (track().bounces[0].0, 0.10)] { let k = s - h; if k > 0. { amp += m * (-k * 7.).exp() * (-(d - 2.).max(0.) / 12.).exp(); } }
    c.pos += v(n(1., 17.), n(2., 19.), n(3., 15.)) * amp * 0.55; c.at += v(n(4., 21.), n(5., 23.), n(6., 18.)) * amp * (c.at - c.pos).length() * 0.42; c.roll += n(7., 12.) * amp * 0.5; c
}
/// 세로 화면(9:16) 여부
pub static TALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// 세로용 구도. fov는 가로 기준이라 세로로는 훨씬 넓게 보인다. 위아래 앱 버튼 자리를 피해 주인공을 가운데에 둔다
fn tall(i: usize, u: f32, s: f32, c: View) -> View {
    let b = ball_p(s); let v = |x, y, z| V::new(x, y, z);
    match i {
        0 => View { at: v(-6., 0.75 + 0.95 * ss(0.8, 1.9, u), 0.16), fov: 35., ..c },
        1 => { let p = v(b.x - 5.6 + 0.9 * ss(0., 1.5, u), 2.35, 2.75 - 0.2 * u); View { pos: p, at: b + v(3.4, 0.05, -0.45), fov: 40., focus: 6.0, roll: 0.03, ..c } }
        2 => View { pos: v(35.4 + 0.5 * u, 1.05, -0.75), at: v(27.5, 1.62, 0.05), fov: 36., focus: 35.4 - 28. - 3.0 * ss(0.3, 1.4, u), ..c },
        3 => View { pos: v(b.x + 0.1 - 1.0 * u, 1.5, 9.4), at: b + v(0.4, 0.55, 0.), fov: 27., ..c },
        4 => View { pos: v(51.0 - 0.25 * u, 1.65 + 0.05 * u, 2.35), at: v(42.9 + 0.45 * u, 1.45, -0.10), fov: 35., ..c },
        5 => View { pos: v(62.0, 0.90, -2.15), at: v(57.6 + 1.3 * ss(0.9, 1.6, u), 1.58, -0.05), fov: 41., ..c },
        6 => { let p = v(80.9, 2.45, 2.55); View { pos: p, at: v(69.5 + 6.5 * ss(0.5, 1.4, u), 1.55 + 2.4 * ss(0.45, 1.4, u), -0.10), fov: 38., focus: (p - b).length().max(2.6) - 0.9, ..c } }
        9 => { let (pos, at, fov, lens, focus) = crate::xmas::cam(crate::xmas::START + u); View { pos, at, fov, lens, focus, expo: 1.18, roll: 0. } }
        7 => { let k = ss(0.0, 2.05, u); let p = v(96.0 + 6.0 * k, 8.5 - 9.8 * k, 23.5 - 2.5 * k); View { pos: p, at: b + v(1.3 - 0.9 * k, -3.6 + 2.0 * k, 0.), fov: 30., focus: (p - b).length(), expo: 0.80, ..c } }
        _ => { let k = ss(1.9, 6.6, u); let x = lx(); View { pos: v(x + 7.8 - 0.2 * k, PIT + 3.0 + 1.9 * k, 8.2 - 0.4 * k), at: v(x + 0.2 + 2.1 * k, PIT + 1.45 - 0.95 * k, -0.5 + 0.3 * k), fov: 43. + 2.0 * k, focus: 11.2 - 2.0 * k, expo: 0.84, ..c } }
    }
}
/// 마지막 페이드아웃
pub fn fade(t: f32) -> f32 { 1. - ss(28.85, 29.90, t) }
/// 격납고 바닥까지 빛이 닿도록 마지막 장면은 해를 조금 높인다
pub fn sun(i: usize) -> V { if i == 8 { v3(0.30, 0.52, 0.80) } else { v3(0.45, 0.33, 0.85) } }
fn v3(x: f32, y: f32, z: f32) -> V { V::new(x, y, z).normalize() }
