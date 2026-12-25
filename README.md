**English** | [한국어](README.ko.md)

# Rusty Films

Short films made entirely with code. C++, Rust and Metal compute every frame and every sound.

No AI video models, no stock images, no audio files, no 3D model files. Geometry, materials, physics and sound are all written as code, in conversation with Claude (Opus 5.6).

![Snow-covered hangar, toy train, snow globe and golden snow from the Christmas film](docs/images/04-christmas-globe.jpg)

## Films

### 04 · Christmas Globe

A steel ball crashes into a snow-covered hangar. The snow clears to reveal a toy train, presents and a lit tree, then the camera pulls out through the glass of a snow globe.

30 s, vertical · path tracing, smoke simulation, synthesized bells · [`films/04-christmas-globe`](films/04-christmas-globe)

### 03 · Steel Ball

A photoreal chase through drums, brick, timber and glass, ending in a sunken steel hangar.

![Steel ball smashing through drums, bricks, timber and glass, then landing in a hangar](docs/images/03-steel-ball.jpg)

20 s, wide and vertical · rigid-body physics, hardware ray tracing, sound driven by recorded collisions · [`films/03-steel-ball`](films/03-steel-ball)

### 02 · Conductor

A field of small lines turns to follow a moving dot and spells out words.

![Lines forming the words RUST and C++ and a play button](docs/images/02-conductor.jpg)

12 s, wide · 2D motion graphics in Rust with a C++ synthesizer, 720 frames in about 4.5 s · [`films/02-conductor`](films/02-conductor)

### 01 · Shapes of Light

Dot, line, plane, solid, light. One ball becomes each of them.

![A white ball becoming a line and a cube in colored rooms, then all five side by side](docs/images/01-shapes-of-light.jpg)

21.5 s, wide and vertical · signed distance fields and path tracing in about 430 lines · [`films/01-shapes-of-light`](films/01-shapes-of-light)

## How it works

- **A film is a function of time.** The code answers "what is where at second t" and pipes frames to ffmpeg. The same code gives the same film, so one detail can change while the rest stays as it was.
- **Sound comes from the same timeline.** In film 03, most impact sounds are placed by the time and force of a simulated collision.
- **Iterate cheaply, render once.** Stills take seconds and a low-resolution preview takes a minute or two. The full render runs only at the end.

## Run it

You need macOS on Apple silicon, the Xcode command line tools and ffmpeg. Films 02 to 04 also need Rust, and films 03 and 04 need Open Image Denoise.

```bash
brew install ffmpeg rust open-image-denoise
```

```bash
cd films/04-christmas-globe && ./render.sh preview
```

| Command | Result |
|---|---|
| `./render.sh still 12.9,18.7` | Full-quality stills at those seconds |
| `./render.sh preview` | Low-resolution film with sound |
| `./render.sh part 26.0 30.0` | Full-quality section, no sound |
| `./render.sh final` | Final film, about 20 to 40 minutes on an M5 Pro |

`render.sh` is for films 03 and 04, and results go to `out/`. Film 01 uses `./build.sh`, and film 02 uses `cargo run --release -- render`.

## Repository

| Path | Contents |
|---|---|
| [`films/`](films) | Source code, one folder per film |
| [`engine/`](engine) | **Rust++ Engine for Claude**: a shared renderer for new films, plus a tool that turns real-time web content into film renders |
| [`experiments/`](experiments/style-tests) | Yarn, sand and ink tests |
| [`tools/`](tools) | A script that checks finished videos |
| [`docs/`](docs) | Production notes, style ideas and an [engine report](docs/engine-report.ko.md), in Korean |

Rendered videos are not stored here.

## What's next

More styles: papercraft, clay animation, ink painting, miniature worlds, endless loops. Moving the renderer to NVIDIA GPUs on Windows is also on the list.

## Credits

[rapier](https://github.com/dimforge/rapier) for physics, [Open Image Denoise](https://github.com/RenderKit/oidn) for denoising, [fframes](https://github.com/dmtrKovalenko/fframes) for film 02, and ffmpeg for encoding. DM Sans is included under the [SIL Open Font License](films/02-conductor/DMSans-OFL.txt). The melody in film 04 is "Jingle Bells" (1857), which is in the public domain.

## License

[MIT](LICENSE). DM Sans keeps its own [SIL Open Font License](films/02-conductor/DMSans-OFL.txt).
