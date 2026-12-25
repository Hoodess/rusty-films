//! 실, 털, 풀처럼 가는 것. 삼각형 없이 곡선 그대로 추적한다
use crate::{mesh::hash, rgb}; use glam::Vec3 as V; use std::f32::consts::TAU;
#[derive(Clone, Default)] pub struct Curves { /** 조절점 xyz와 반지름 */ pub pts: Vec<[f32; 4]>, pub col: Vec<u32>, /** 마디마다 첫 조절점 번호 */ pub idx: Vec<u32> }
impl Curves {
    /// B-스플라인 한 가닥. 조절점이 4개 이상이어야 한다. (위치, 반지름, 색)
    pub fn add(&mut self, p: impl IntoIterator<Item = (V, f32, u32)>) { let b = self.pts.len() as u32; for (p, r, c) in p { self.pts.push([p.x, p.y, p.z, r]); self.col.push(c); } let n = self.pts.len() as u32 - b; assert!(n >= 4, "곡선에는 조절점이 4개 이상 있어야 한다"); self.idx.extend((0..n - 3).map(|i| b + i)); }
    /// 세 가닥으로 꼰 실. `center`는 (위치, 색)의 줄, r은 굵기, `twist`는 길이당 꼬임, `fibers`와 `fuzz`는 섬유와 잔털의 수
    pub fn yarn(&mut self, center: &[(V, [f32; 3])], r: f32, twist: f32, fibers: u32, fuzz: u32, seed: u32) {
        let n = center.len(); let h = |a: u32, b: u32| hash(a.wrapping_mul(73856093) ^ seed.wrapping_mul(19349663) ^ b.wrapping_mul(83492791)); let shade = |c: [f32; 3], k: f32| rgb(c.map(|v| v * k));
        let mut up = V::new(0.13, 1., 0.21); let mut len = 0.; let frame: Vec<(V, V, f32)> = (0..n).map(|i| { let t = (center[(i + 1).min(n - 1)].0 - center[i.saturating_sub(1)].0).normalize_or(V::X); up = (up - t * up.dot(t)).normalize_or(t.any_orthonormal_vector()); if i > 0 { len += (center[i].0 - center[i - 1].0).length(); } (up, t.cross(up), len * twist) }).collect();
        for f in 0..fibers { let (ply, rr, ph, k) = ((f % 3) as f32 * TAU / 3., 0.52 * r * h(f, 1).sqrt(), h(f, 2) * TAU, 0.72 + 0.5 * h(f, 3)); self.add((0..n).map(|i| { let (u, v, a) = frame[i]; let (p, q, w) = (a + ply, ph - a * 1.7, 1. + 0.25 * (a * 0.9 + h(f, 1) * 40.).sin()); (center[i].0 + (u * p.cos() + v * p.sin()) * r * 0.52 + (u * q.cos() + v * q.sin()) * rr * w, r * 0.085, shade(center[i].1, k)) })); }
        for f in 0..fuzz { let i = ((h(f, 7) * n as f32) as usize).min(n - 2); let a = h(f, 8) * TAU; let (u, v, _) = frame[i]; let o = u * a.cos() + v * a.sin(); let t = (center[i + 1].0 - center[i].0).normalize_or(V::X) * (h(f, 9) - 0.5) * 2.; let b = o.cross(t) * (h(f, 10) - 0.5) * 2.; let l = r * (0.5 + 1.5 * h(f, 11)); self.add((0..5).map(|j| { let s = j as f32 / 4.; (center[i].0 + o * (r * 0.6 + l * s * (1. - 0.45 * s)) + t * l * s * 1.1 + b * l * s * s, r * 0.028, shade(center[i].1, 1.15)) })); } }
}
