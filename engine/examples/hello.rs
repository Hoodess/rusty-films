//! 가장 작은 예제: 바닥과 공 하나. 새 영상은 여기서 시작한다
use rustpp::{*, video::save_png};
const SHADER: &str = r#"
static float3 sky(NZ nz, float3 d, constant FrameU& f, bool primary) { return mix(float3(.9,.7,.55), float3(.25,.4,.7), smoothstep(0.f, .6f, d.y)); }
static Surf material(NZ nz, Hit h, constant FrameU& f) { if (h.mat == 0) return surf(h, float3(.45,.42,.38) * (.7 + .5 * fbm(nz, h.p * 6, 4)), .6); return surf(h, float3(.75,.12,.05), .2); }
"#;
fn main() {
    let mut r = Renderer::new(960, 540); let floor = r.mesh(&Mesh::bevel_box(Vec3::new(20., 0.5, 20.), 0.01, 1, 0., 0.)); let ball = r.mesh(&Mesh::sphere(5, |_| 1., true)); r.commit(SHADER, 2, 0, 32);
    let view = View { pos: Vec3::new(0., 1.6, 5.), at: Vec3::new(0., 0.8, 0.), fov: 35., roll: 0., lens: 0.03, focus: 5., expo: 0.8 };
    let shot = Shot::new(view, vec![place(floor, 0, Vec3::new(0., -0.5, 0.), Quat::IDENTITY, Vec3::ONE), place(ball, 1, Vec3::Y, Quat::IDENTITY, Vec3::ONE)]);
    std::fs::create_dir_all("out").unwrap(); let (img, st) = r.still(0, &shot, Quality::FINAL); save_png("out/hello.png", 960, 540, &img).unwrap(); println!("out/hello.png  GPU {:.2}초", st.gpu);
}
