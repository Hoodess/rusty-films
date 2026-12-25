//! ffmpeg로 그림과 영상을 저장한다
use std::{io::{self, Write}, process::{Child, Command, Stdio}};
fn spawn(w: usize, h: usize, fps: u32, args: &[&str], out: &str) -> io::Result<Child> { Command::new("ffmpeg").args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{w}x{h}"), "-r", &fps.to_string(), "-i", "-"]).args(args).arg(out).stdin(Stdio::piped()).spawn() }
pub struct Video(Child);
impl Video {
    pub fn new(path: &str, w: usize, h: usize, fps: u32, crf: u32) -> io::Result<Self> { spawn(w, h, fps, &["-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-c:v", "libx264", "-preset", "medium", "-crf", &crf.to_string(), "-movflags", "+faststart"], path).map(Video) }
    pub fn frame(&mut self, bgra: &[u8]) -> io::Result<()> { self.0.stdin.as_mut().unwrap().write_all(bgra) }
    pub fn finish(mut self) -> io::Result<()> { drop(self.0.stdin.take()); let s = self.0.wait()?; if s.success() { Ok(()) } else { Err(io::Error::other("ffmpeg가 실패했다")) } }
}
pub fn save_png(path: &str, w: usize, h: usize, bgra: &[u8]) -> io::Result<()> { let mut v = Video(spawn(w, h, 1, &["-frames:v", "1", "-pix_fmt", "rgb24", "-update", "1"], path)?); v.frame(bgra)?; v.finish() }
/// 두 화면의 차이(dB). 클수록 비슷하다
pub fn psnr(a: &[u8], b: &[u8]) -> f64 { assert_eq!(a.len(), b.len()); let s: f64 = a.chunks_exact(4).zip(b.chunks_exact(4)).map(|(x, y)| (0..3).map(|k| (x[k] as f64 - y[k] as f64).powi(2)).sum::<f64>()).sum(); let mse = s / (a.len() / 4 * 3) as f64; if mse == 0. { f64::INFINITY } else { 10. * (255f64 * 255. / mse).log10() } }
