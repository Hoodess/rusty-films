#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"), not(target_feature = "crt-static"),
))]
use fframes_dylib as _;
use fframes::{EncoderOptions, RenderOptions, StaticMediaProvider, cli};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig,
    metal::SkiaMetalCtx,
};
use rust_skia::{CUES, HEIGHT, RustSkiaMedia, RustSkiaVideo, SECONDS, WIDTH};
use fframes::cli::clap; // the derive below expands to `clap::...`
use std::process::ExitCode;

/// Flags of this video next to the standard ones of `fframes::cli` (render, frame, strip,
/// inspect, audio, ...). Run `cargo run --release -- --help`.
#[derive(Debug, clap::Args)]
struct VideoArgs {
    /// 마지막에 보여 줄 실측 문구
    #[arg(long, global = true)]
    measured: Option<String>,
}

unsafe extern "C" {
    /// native/synth.cpp (C++)
    fn synth_render(out: *mut i16, frames: i32, cues: *const f32, ncues: i32) -> i32;
}

/// C++ 신디사이저로 음악을 계산해 WAV로 저장한다.
fn write_score(path: &std::path::Path) -> std::io::Result<()> {
    let frames = (SECONDS * 48000.) as usize;
    let mut pcm = vec![0i16; frames * 2];
    // SAFETY: C++는 정확히 frames * 2개의 i16을 쓰고, cues는 호출 동안 살아 있다.
    unsafe { synth_render(pcm.as_mut_ptr(), frames as i32, CUES.as_ptr(), CUES.len() as i32) };
    let bytes = (pcm.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF"); wav.extend((36 + bytes).to_le_bytes()); wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes()); wav.extend(1u16.to_le_bytes()); wav.extend(2u16.to_le_bytes());
    wav.extend(48000u32.to_le_bytes()); wav.extend(192000u32.to_le_bytes()); wav.extend(4u16.to_le_bytes()); wav.extend(16u16.to_le_bytes());
    wav.extend(b"data"); wav.extend(bytes.to_le_bytes());
    pcm.iter().for_each(|s| wav.extend(s.to_le_bytes()));
    std::fs::write(path, wav)
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let media = RustSkiaMedia::prepare().expect("media");
    let dir = std::path::Path::new("target/score");
    std::fs::create_dir_all(dir).expect("score dir");
    write_score(&dir.join("score.wav")).expect("score");
    let score = fframes::MediaDirectory::read_folder(dir).expect("score folder");
    let score = score.process_media_source().expect("score audio");
    let media = fframes::CombinedMediaProvider::from([&media as &dyn fframes::MediaProvider, &score]);
    let video = RustSkiaVideo::new(args.app.measured.clone());
    let gpu = SkiaMetalCtx::new(WIDTH, HEIGHT).expect("GPU context");

    cli::new(
        &video,
        RenderOptions {
            media: Some(&media),
            load_system_fonts: true, // 한글 자막용
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "20"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    // Frame previews (frame, strip, onion) render with the same Skia backend.
    .backend(
        SkiaFFramesRenderer::new_metal(
            &gpu,
            SkiaPipelineConfig {
                concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
                ..Default::default()
            },
        )
        .expect("skia renderer"),
    )
    // `preview` opens the real-time GPU player.
    .preview(fframes_native_player::cli_preview)
    .run()
}
