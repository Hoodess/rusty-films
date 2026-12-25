//! 형상을 식으로 만드는 도구. 04번 영상의 `geom.rs`에서 두루 쓰이는 것만 옮겼다.
use glam::Vec3 as V;
use std::collections::HashMap;
#[derive(Clone, Default)]
/// 삼각형 모형. 엔진에 넘기면 GPU 가속 구조가 만들어진다
pub struct Mesh { pub pos: Vec<[f32; 3]>, pub nrm: Vec<[f32; 3]>, pub idx: Vec<u32> }

pub fn hash(x: u32) -> f32 { let mut x = x ^ (x >> 16); x = x.wrapping_mul(0x7feb352d); x ^= x >> 15; x = x.wrapping_mul(0x846ca68b); (x ^ (x >> 16)) as f32 / u32::MAX as f32 }
pub struct Rng(pub u32);
impl Rng { pub fn f(&mut self) -> f32 { self.0 = self.0.wrapping_add(0x9e3779b9); hash(self.0) } pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn dir(&mut self) -> V { loop { let v = V::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)); let l = v.length(); if l > 0.05 && l < 1. { return v / l; } } } }
pub fn noise(p: V) -> f32 { let i = p.floor(); let f = p - i; let f = f * f * (V::splat(3.) - f * 2.); let h = |a: i32, b: i32, c: i32| hash(((i.x as i32 + a).wrapping_mul(73856093) ^ (i.y as i32 + b).wrapping_mul(19349663) ^ (i.z as i32 + c).wrapping_mul(83492791)) as u32);
    let l = |a: f32, b: f32, k: f32| a + (b - a) * k; l(l(l(h(0,0,0), h(1,0,0), f.x), l(h(0,1,0), h(1,1,0), f.x), f.y), l(l(h(0,0,1), h(1,0,1), f.x), l(h(0,1,1), h(1,1,1), f.x), f.y), f.z) }

impl Mesh {
    /// 같은 위치의 정점을 묶어 면적 가중 법선을 계산
    pub fn smooth(mut self) -> Self {
        let key = |p: [f32; 3]| p.map(|v| (v * 20000.).round() as i32); let mut m: HashMap<[i32; 3], V> = HashMap::new();
        for t in self.idx.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| V::from(self.pos[t[k] as usize])); let n = (b - a).cross(c - a); for k in 0..3 { *m.entry(key(self.pos[t[k] as usize])).or_insert(V::ZERO) += n; } }
        self.nrm = self.pos.iter().map(|&p| m[&key(p)].normalize_or_zero().to_array()).collect(); self
    }
    pub fn bevel_box(h: V, bevel: f32, seg: usize, rough: f32, seed: f32) -> Self {
        let line = |h: f32| -> Vec<f32> { let mut v = vec![-h, -h + bevel * 0.3, -h + bevel]; for i in 1..seg { v.push(-h + bevel + (2. * h - 2. * bevel) * i as f32 / seg as f32); } v.extend([h - bevel, h - bevel * 0.3, h]); v };
        let mut m = Mesh::default(); let inner = h - V::splat(bevel);
        for ax in 0..3 { for s in [-1.0f32, 1.] { let (u, w) = ((ax + 1) % 3, (ax + 2) % 3); let (lu, lw) = (line(h[u]), line(h[w])); let base = m.pos.len() as u32;
            for &a in &lu { for &b in &lw { let mut p = V::ZERO; p[ax] = s * h[ax]; p[u] = a; p[w] = b; let q = p.clamp(-inner, inner); let mut n = (p - q).normalize_or_zero(); if n == V::ZERO { n[ax] = s; } p = q + n * bevel;
                if rough > 0. { let edge = 1. - ((h - p.abs()).max_element().min(1.) * 0.); let k = noise(p * 34. + V::splat(seed * 31.)) * 0.6 + noise(p * 90. + V::splat(seed * 17.)) * 0.4; let near = { let mut d = [(h.x - p.x.abs()), (h.y - p.y.abs()), (h.z - p.z.abs())]; d.sort_by(|a, b| a.total_cmp(b)); (1. - d[1] / 0.03).clamp(0., 1.) };
                    p -= n * rough * edge * (k * 0.35 + near * (k - 0.35).max(0.) * 4.); }
                m.pos.push(p.to_array()); m.nrm.push(n.to_array()); } }
            let c = lw.len() as u32; for i in 0..lu.len() as u32 - 1 { for j in 0..c - 1 { let q = base + i * c + j; let t = if s > 0. { [q, q + c, q + 1, q + 1, q + c, q + c + 1] } else { [q, q + 1, q + c, q + 1, q + c + 1, q + c] }; m.idx.extend(t); } } } }
        if rough > 0. { m.smooth() } else { m }
    }
    pub fn sphere(sub: usize, f: impl Fn(V) -> f32, analytic: bool) -> Self {
        let g = (1. + 5f32.sqrt()) / 2.; let mut v: Vec<V> = [(-1., g, 0.), (1., g, 0.), (-1., -g, 0.), (1., -g, 0.), (0., -1., g), (0., 1., g), (0., -1., -g), (0., 1., -g), (g, 0., -1.), (g, 0., 1.), (-g, 0., -1.), (-g, 0., 1.)].iter().map(|&(a, b, c)| V::new(a, b, c).normalize()).collect();
        let mut t: Vec<[u32; 3]> = vec![[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
        for _ in 0..sub { let mut mid: HashMap<(u32, u32), u32> = HashMap::new(); let mut n = vec![]; for [a, b, c] in t { let mut e = |x: u32, y: u32| *mid.entry((x.min(y), x.max(y))).or_insert_with(|| { v.push(((v[x as usize] + v[y as usize]) * 0.5).normalize()); v.len() as u32 - 1 }); let (d, f, g) = (e(a, b), e(b, c), e(c, a)); n.extend([[a, d, g], [b, f, d], [c, g, f], [d, f, g]]); } t = n; }
        let m = Mesh { pos: v.iter().map(|&p| (p * f(p)).to_array()).collect(), nrm: v.iter().map(|p| p.to_array()).collect(), idx: t.concat() }; if analytic { m } else { m.smooth() }
    }
    /// 평면으로 깎아 낸 각진 돌
    pub fn stone(seed: u32) -> Self { let mut r = Rng(seed * 991 + 7); let cut: Vec<(V, f32)> = (0..17).map(|_| (r.dir(), r.r(0.55, 0.98))).collect(); let sq = V::new(1., r.r(0.6, 0.85), r.r(0.7, 1.));
        Self::sphere(4, |p| { let k = cut.iter().map(|(n, d)| d / p.dot(*n).max(0.05)).fold(1.15, f32::min); k * (p * sq).length() * (0.97 + 0.06 * noise(p * 7.)) }, false) }
    /// (반지름, 높이) 윤곽을 y축으로 돌린다
    pub fn lathe(prof: &[(f32, f32)], seg: u32, dent: f32, seed: f32) -> Self {
        let mut m = Mesh::default(); let c = prof.len() as u32;
        for i in 0..=seg { let a = (i % seg) as f32 / seg as f32 * std::f32::consts::TAU; for &(r, y) in prof { let p = V::new(a.cos() * r, y, a.sin() * r); let k = 1. - dent * noise(p * 5. + V::splat(seed * 9.)).powi(3) * if r > 0.2 { 1. } else { 0. }; m.pos.push([p.x * k, p.y, p.z * k]); } }
        for i in 0..seg { for j in 0..c - 1 { let q = i * c + j; m.idx.extend([q, q + 1, q + c, q + 1, q + c + 1, q + c]); } } m.smooth()
    }
    /// 볼록 다각형 판(유리 파편). 평면은 (z, y), 두께는 x
    pub fn prism(poly: &[(f32, f32)], ht: f32) -> Self {
        let mut m = Mesh::default(); let n = poly.len();
        for s in [-1.0f32, 1.] { let b = m.pos.len() as u32; for &(z, y) in poly { m.pos.push([s * ht, y, z]); m.nrm.push([s, 0., 0.]); } for i in 1..n as u32 - 1 { if s > 0. { m.idx.extend([b, b + i + 1, b + i]) } else { m.idx.extend([b, b + i, b + i + 1]) } } }
        for i in 0..n { let (p, q) = (poly[i], poly[(i + 1) % n]); let nn = V::new(0., -(q.0 - p.0), q.1 - p.1).normalize_or_zero(); let b = m.pos.len() as u32; for (s, c) in [(-ht, p), (ht, p), (ht, q), (-ht, q)] { m.pos.push([s, c.1, c.0]); m.nrm.push(nn.to_array()); } m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]); }
        m
    }
}
