//! 실시간 콘텐츠의 기록을 영상으로 만든다.
//! cargo run --release --example take -- 기록.glb still 1.0 | preview | final  [--size 1080x1920] [--from 0] [--to 8] [--speed 1] [--fps 60] [--lens 0.02] [--steady 0.2] [--out out/영상.mp4]
use rustpp::{take::*, video::*, *};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect(); let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)); let num = |k: &str, d: f32| -> Result<f32, String> { opt(k).map_or(Ok(d), |v| v.parse().ok().filter(|v: &f32| v.is_finite() && *v >= 0.).ok_or(format!("{k} 뒤에는 0 이상의 숫자를 적는다"))) };
    let [Some(path), Some(mode)] = [a.first(), a.get(1)] else { return Err("쓰는 법: take 기록.glb still 1.0 | preview | final".into()) }; let q = if mode == "preview" { Quality::PREVIEW } else { Quality::FINAL };
    let (w, h) = match opt("--size") { Some(s) => s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).filter(|&(w, h): &(usize, usize)| w % 2 == 0 && h % 2 == 0 && w.clamp(16, 7680) == w && h.clamp(16, 7680) == h).ok_or("크기는 1080x1920처럼 짝수로 적는다")?, None if mode == "preview" => (540, 960), None => (1080, 1920) };
    let take = Take::load(path)?; let d = Direction { from: num("--from", 0.)?, speed: num("--speed", 1.)?.max(0.01), fps: (num("--fps", if mode == "preview" { 30. } else { 60. })? as u32).clamp(1, 240), lens: num("--lens", 0.02)?, steady: num("--steady", 0.)?, ..Default::default() }; let aspect = w as f32 / h as f32;
    println!("기록 {:.2}초, 재질 {}개, 소리 순간 {}개", take.seconds, take.materials.len(), take.events.len()); let mut r = Renderer::new(w, h); take.install(&mut r, None, q.subs); std::fs::create_dir_all("out")?;
    match mode.as_str() {
        "still" => { let t = a.get(2).and_then(|t| t.parse().ok()).unwrap_or(0.); let d = Direction { from: t, ..d }; let out = opt("--out").map_or("out/take.png", |s| s); let (img, st) = r.still(0, &take.shot(0, q.subs, aspect, &d), q); save_png(out, w, h, &img)?; println!("{out}  GPU {:.2}초, 픽셀당 표본 {:.0}", st.gpu, st.samples); }
        "preview" | "final" => { let n = take.frames(&d, num("--to", take.seconds)?); if n == 0 { return Err("만들 프레임이 없다".into()); } let name = format!("out/take-{mode}.mp4"); let out = opt("--out").unwrap_or(&name); let mut v = Video::new(out, w, h, d.fps, 14)?; let t = std::time::Instant::now();
            r.sequence(0..n, q, |k| take.shot(k, q.subs, aspect, &d), |k, b, _| { v.frame(b).unwrap(); if (k + 1) % 10 == 0 || k + 1 == n { println!("진행 {}/{n}", k + 1); } }); v.finish()?; println!("{out}  {n}프레임 {:.1}초", t.elapsed().as_secs_f32()); }
        _ => return Err("still, preview, final 가운데 하나를 적는다".into()) } Ok(())
}
