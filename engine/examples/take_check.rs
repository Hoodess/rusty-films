//! 실시간 화면과 영상 엔진의 화면에서 구슬이 같은 자리에 있는지 확인한다.
//! 먼저 서버를 켜고 http://localhost:5210/?auto=8 을 연다. 그다음: cargo run --release --example take_check
use rustpp::{take::*, video::*, *};
const MASK: &str = "static float3 sky(NZ nz, float3 d, constant FrameU& f, bool primary) { return 0; }\nstatic Surf material(NZ nz, Hit h, constant FrameU& f) { Surf s = surf(h, 0, 1); s.spec = 0; if (h.mat != M_bowl && h.mat != M_floor) s.emi = 4; return s; }";
fn main() {
    let (w, h, dir) = (540, 960, "out/take-check"); let take = Take::load(format!("{dir}/take.glb")).expect("기록을 읽지 못했다"); let marks: Vec<f32> = std::fs::read_to_string(format!("{dir}/marks.txt")).unwrap().lines().map(|l| l.parse().unwrap()).collect(); let aspect = w as f32 / h as f32;
    let read = |n: String| { let b = std::fs::read(format!("{dir}/{n}")).unwrap(); assert_eq!(b.len(), w * h * 4); let mut o = Vec::with_capacity(b.len()); for r in b.chunks_exact(w * 4).rev() { for p in r.chunks_exact(4) { o.extend([p[2], p[1], p[0], 255]); } } o }; // WebGL은 아래 줄부터 준다
    let mut mask = Renderer::new(w, h); take.install(&mut mask, Some(MASK), 16); let mut film = Renderer::new(w, h); take.install(&mut film, None, 32); let mut worst = 1f64;
    for (i, &t) in marks.iter().enumerate() { let still = Direction { from: t, shutter: 0., ..Default::default() }; let mut s = take.shot(0, 16, aspect, &still); s.sun = 0.; s.bloom = 0.; s.vignette = 0.; s.grain = 0.; let (a, _) = mask.still(0, &s, Quality { spp: 1, subs: 16, adaptive: 0., indirect_octaves: 1, max_diffuse: 1 }); let b = read(format!("mask{i}.raw"));
        let (mut both, mut any) = (0u32, 0u32); for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) { let (x, y) = (p[1] > 110, q[1] > 127); both += (x && y) as u32; any += (x || y) as u32; } let iou = both as f64 / any.max(1) as f64; worst = worst.min(iou);
        let q = Quality::FINAL; let (c, _) = film.still(i as u32, &take.shot(0, q.subs, aspect, &Direction { from: t, ..Default::default() }), q); let r = read(format!("real{i}.raw")); let mut pair = Vec::with_capacity(w * h * 8); for y in 0..h { let k = y * w * 4..(y + 1) * w * 4; pair.extend_from_slice(&r[k.clone()]); pair.extend_from_slice(&c[k]); } save_png(&format!("{dir}/pair{i}.png"), w * 2, h, &pair).unwrap(); println!("{t:.3}초  구슬 {any}픽셀, 겹침 {:.2}%", iou * 100.); }
    println!("가장 낮은 겹침 {:.2}%", worst * 100.); assert!(worst > 0.97, "두 화면의 위치가 다르다");
}
