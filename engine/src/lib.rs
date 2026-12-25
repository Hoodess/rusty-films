//! Rust++ Engine for Claude. 영상은 장면과 `sky`, `material` 셰이더만 쓰고 나머지는 엔진이 맡는다.
pub mod curves; pub mod mesh; pub mod model; pub mod take; pub mod video;
pub use curves::Curves; pub use glam::{Quat, Vec3}; pub use mesh::Mesh; pub use model::Part;
use std::{ffi::{CString, c_char, c_void}, ops::Range, sync::mpsc};

#[repr(C)] #[derive(Clone, Copy, Debug)] pub struct Inst { pub r: [[f32; 4]; 3], pub mesh: u32, pub mat: u32, pub seed: u32, pub prm: f32 }
#[repr(C, align(16))] #[derive(Clone, Copy)] struct Cam { pos: [f32; 4], right: [f32; 4], up: [f32; 4], fwd: [f32; 4] }
#[repr(C, align(16))] #[derive(Clone, Copy)] struct FrameU { w: u32, h: u32, spp: u32, subs: u32, frame: u32, sub: u32, ninst: u32, grain_mat: u32, sun: [f32; 4], sun_col: [f32; 4], look: [f32; 4], quality: [f32; 4], user: [[f32; 4]; 4] }
/// 알갱이 하나. `v`는 셔터가 열린 동안 움직이는 거리, `col`은 `rgb()`로 만든 색
#[repr(C)] #[derive(Clone, Copy, Debug)] pub struct Grain { pub p: [f32; 3], pub r: f32, pub v: [f32; 3], pub col: u32 }

unsafe extern "C" {
    fn rt_new(w: i32, h: i32, slots: i32) -> *mut c_void;
    fn rt_mesh(r: *mut c_void, p: *const f32, n: *const f32, nv: i32, i: *const u32, ni: i32) -> i32;
    fn rt_curves(r: *mut c_void, p: *const f32, c: *const u32, n: i32, i: *const u32, ni: i32) -> i32;
    fn rt_commit(r: *mut c_void, src: *const c_char, inst: i32, grains: i32, subs: i32) -> i32;
    fn rt_trace(r: *mut c_void, slot: i32, f: *const FrameU, c: *const Cam, i: *const Inst, n: i32, g: *const Grain, ng: i32, stats: *mut f64) -> i32;
    fn rt_finish(r: *mut c_void, slot: i32, out: *mut u8) -> i32;
    fn rt_free(r: *mut c_void);
}

/// 0~1 선형 색을 알갱이와 곡선에 쓰는 형식으로 바꾼다(제곱근으로 저장하고 셰이더가 되돌린다)
pub fn rgb(c: [f32; 3]) -> u32 { let q = c.map(|v| (v.clamp(0., 1.).sqrt() * 255. + 0.5) as u32); q[0] | q[1] << 8 | q[2] << 16 | 255 << 24 }
/// 모형을 놓는다: 모형 번호, 재질 번호, 위치, 회전, 크기
pub fn place(mesh: u32, mat: u32, p: Vec3, q: Quat, s: Vec3) -> Inst { let (x, y, z) = (q * Vec3::X * s.x, q * Vec3::Y * s.y, q * Vec3::Z * s.z); Inst { r: [[x.x, y.x, z.x, p.x], [x.y, y.y, z.y, p.y], [x.z, y.z, z.z, p.z]], mesh, mat, seed: 0, prm: 0. } }
impl Inst { pub fn seed(mut self, s: u32) -> Self { self.seed = s; self } pub fn prm(mut self, v: f32) -> Self { self.prm = v; self } }

/// fov: 세로 화각(도). lens: 조리개 반지름(0이면 심도 없음). focus: 초점까지의 거리
#[derive(Clone, Copy, Debug)] pub struct View { pub pos: Vec3, pub at: Vec3, pub fov: f32, pub roll: f32, pub lens: f32, pub focus: f32, pub expo: f32 }
impl View { fn cam(&self) -> Cam { let f = (self.at - self.pos).normalize(); let r0 = f.cross(Vec3::Y).normalize(); let u0 = r0.cross(f); let (s, c) = self.roll.sin_cos(); let (r, u) = (r0 * c + u0 * s, u0 * c - r0 * s); let w = |a: Vec3, k: f32| [a.x, a.y, a.z, k]; Cam { pos: w(self.pos, (self.fov.to_radians() * 0.5).tan()), right: w(r, self.lens), up: w(u, self.focus), fwd: w(f, self.expo) } } }

/// 화질. `spp * subs`가 픽셀당 최대 표본 수이고 둘 다 2의 거듭제곱이어야 한다
#[derive(Clone, Copy, Debug)] pub struct Quality { pub spp: u32, pub subs: u32,
    /// 이보다 깨끗해진 픽셀은 멈춘다. 0이면 끝까지 쏜다
    pub adaptive: f32,
    /// 간접광의 무늬 옥타브 수. 9면 줄이지 않는다
    pub indirect_octaves: u32, pub max_diffuse: u32 }
impl Quality { pub const FINAL: Self = Quality { spp: 2, subs: 32, adaptive: 0.014, indirect_octaves: 2, max_diffuse: 5 }; pub const PREVIEW: Self = Quality { spp: 1, subs: 16, adaptive: 0.03, indirect_octaves: 1, max_diffuse: 3 }; pub const REFERENCE: Self = Quality { spp: 32, subs: 32, adaptive: 0., indirect_octaves: 9, max_diffuse: 5 }; }

/// 한 프레임에 필요한 모든 것. `views`와 `insts`는 셔터 안의 순간마다 하나씩(또는 멈춰 있으면 하나만) 넣는다
#[derive(Clone)] pub struct Shot { pub views: Vec<View>, pub insts: Vec<Vec<Inst>>, pub grains: Vec<Grain>, pub grain_mat: u32, pub sun_dir: Vec3, pub sun: f32, pub sun_col: [f32; 3], pub sun_size: f32, pub grain: f32, pub bloom: f32, pub vignette: f32, pub fade: f32, pub indirect_max: f32, pub user: [[f32; 4]; 4] }
impl Shot { pub fn new(view: View, insts: Vec<Inst>) -> Self { Shot { views: vec![view], insts: vec![insts], grains: vec![], grain_mat: 0, sun_dir: Vec3::new(0.4, 0.7, 0.3).normalize(), sun: 4., sun_col: [1., 0.88, 0.72], sun_size: 0.9996, grain: 0.03, bloom: 0.05, vignette: 0.5, fade: 1., indirect_max: 3., user: [[0.; 4]; 4] } } }

#[derive(Clone, Copy, Debug, Default)] pub struct Stats { pub gpu: f64, pub samples: f64 }
pub struct Renderer { ptr: *mut c_void, pub w: usize, pub h: usize, slots: usize, curves: bool, committed: Option<(usize, usize, u32)> }
#[derive(Clone, Copy)] struct Ptr(*mut c_void);
// SAFETY: 슬롯마다 버퍼가 따로 있고, 한 슬롯은 한 번에 한 스레드만 쓴다(sequence의 채널이 보장한다).
unsafe impl Send for Ptr {}
impl Ptr { fn finish(&self, slot: usize, out: &mut [u8]) { assert_eq!(unsafe { rt_finish(self.0, slot as i32, out.as_mut_ptr()) }, 1, "현상 실패"); } }

impl Renderer {
    pub fn new(w: usize, h: usize) -> Self { let slots = 3; let ptr = unsafe { rt_new(w as i32, h as i32, slots as i32) }; assert!(!ptr.is_null(), "렌더러를 만들지 못했다"); Renderer { ptr, w, h, slots, curves: false, committed: None } }
    pub fn mesh(&mut self, m: &Mesh) -> u32 { assert!(self.committed.is_none(), "commit 전에 모형을 넣어야 한다"); assert!(m.pos.len() == m.nrm.len() && !m.idx.is_empty() && m.idx.len() % 3 == 0 && m.idx.iter().all(|&i| (i as usize) < m.pos.len()), "모형이 올바르지 않다"); unsafe { rt_mesh(self.ptr, m.pos.as_ptr().cast(), m.nrm.as_ptr().cast(), m.pos.len() as i32, m.idx.as_ptr(), m.idx.len() as i32) as u32 } }
    pub fn curves(&mut self, c: &Curves) -> u32 { assert!(self.committed.is_none(), "commit 전에 곡선을 넣어야 한다"); assert!(!c.idx.is_empty() && c.pts.len() == c.col.len(), "곡선이 비어 있다"); self.curves = true; unsafe { rt_curves(self.ptr, c.pts.as_ptr().cast(), c.col.as_ptr(), c.pts.len() as i32, c.idx.as_ptr(), c.idx.len() as i32) as u32 } }
    /// 모형을 다 넣은 뒤 한 번 부른다. `shader`에는 `sky()`와 `material()`이 있어야 한다
    pub fn commit(&mut self, shader: &str, max_inst: usize, max_grains: usize, max_subs: u32) {
        let mut defs = String::new(); if self.curves { defs += "#define HAS_CURVES\n"; } if max_grains > 0 { defs += "#define HAS_GRAINS\n"; }
        let src = CString::new(format!("#include <metal_stdlib>\nusing namespace metal;\n{defs}{}{}\n{shader}\n{}", include_str!("../native/shared.h"), include_str!("../native/prelude.metal"), include_str!("../native/trace.metal"))).unwrap();
        assert_eq!(unsafe { rt_commit(self.ptr, src.as_ptr(), max_inst as i32, max_grains as i32, max_subs as i32) }, 1, "셰이더나 가속 구조를 만들지 못했다"); self.committed = Some((max_inst, max_grains, max_subs)); }
    fn trace(&self, slot: usize, frame: u32, s: &Shot, q: Quality) -> Stats {
        let (mi, mg, ms) = self.committed.expect("commit을 먼저 불러야 한다"); let subs = q.subs as usize; assert!(q.spp.is_power_of_two() && q.subs.is_power_of_two() && q.subs <= ms, "spp와 subs는 2의 거듭제곱이고 commit에서 정한 수를 넘지 않아야 한다");
        let pick = |n: usize, k: usize| if n == 1 { 0 } else { assert_eq!(n, subs, "순간의 수가 subs와 다르다"); k }; let cams: Vec<Cam> = (0..subs).map(|k| s.views[pick(s.views.len(), k)].cam()).collect(); let n = s.insts[0].len(); assert!(n <= mi && s.grains.len() <= mg, "commit에서 정한 크기를 넘었다");
        let mut insts = Vec::with_capacity(n * subs); for k in 0..subs { let l = &s.insts[pick(s.insts.len(), k)]; assert_eq!(l.len(), n, "순간마다 물체 수가 같아야 한다"); insts.extend_from_slice(l); }
        let d = s.sun_dir.normalize(); let f = FrameU { w: self.w as u32, h: self.h as u32, spp: q.spp, subs: q.subs, frame, sub: 0, ninst: 0, grain_mat: s.grain_mat, sun: [d.x, d.y, d.z, s.sun], sun_col: [s.sun_col[0], s.sun_col[1], s.sun_col[2], s.sun_size], look: [s.grain, s.bloom, s.vignette, s.fade], quality: [q.adaptive, q.indirect_octaves as f32, q.max_diffuse as f32, s.indirect_max], user: s.user };
        let mut st = [0f64; 2]; assert_eq!(unsafe { rt_trace(self.ptr, slot as i32, &f, cams.as_ptr(), insts.as_ptr(), n as i32, s.grains.as_ptr(), s.grains.len() as i32, st.as_mut_ptr()) }, 1, "추적 실패"); Stats { gpu: st[0], samples: st[1] } }
    /// 정지 화면 한 장(BGRA)
    pub fn still(&mut self, frame: u32, s: &Shot, q: Quality) -> (Vec<u8>, Stats) { let st = self.trace(0, frame, s, q); let mut out = vec![0; self.w * self.h * 4]; Ptr(self.ptr).finish(0, &mut out); (out, st) }
    /// 여러 프레임. 다음 프레임을 추적하는 동안 앞 프레임의 노이즈를 지운다. `sink`는 순서대로 불린다
    pub fn sequence(&mut self, frames: Range<u32>, q: Quality, mut build: impl FnMut(u32) -> Shot, mut sink: impl FnMut(u32, &[u8], Stats) + Send) {
        let (free_tx, free) = mpsc::channel(); for s in 0..self.slots { free_tx.send(s).unwrap(); } let (tx, rx) = mpsc::channel::<(usize, u32, Stats)>(); let ptr = Ptr(self.ptr); let size = self.w * self.h * 4;
        std::thread::scope(|sc| { sc.spawn(move || { let ptr = ptr; let p = &ptr; let mut buf = vec![0; size]; for (slot, n, st) in rx { p.finish(slot, &mut buf); free_tx.send(slot).ok(); sink(n, &buf, st); } });
            for n in frames { let shot = build(n); let Ok(slot) = free.recv() else { break }; let st = self.trace(slot, n, &shot, q); if tx.send((slot, n, st)).is_err() { break; } } drop(tx); }); }
}
impl Drop for Renderer { fn drop(&mut self) { unsafe { rt_free(self.ptr) } } }
