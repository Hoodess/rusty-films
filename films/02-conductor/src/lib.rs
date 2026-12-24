//! Rust가 지휘하고 C++가 그린다.
//! 바늘 수천 개의 각도·길이·색은 Rust가 계산하고, 픽셀은 C++ 라이브러리 Skia가 GPU에서 칠한다.
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};
use std::f32::consts::{PI, TAU};

include_media_dir!(pub struct RustSkiaMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
pub const SECONDS: f32 = 12.0;
/// 바늘이 RUST, C++, 재생 버튼으로 정렬되는 순간 (120BPM 박 위)
pub const CUES: [f32; 3] = [2.0, 5.0, 8.0];
const RELEASE: [f32; 3] = [4.3, 7.3, 99.0];
const PITCH: f32 = 24.0;
const FONT: &str = "Apple SD Gothic Neo";
const BG: [f32; 3] = [221., 228., 234.];
const REST: [f32; 3] = [143., 160., 176.];
const RUST: [f32; 3] = [196., 62., 16.];
const CPP: [f32; 3] = [12., 82., 158.];

type P = (f32, f32);
#[derive(Debug, Clone, Copy)]
struct Goal { dist: f32, angle: f32, color: [f32; 3] }
#[derive(Debug)]
struct Needle { x: f32, y: f32, goals: [Option<Goal>; 3] }
#[derive(Debug)]
pub struct RustSkiaVideo { needles: Vec<Needle>, measured: Option<String> }

fn smooth(a: f32, b: f32, x: f32) -> f32 { let k = ((x - a) / (b - a)).clamp(0., 1.); k * k * k * (k * (k * 6. - 15.) + 10.) }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn blend(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| mix(a[i], b[i], k)) }
fn spring(t: f32) -> f32 { if t <= 0. { 0. } else { 1. - (-7. * t).exp() * (11. * t).cos() } }

/// 글자를 획(선분)으로 정의한다. 바늘은 획을 따라 눕는다.
fn strokes(ch: char) -> Vec<Vec<P>> {
    let arc = |c: P, r: P, a: f32, b: f32| -> Vec<P> {
        (0..=24).map(|i| { let t = mix(a, b, i as f32 / 24.).to_radians(); (c.0 + r.0 * t.cos(), c.1 + r.1 * t.sin()) }).collect()
    };
    match ch {
        'R' => { let mut bowl = vec![(0., 0.), (0.55, 0.)]; bowl.extend(arc((0.55, 0.27), (0.42, 0.27), -90., 90.)); bowl.push((0., 0.54));
            vec![vec![(0., 1.), (0., 0.)], bowl, vec![(0.52, 0.54), (1., 1.)]] }
        'U' => { let mut u = vec![(0., 0.), (0., 0.62)]; u.extend(arc((0.5, 0.62), (0.5, 0.38), 180., 0.)); u.push((1., 0.)); vec![u] }
        'S' => { let mut s = arc((0.5, 0.25), (0.46, 0.25), -28., -270.); s.extend(arc((0.5, 0.75), (0.5, 0.25), -90., 152.)); vec![s] }
        'T' => vec![vec![(0., 0.), (1., 0.)], vec![(0.5, 0.), (0.5, 1.)]],
        'C' => vec![arc((0.55, 0.5), (0.55, 0.5), -48., -312.)],
        _ => vec![vec![(0., 0.5), (1., 0.5)], vec![(0.5, 0.), (0.5, 1.)]],
    }
}
/// 가장 가까운 획까지의 거리와 그 방향
fn nearest(p: P, lines: &[Vec<P>]) -> (f32, f32) {
    lines.iter().flat_map(|l| l.windows(2)).map(|s| {
        let (a, b) = (s[0], s[1]); let d = (b.0 - a.0, b.1 - a.1);
        let k = (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(1e-6)).clamp(0., 1.);
        ((p.0 - a.0 - k * d.0).hypot(p.1 - a.1 - k * d.1), d.1.atan2(d.0))
    }).fold((f32::MAX, 0.), |m, v| if v.0 < m.0 { v } else { m })
}
/// 지휘봉의 궤적. 시간만의 함수라서 과거 위치도 바로 구할 수 있다.
fn baton(t: f32) -> P {
    let hold = smooth(7.2, 8.0, t); // 마지막에는 재생 버튼 가운데로 들어간다
    let (x, y) = (960. + 660. * (t * PI * 0.5 - 0.9).sin(), 440. + 270. * (t * PI).sin() * (0.7 + 0.3 * (t * 0.7).cos()));
    (mix(x, 925., hold), mix(y, 440., hold))
}

impl RustSkiaVideo {
    pub fn new(measured: Option<String>) -> Self {
        let layout = |text: &[(char, P, P)]| -> Vec<Vec<P>> {
            text.iter().flat_map(|&(c, o, s)| strokes(c).into_iter().map(move |l| l.into_iter().map(|p| (o.0 + p.0 * s.0, o.1 + p.1 * s.1)).collect())).collect()
        };
        let rust = layout(&[('R', (290., 230.), (270., 420.)), ('U', (650., 230.), (270., 420.)), ('S', (1010., 230.), (270., 420.)), ('T', (1360., 230.), (290., 420.))]);
        let cpp = layout(&[('C', (390., 210.), (400., 460.)), ('+', (890., 320.), (240., 240.)), ('+', (1270., 320.), (240., 240.))]);
        let goal = |d: f32, angle, half: f32, color| (d < half).then_some(Goal { dist: d / half, angle, color });
        let mut needles = vec![];
        for j in 0..45 { for i in 0..80 {
            let p = ((i as f32 + 0.5) * PITCH, (j as f32 + 0.5) * PITCH);
            let (r, ra) = nearest(p, &rust); let (c, ca) = nearest(p, &cpp);
            // 재생 버튼: 세 변의 안쪽이면 채운다
            let (x, y) = (p.0 - 755., p.1 - 440.); let edge = (-x).max((x * 0.5 + y.abs() * 0.866) - 255.);
            let play = (edge < 0.).then(|| Goal { dist: 0., angle: 0., color: blend(RUST, CPP, smooth(20., 430., x)) });
            needles.push(Needle { x: p.0, y: p.1, goals: [goal(r, ra, 46., RUST), goal(c, ca, 50., CPP), play] });
        } }
        Self { needles, measured }
    }

    fn draw(&self, n: &Needle, t: f32) -> Option<Svgr<'static>> {
        // 자막 자리의 바늘은 비켜난다
        let oval = ((n.x - 960.) / 400.).hypot((n.y - 905.) / 105.);
        let shown = [(1.85, 4.45), (4.85, 7.45), (7.85, 99.)].iter().map(|&(a, b)| smooth(a - 0.15, a + 0.2, t) * (1. - smooth(b, b + 0.35, t))).fold(0., f32::max);
        let clear = shown * smooth(1.45, 0.95, oval);
        let b = baton(t); let far = (n.x - b.0).hypot(n.y - b.1);
        let b = baton(t - far * 0.00045); // 멀수록 늦게 따라온다
        let mut angle = (n.y - b.1).atan2(n.x - b.0);
        let near = (-far / 330.).exp();
        let (mut len, mut width, mut color) = (mix(8.5, 13.5, near), mix(2.8, 5.6, near), blend(REST, RUST, near * 0.9));
        for (k, goal) in n.goals.iter().enumerate() {
            let c = baton(CUES[k] - 0.35); let wave = (n.x - c.0).hypot(n.y - c.1) * 0.00032; // 지휘봉에서 퍼지는 파면
            let on = spring(t - CUES[k] + 0.35 - wave) * (1. - smooth(RELEASE[k] + wave, RELEASE[k] + wave + 0.45, t));
            let on1 = on.clamp(0., 1.);
            match goal {
                Some(g) => {
                    let mut d = (g.angle - angle) % PI; if d > PI / 2. { d -= PI } if d < -PI / 2. { d += PI }
                    let ripple = 0.16 * (t * TAU * 0.5 - n.x * 0.006 + n.y * 0.004).sin() * on1;
                    angle += d * on + ripple;
                    len = mix(len, 14.5, on); width = mix(width, 9.5 - 2.5 * g.dist, on); color = blend(color, g.color, on1);
                }
                None => { len = mix(len, 5.0, on1); width = mix(width, 2.4, on1); color = blend(color, REST, on1); }
            }
        }
        // 재생이 시작되면 박마다 파동이 퍼져 나간다
        if t > CUES[2] && n.goals[2].is_none() {
            let r = (n.x - 925.).hypot(n.y - 440.);
            for beat in 0..8 {
                let u = t - CUES[2] - beat as f32 * 0.5; if u < 0. { break; }
                let ring = (-((r - 150. - u * 760.) / 62.).powi(2)).exp() * (-u * 0.75).exp() * smooth(140., 260., r);
                let mut d = ((n.y - 440.).atan2(n.x - 925.) - angle) % PI; if d > PI / 2. { d -= PI } if d < -PI / 2. { d += PI }
                angle += d * ring.min(1.); len += 9. * ring; width += 4.5 * ring;
                color = blend(color, blend(RUST, CPP, smooth(300., 1600., n.x)), ring.min(1.));
            }
        }
        len *= 1. - clear; if len < 0.4 { return None; }
        let (dx, dy) = (angle.cos() * len, angle.sin() * len); let c = Color::rgb(color[0] as u8, color[1] as u8, color[2] as u8);
        Some(fframes::svgr!(<line x1={n.x - dx} y1={n.y - dy} x2={n.x + dx} y2={n.y + dy} stroke={c} stroke-width={width.max(0.5)} stroke-linecap="round" />))
    }

    fn caption(t: f32, from: f32, to: f32, y: f32, size: f32, text: &str) -> Svgr<'static> {
        if t < from || t > to + 0.3 { return Svgr::empty(); }
        let up = spring((t - from) * 1.1); let out = smooth(to, to + 0.25, t);
        fframes::svgr!(<text x="960" y={y + 44. * (1. - up) - 24. * out} opacity={(smooth(from, from + 0.22, t) * (1. - out)).clamp(0., 1.)}
            font-family={FONT} font-size={size} font-weight="800" fill="#16222e" text-anchor="middle">{text.to_string()}</text>)
    }
}

impl Video for RustSkiaVideo {
    const FPS: usize = 60;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::rgb(BG[0] as u8, BG[1] as u8, BG[2] as u8);
    fn duration(&self) -> Duration<'_> { Duration::Seconds(SECONDS) }
    fn audio(&self) -> AudioMap<'_> { AudioMap::from([AudioTrack::new("score.wav", Second(0.)..Eof)]) }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let needles: Vec<Svgr> = self.needles.iter().filter_map(|n| self.draw(n, t)).collect();
        let (bx, by) = baton(t); let gone = 1. - smooth(7.75, 8.0, t);
        let trail: Vec<Svgr> = (1..22).map(|i| { let (a, b) = (baton(t - i as f32 * 0.012), baton(t - (i - 1) as f32 * 0.012)); let k = 1. - i as f32 / 22.;
            fframes::svgr!(<line x1={a.0} y1={a.1} x2={b.0} y2={b.1} stroke="#c43e10" stroke-width={30. * k * gone + 0.5} stroke-linecap="round" opacity={k * k * 0.55 * gone} />) }).collect();
        let last = self.measured.as_deref().unwrap_or("");
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" width={WIDTH} height={HEIGHT}>
                <rect width="1920" height="1080" fill="#dde4ea" />
                {needles}
                {trail}
                <circle cx={bx} cy={by} r={(24. * gone * (1. + 0.12 * (t * TAU * 2.).cos())).max(0.5)} fill="#c43e10" opacity={gone} />
                {Self::caption(t, 1.9, 4.45, 935., 88., "Rust가 지휘하고")}
                {Self::caption(t, 4.9, 7.45, 935., 88., "C++가 그리면")}
                {Self::caption(t, 7.9, 99., if last.is_empty() { 935. } else { 905. }, 88., "영상이 된다")}
                {Self::caption(t, 9.5, 99., 978., 46., last)}
            </svg>
        )
    }
}
