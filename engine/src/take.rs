//! 실시간 콘텐츠의 기록(.glb)을 읽어 영상으로 되살린다. 기록은 `bridge/recorder.js`가 만든다.
//! 표준 glTF 애니메이션이라 블렌더나 three.js에서 내보낸 것도 읽는다(뼈대와 모양 변형은 아직 안 된다).
use crate::{Inst, Mesh, Renderer, Shot, View, model}; use glam::{Mat4, Quat, Vec3 as V}; use gltf::animation::{Interpolation, util::ReadOutputs}; use std::{collections::HashMap, error::Error, path::Path};

/// 시간에 따라 변하는 값. 기록 간격이 들쭉날쭉해도 되고, 기록 사이의 순간도 물어볼 수 있다
#[derive(Clone, Default)] struct Keys<T> { t: Vec<f32>, v: Vec<T>, step: bool }
impl<T: Copy> Keys<T> { fn at(&self, t: f32, mix: impl Fn(T, T, f32) -> T) -> Option<T> {
    let k = self.t.partition_point(|&x| x <= t); if k == 0 { return self.v.first().copied(); } if self.step || k == self.t.len() { return Some(self.v[k - 1]); } let (a, b) = (self.t[k - 1], self.t[k]); Some(mix(self.v[k - 1], self.v[k], (t - a) / (b - a))) } }
struct Node { up: Option<usize>, rest: (V, Quat, V), p: Keys<V>, q: Keys<Quat>, s: Keys<V> }
#[derive(Clone, Debug)] pub struct Material { pub name: String, pub color: [f32; 3], pub metal: f32, pub rough: f32, pub glass: f32, pub emit: [f32; 3] }
/// 소리를 붙일 순간. `data`에는 콘텐츠가 함께 적은 숫자들이 들어 있다
#[derive(Clone, Debug)] pub struct Event { pub t: f32, pub name: String, pub data: HashMap<String, f32> }
/// 찍는 방법. 움직임은 그대로 두고 카메라와 시간만 영상에 맞게 바꾼다
#[derive(Clone, Copy, Debug)] pub struct Direction { pub from: f32, /** 1보다 작으면 느린 화면 */ pub speed: f32, pub fps: u32, /** 셔터가 열려 있는 비율 */ pub shutter: f32, /** 조리개 반지름. 0이면 심도 없음 */ pub lens: f32,
    /// 손떨림과 머리 떨림을 고르게 하는 시간(초). 0이면 기록 그대로
    pub steady: f32 }
impl Default for Direction { fn default() -> Self { Direction { from: 0., speed: 1., fps: 60, shutter: 0.5, lens: 0., steady: 0. } } }

pub struct Take { meshes: Vec<Mesh>, pub materials: Vec<Material>, nodes: Vec<Node>, draws: Vec<(usize, u32, u32)>, cam: (usize, f32, f32), focus: Option<usize>, sun: Option<(usize, f32, [f32; 3])>, pub seconds: f32, pub exposure: f32, pub events: Vec<Event> }
impl Take {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let path = path.as_ref(); let g = gltf::Gltf::open(path)?; let bufs = model::buffers(&g, path)?; let scene = g.default_scene().or_else(|| g.scenes().next()).ok_or("장면이 없다")?;
        let mut nodes: Vec<Node> = g.nodes().map(|n| { let (p, q, s) = n.transform().decomposed(); Node { up: None, rest: (p.into(), Quat::from_array(q).normalize(), s.into()), p: Keys::default(), q: Keys::default(), s: Keys::default() } }).collect(); for n in g.nodes() { for c in n.children() { nodes[c.index()].up = Some(n.index()); } }
        let mut materials: Vec<Material> = g.materials().map(|m| { let p = m.pbr_metallic_roughness(); let c = p.base_color_factor(); let clear = m.transmission().is_some_and(|t| t.transmission_factor() > 0.5); Material { name: m.name().unwrap_or("").into(), color: [c[0], c[1], c[2]], metal: p.metallic_factor(), rough: p.roughness_factor(), glass: if clear { m.ior().unwrap_or(1.5) } else { 0. }, emit: m.emissive_factor() } }).collect(); let plain = materials.len() as u32;
        let (mut meshes, mut seen, mut draws, mut cam, mut focus, mut sun) = (vec![], HashMap::new(), vec![], None, None, None); let mut stack: Vec<_> = scene.nodes().collect();
        while let Some(n) = stack.pop() { let i = n.index(); stack.extend(n.children()); if n.skin().is_some() { return Err("뼈대로 움직이는 모형은 아직 읽지 못한다".into()); }
            if let Some(c) = n.camera() && let gltf::camera::Projection::Perspective(p) = c.projection() && cam.is_none() { cam = Some((i, p.yfov(), p.aspect_ratio().unwrap_or(16. / 9.))); }
            if n.name() == Some("focus") { focus = Some(i); } if let Some(l) = n.light() && matches!(l.kind(), gltf::khr_lights_punctual::Kind::Directional) { sun = Some((i, l.intensity(), l.color())); }
            for pr in n.mesh().iter().flat_map(|m| m.primitives()) { if pr.mode() != gltf::mesh::Mode::Triangles { continue; }
                let key: Vec<_> = [pr.get(&gltf::Semantic::Positions), pr.get(&gltf::Semantic::Normals), pr.indices()].iter().map(|a| a.as_ref().map(|a| a.index())).collect(); let me = match seen.get(&key) { Some(&k) => k, None => { meshes.push(model::primitive(&pr, &bufs)?); seen.insert(key, meshes.len() as u32 - 1); meshes.len() as u32 - 1 } }; draws.push((i, me, pr.material().index().map_or(plain, |m| m as u32))); } }
        if draws.is_empty() { return Err("삼각형 모형이 없다".into()); } draws.sort(); if draws.iter().any(|d| d.2 == plain) { materials.push(Material { name: "plain".into(), color: [0.8; 3], metal: 0., rough: 0.6, glass: 0., emit: [0.; 3] }); }
        let mut seconds = 0f32;
        for a in g.animations().take(1) { for c in a.channels() { let r = c.reader(|b| bufs.get(b.index()).map(|v| v.as_slice())); let t: Vec<f32> = r.read_inputs().ok_or("시간 기록이 없다")?.collect(); let step = match c.sampler().interpolation() { Interpolation::Linear => false, Interpolation::Step => true, Interpolation::CubicSpline => return Err("곡선 보간 애니메이션은 아직 읽지 못한다".into()) };
            if t.is_empty() || t.iter().any(|x| !x.is_finite()) || t.windows(2).any(|w| w[1] <= w[0]) { return Err("시간 기록의 순서가 잘못됐다".into()); } seconds = seconds.max(t[t.len() - 1]); let n = &mut nodes[c.target().node().index()]; let k = t.len();
            let ok = match r.read_outputs().ok_or("움직임 기록이 없다")? { ReadOutputs::Translations(v) => { n.p = Keys { t, v: v.map(V::from).collect(), step }; n.p.v.len() == k } ReadOutputs::Rotations(v) => { n.q = Keys { t, v: v.into_f32().map(|q| Quat::from_array(q).normalize()).collect(), step }; n.q.v.len() == k } ReadOutputs::Scales(v) => { n.s = Keys { t, v: v.map(V::from).collect(), step }; n.s.v.len() == k } ReadOutputs::MorphTargetWeights(_) => return Err("모양이 변하는 모형은 아직 읽지 못한다".into()) }; if !ok { return Err("움직임 기록의 개수가 맞지 않는다".into()); } } }
        let mut exposure = 1.; let mut events = vec![];
        if let Some(x) = scene.extras() { let x: gltf::json::Value = gltf::json::deserialize::from_str(x.get())?; let f = |k: &str| x.get(k).and_then(|v| v.as_f64()).map(|v| v as f32); if let Some(e) = f("exposure") { exposure = e; } if let Some(s) = f("seconds") { seconds = seconds.max(s); }
            for e in x.get("events").and_then(|e| e.as_array()).into_iter().flatten() { let Some(t) = e.get("t").and_then(|t| t.as_f64()) else { continue }; events.push(Event { t: t as f32, name: e.get("name").and_then(|n| n.as_str()).unwrap_or("").into(), data: e.as_object().into_iter().flatten().filter(|(k, _)| *k != "t").filter_map(|(k, v)| Some((k.clone(), v.as_f64()? as f32))).collect() }); } }
        events.sort_by(|a: &Event, b| a.t.total_cmp(&b.t)); Ok(Take { meshes, materials, nodes, draws, cam: cam.ok_or("카메라가 없다")?, focus, sun, seconds, exposure, events })
    }
    fn world(&self, i: usize, t: f32) -> Mat4 { let n = &self.nodes[i]; let l = |a: V, b: V, k: f32| a.lerp(b, k); let m = Mat4::from_scale_rotation_translation(n.s.at(t, l).unwrap_or(n.rest.2), n.q.at(t, |a, b, k| a.slerp(b, k)).unwrap_or(n.rest.1), n.p.at(t, l).unwrap_or(n.rest.0)); n.up.map_or(m, |u| self.world(u, t) * m) }
    /// 렌더러에 모형과 재질을 넣는다. `shader`가 있으면 그 안의 `sky`와 `material`을 쓴다.
    /// 그 안에서 `take_sky(d)`, `take_material(h)`로 기본값을 부르고, `h.mat == M_이름`으로 재질을 골라 바꿀 수 있다
    pub fn install(&self, r: &mut Renderer, shader: Option<&str>, subs: u32) {
        for m in &self.meshes { r.mesh(m); } let mut s = String::from("struct TakeMat { float4 color, emit, prm; };\nconstant TakeMat TAKE[] = {\n"); let f = |v: f32| format!("{v:?}f");
        for m in &self.materials { s += &format!("  {{ float4({}, {}, {}, 1), float4({}, {}, {}, 0), float4({}, {}, {}, 0) }},\n", f(m.color[0]), f(m.color[1]), f(m.color[2]), f(m.emit[0]), f(m.emit[1]), f(m.emit[2]), f(m.metal), f(m.rough), f(m.glass)); } s += "};\n";
        let mut names = std::collections::HashSet::new(); for (k, m) in self.materials.iter().enumerate() { let n: String = m.name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect(); if names.insert(n.clone()) { s += &format!("constant uint M_{n} = {k};\n"); } }
        if shader.is_some() { s += "#define TAKE_CUSTOM\n"; } s += include_str!("../native/take.metal"); s += shader.unwrap_or(""); r.commit(&s, self.draws.len(), 0, subs); }
    /// 기록된 카메라. `aspect`가 기록 때보다 좁으면 그때 보이던 것이 잘리지 않게 화각을 넓힌다
    pub fn view(&self, t: f32, aspect: f32, d: &Direction) -> View {
        let (node, fov, was) = self.cam; let (mut p, mut f, mut u, mut w) = (V::ZERO, V::ZERO, V::ZERO, 0.); let n = if d.steady > 0. { 12i32 } else { 0 };
        for k in -n..=n { let x = k as f32 / n.max(1) as f32; let g = (-4.5 * x * x).exp(); let m = self.world(node, (t + x * d.steady).clamp(0., self.seconds)); p += m.w_axis.truncate() * g; f -= m.z_axis.truncate().normalize() * g; u += m.y_axis.truncate().normalize() * g; w += g; }
        p /= w; f = f.normalize(); let r0 = f.cross(V::Y).normalize(); let u0 = r0.cross(f); let roll = (-u.dot(r0)).atan2(u.dot(u0)); let dist = self.focus.map_or(3., |i| (self.world(i, t).w_axis.truncate() - p).dot(f)).max(0.05);
        View { pos: p, at: p + f, fov: (2. * ((fov * 0.5).tan() * (was / aspect).max(1.)).atan()).to_degrees(), roll, lens: d.lens, focus: dist, expo: self.exposure } }
    pub fn insts(&self, t: f32) -> Vec<Inst> { self.draws.iter().map(|&(n, mesh, mat)| { let m = self.world(n, t); let c = m.to_cols_array_2d(); let ok = m.determinant().abs() > 1e-15; let e = 1e-4; // 숨긴 물체는 멀리 치워 둔다
        let r = [0, 1, 2].map(|k| if ok { [c[0][k], c[1][k], c[2][k], c[3][k]] } else { let mut v = [0.; 4]; v[k] = e; v[3] = if k == 1 { -5000. } else { 0. }; v }); Inst { r, mesh, mat, seed: n as u32, prm: 0. } }).collect() }
    /// 영상의 프레임 수
    pub fn frames(&self, d: &Direction, to: f32) -> u32 { ((to.min(self.seconds) - d.from).max(0.) / d.speed * d.fps as f32).round() as u32 }
    /// 영상의 `n`번째 프레임. 셔터가 열린 동안의 움직임까지 기록에서 되살린다
    pub fn shot(&self, n: u32, subs: u32, aspect: f32, d: &Direction) -> Shot {
        let step = d.speed / d.fps as f32; let t = d.from + n as f32 * step; let at = |k: u32| t + (k as f32 + 0.5) / subs as f32 * d.shutter * step; let mut s = Shot::new(self.view(t, aspect, d), vec![]);
        s.views = (0..subs).map(|k| self.view(at(k), aspect, d)).collect(); s.insts = (0..subs).map(|k| self.insts(at(k))).collect(); s.vignette = 0.2;
        match self.sun { Some((i, power, col)) => { s.sun_dir = self.world(i, t).z_axis.truncate().normalize(); s.sun = power; s.sun_col = col; } None => s.sun = 0. } s }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn keys_interpolate() { let k = Keys { t: vec![0., 1., 3.], v: vec![0., 10., 30.], step: false }; let l = |a: f32, b: f32, x: f32| a + (b - a) * x; assert_eq!([-1., 0.5, 1., 2., 9.].map(|t| k.at(t, l).unwrap()), [0., 5., 10., 20., 30.]); let k = Keys { step: true, ..k }; assert_eq!([0.9, 1., 2.9, 3.].map(|t| k.at(t, l).unwrap()), [0., 10., 10., 30.]); }
}
