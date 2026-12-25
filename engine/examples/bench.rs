//! 속도와 화질 측정. 엔진을 고칠 때마다 돌린다. cargo run --release --example bench [-- save]
//! 정답(1,024표본) 화면과 비교해 PSNR을 재고, save로 저장해 둔 지난 결과와 견준다
mod scene; use rustpp::{*, video::*}; use scene::*; use std::collections::HashMap;
fn main() {
    let save = std::env::args().any(|a| a == "save"); let (w, h) = (960, 540); let mut r = Renderer::new(w, h); let s = Scene::new(&mut r, 32); let path = "out/bench.txt";
    let old: HashMap<String, (f64, f64)> = std::fs::read_to_string(path).unwrap_or_default().lines().filter_map(|l| { let p: Vec<&str> = l.split('\t').collect(); Some((p.first()?.to_string(), (p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?))) }).collect();
    let full = Quality { spp: 4, adaptive: 0., indirect_octaves: 9, ..Quality::FINAL }; let mut out = String::new(); println!("{:<14}{:>9}{:>9}{:>9}   지난 결과와 차이", "설정", "GPU ms", "표본", "PSNR"); r.still(24, &s.shot(24, 32), Quality { spp: 1, ..full });
    let refs: Vec<_> = [24, 72].map(|f| (f, r.still(f, &s.shot(f, 32), Quality::REFERENCE).0)).into();
    for (name, q) in [("full-128", full), ("full-64", Quality { spp: 2, ..full }), ("final", Quality::FINAL), ("preview", Quality::PREVIEW)] { let (mut ms, mut sm, mut db) = (0., 0., 0.);
        for (f, rf) in &refs { let shot = s.shot(*f, q.subs); let mut best = f64::MAX; let mut img = vec![]; for _ in 0..3 { let (i, st) = r.still(*f, &shot, q); best = best.min(st.gpu); sm += st.samples / 6.; img = i; } ms += best * 500.; db += psnr(rf, &img) / 2.; }
        let d = old.get(name).map_or("(없음)".into(), |(a, b)| format!("{:+.0}% 시간, {:+.2} dB", (ms / a - 1.) * 100., db - b)); println!("{name:<14}{ms:>9.0}{sm:>9.0}{db:>9.2}   {d}"); out += &format!("{name}\t{ms}\t{db}\n"); }
    if save { std::fs::write(path, out).unwrap(); println!("{path}에 저장했다"); }
}
