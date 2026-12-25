//! 엔진 예제. cargo run --release --example showcase -- still 1.0 | preview | final
mod scene; use rustpp::{*, video::*}; use scene::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let mode = a.first().map_or("still", |s| s.as_str()); let q = if mode == "preview" { Quality::PREVIEW } else { Quality::FINAL }; let (w, h) = if mode == "preview" { (960, 540) } else { (1920, 1080) };
    let mut r = Renderer::new(w, h); let s = Scene::new(&mut r, q.subs); let secs = a.get(1).map_or(if mode == "still" { 1. } else { 4. }, |s| s.parse::<f32>().expect("시각은 숫자로 적는다")); let n = (secs * FPS as f32) as u32;
    match mode {
        "still" => { let (img, st) = r.still(n, &s.shot(n, q.subs), q); save_png("out/still.png", w, h, &img).unwrap(); println!("out/still.png  GPU {:.2}초, 픽셀당 표본 {:.0}", st.gpu, st.samples); }
        "preview" | "final" => { let path = format!("out/{mode}.mp4"); let mut v = Video::new(&path, w, h, FPS, 14).unwrap(); let t = std::time::Instant::now(); r.sequence(0..n, q, |f| s.shot(f, q.subs), |_, b, _| v.frame(b).unwrap()); v.finish().unwrap(); println!("{path}  {n}프레임 {:.1}초", t.elapsed().as_secs_f32()); }
        _ => { eprintln!("still 시각 | preview [길이] | final [길이]"); std::process::exit(2) } }
}
