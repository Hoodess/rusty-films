//! 모든 형상을 식으로 만든다. 모델 파일 없음.
use rapier3d::math::Vector as V;
use std::collections::HashMap;
#[derive(Clone, Default)]
pub struct Mesh { pub pos: Vec<[f32; 3]>, pub nrm: Vec<[f32; 3]>, pub idx: Vec<u32> }

pub fn hash(x: u32) -> f32 { let mut x = x ^ (x >> 16); x = x.wrapping_mul(0x7feb352d); x ^= x >> 15; x = x.wrapping_mul(0x846ca68b); (x ^ (x >> 16)) as f32 / u32::MAX as f32 }
pub struct Rng(pub u32);
impl Rng { pub fn f(&mut self) -> f32 { self.0 = self.0.wrapping_add(0x9e3779b9); hash(self.0) } pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn dir(&mut self) -> V { loop { let v = V::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)); let l = v.length(); if l > 0.05 && l < 1. { return v / l; } } } }
pub fn noise(p: V) -> f32 { let i = p.floor(); let f = p - i; let f = f * f * (V::splat(3.) - f * 2.); let h = |a: i32, b: i32, c: i32| hash(((i.x as i32 + a).wrapping_mul(73856093) ^ (i.y as i32 + b).wrapping_mul(19349663) ^ (i.z as i32 + c).wrapping_mul(83492791)) as u32);
    let l = |a: f32, b: f32, k: f32| a + (b - a) * k; l(l(l(h(0,0,0), h(1,0,0), f.x), l(h(0,1,0), h(1,1,0), f.x), f.y), l(l(h(0,0,1), h(1,0,1), f.x), l(h(0,1,1), h(1,1,1), f.x), f.y), f.z) }

impl Mesh {
    /// 같은 위치의 정점을 묶어 면적 가중 법선을 계산
    fn smooth(mut self) -> Self {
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
/// 판유리의 실제 균열: 충격점에서 뻗는 방사 균열과 그 사이를 잇는 동심 균열. (z, y) 다각형 목록
pub fn fracture(z0: f32, z1: f32, y0: f32, y1: f32, hit: (f32, f32), seed: u32) -> Vec<Vec<(f32, f32)>> {
    let mut r = Rng(seed); let n = 34usize; let rings = [0.0f32, 0.07, 0.15, 0.26, 0.40, 0.58, 0.82, 1.15, 1.62, 2.3, 3.3, 5.2]; let k = rings.len();
    let a0: Vec<f32> = (0..n).map(|i| (i as f32 + r.r(-0.36, 0.36)) / n as f32 * std::f32::consts::TAU).collect();
    let grid: Vec<Vec<(f32, f32)>> = a0.iter().map(|&a| { let mut w = 0.; (0..k).map(|j| { w += r.r(-0.035, 0.035); let rad = rings[j] * if j == 0 { 1. } else { r.r(0.80, 1.20) }; (hit.0 + (a + w).cos() * rad, hit.1 + (a + w).sin() * rad) }).collect() }).collect();
    let clip = |mut p: Vec<(f32, f32)>| { for e in 0..4 { let d = |q: (f32, f32)| match e { 0 => z0 - q.0, 1 => q.0 - z1, 2 => y0 - q.1, _ => q.1 - y1 }; let mut o = vec![]; for a in 0..p.len() { let (u, v) = (p[a], p[(a + 1) % p.len()]); let (du, dv) = (d(u), d(v)); if du <= 0. { o.push(u); } if (du < 0.) != (dv < 0.) && du != dv { let t = du / (du - dv); o.push((u.0 + (v.0 - u.0) * t, u.1 + (v.1 - u.1) * t)); } } p = o; if p.len() < 3 { break; } } p };
    let mut out = vec![]; for i in 0..n { let q = (i + 1) % n; let mut j = 0; while j < k - 1 { let long = j >= 5 && j < k - 2 && r.f() < 0.42; let e = j + if long { 2 } else { 1 }; let poly = vec![grid[i][j], grid[i][e], grid[q][e], grid[q][j]]; let poly = if j == 0 { poly[..3].to_vec() } else { poly }; j = e;
        // 큰 조각은 비스듬히 한 번 더 갈라진다
        let parts = if poly.len() == 4 && r.f() < 0.45 { if r.f() < 0.5 { vec![vec![poly[0], poly[1], poly[2]], vec![poly[0], poly[2], poly[3]]] } else { vec![vec![poly[0], poly[1], poly[3]], vec![poly[1], poly[2], poly[3]]] } } else { vec![poly] };
        for p in parts { let mut p = clip(p); p.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-4); if p.len() < 3 { continue; } let mut area: f32 = (0..p.len()).map(|a| { let (u, v) = (p[a], p[(a + 1) % p.len()]); u.0 * v.1 - v.0 * u.1 }).sum::<f32>() * 0.5; if area < 0. { p.reverse(); area = -area; } if area > 2e-5 { out.push(p); } } } }
    out
}
/// 구가 찌그러뜨린 강판의 깊이(m). 가운데는 구 모양, 둘레는 완만하게 당겨지고 주름이 잡힌다
pub fn dent(z: f32, y: f32) -> f32 { let r = (z * z + y * y).sqrt(); let a = y.atan2(z); let w = noise(V::new(a.cos() * 1.7, a.sin() * 1.7, 4.)); let ring = |c: f32, k: f32| (-((r - c) / k).powi(2)).exp(); let fold = (a * 9. + 3.0 * w).sin() * ring(1.15, 0.42) * 0.050 + (a * 21. + 7. * w).sin() * ring(1.0, 0.30) * 0.016; 0.56 / (1. + (r / 0.90).powi(5)) + fold - (0.065 + 0.05 * w) * ring(1.70, 0.30) }
impl Mesh {
    /// 격납고 강철 바닥. 원점이 추락 지점이고 근처만 촘촘하다. hit = 추락 후
    pub fn floor(x0: f32, x1: f32, zh: f32, hit: bool) -> Self { let line = |a: f32, b: f32| { let mut v = vec![a]; while v[v.len() - 1] < b { let p = v[v.len() - 1]; v.push(p + 0.014 + 0.10 * (p.abs() - 2.0).clamp(0., 4.)); } v }; let (xs, zs) = (line(x0, x1), line(-zh, zh));
        let f = |x: f32, z: f32| if hit { -0.0005 - dent(x, z) } else { 0. }; let mut m = Mesh::default(); let e = 0.008;
        for &z in &zs { for &x in &xs { m.pos.push([x, f(x, z), z]); let (dx, dz) = ((f(x + e, z) - f(x - e, z)) / (2. * e), (f(x, z + e) - f(x, z - e)) / (2. * e)); m.nrm.push(V::new(-dx, 1., -dz).normalize().to_array()); } }
        let c = xs.len() as u32; for j in 0..zs.len() as u32 - 1 { for i in 0..c - 1 { let q = j * c + i; m.idx.extend([q, q + c, q + 1, q + 1, q + c, q + c + 1]); } } m }
    /// 각목 한 토막. 부러진 끝(jag > 0)은 섬유 다발처럼 들쭉날쭉하다. 결은 z 방향
    pub fn timber(h: V, jag: [f32; 2], seed: f32) -> Self { let mut m = Self::bevel_box(h, 0.006, 11, 0., 0.); for p in m.pos.iter_mut() { let k = if p[2] > 0. { 1 } else { 0 }; let j = jag[k]; if j > 0. { let s = if k == 1 { 1. } else { -1. }; let w = ((p[2].abs() - (h.z - 3. * j)) / (3. * j)).clamp(0., 1.); let fib = |a: f32| noise(V::new(p[0] * a + seed, p[1] * a + seed * 3., seed + k as f32 * 7.)); let split = noise(V::new(p[0] * 13. + seed * 5., 0.3, p[1] * 13. + k as f32)) - 0.5; p[2] += s * w * w * j * (3.4 * split + 1.9 * (fib(60.) - 0.5) + 1.3 * (fib(150.) - 0.5)); } } m.smooth() }
    /// 도약 경사로: 윤곽을 z로 밀어낸 덩어리
    pub fn ramp(prof: &[(f32, f32)], zh: f32) -> Self { let mut m = Mesh::default(); let quad = |m: &mut Mesh, q: [V; 4]| { let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(V::Y); let b = m.pos.len() as u32; for p in q { m.pos.push(p.to_array()); m.nrm.push(n.to_array()); } m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]); };
        for w in prof.windows(2) { let (a, b) = (w[0], w[1]); quad(&mut m, [V::new(a.0, a.1, zh), V::new(b.0, b.1, zh), V::new(b.0, b.1, -zh), V::new(a.0, a.1, -zh)]); quad(&mut m, [V::new(a.0, 0., zh), V::new(b.0, 0., zh), V::new(b.0, b.1, zh), V::new(a.0, a.1, zh)]); quad(&mut m, [V::new(b.0, 0., -zh), V::new(a.0, 0., -zh), V::new(a.0, a.1, -zh), V::new(b.0, b.1, -zh)]); }
        let e = prof[prof.len() - 1]; quad(&mut m, [V::new(e.0, 0., zh), V::new(e.0, 0., -zh), V::new(e.0, e.1, -zh), V::new(e.0, e.1, zh)]); m }
}
