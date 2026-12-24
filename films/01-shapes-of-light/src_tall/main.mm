// C++ 렌더러: 타임라인 계산 -> Metal 패스 트레이싱 -> ffmpeg 파이프
#import <Metal/Metal.h>
#import <CoreText/CoreText.h>
#include "audio.hpp"
#include <chrono>
#include <string>
#include <fstream>
#include <sstream>
static std::string slurp(const std::string& p) { std::ifstream f(p); std::stringstream s; s << f.rdbuf(); return s.str(); }
static CTLineRef makeLine(NSString* str, NSString* font, CGFloat size) {
  CTFontRef f = CTFontCreateWithName((__bridge CFStringRef)font, size, nullptr);
  auto* a = [[NSAttributedString alloc] initWithString:str attributes:@{(id)kCTFontAttributeName: (__bridge id)f, (id)kCTForegroundColorAttributeName: (__bridge id)CGColorGetConstantColor(kCGColorWhite)}];
  CFRelease(f); return CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)a);
}
static CGContextRef gray(std::vector<uint8_t>& px, int w, int h) {
  px.assign(size_t(w) * h, 0); auto cs = CGColorSpaceCreateDeviceGray(); auto c = CGBitmapContextCreate(px.data(), w, h, 8, w, cs, kCGImageAlphaNone); CGColorSpaceRelease(cs); return c;
}
static void edt1(const float* f, float* d, int n, int st) { // Felzenszwalb 거리변환
  std::vector<int> v(n); std::vector<float> z(n + 1), g(n); for (int i = 0; i < n; i++) g[i] = f[i * st];
  int k = 0; v[0] = 0; z[0] = -1e20f; z[1] = 1e20f;
  for (int q = 1; q < n; q++) { float s; while (true) { int r = v[k]; s = ((g[q] + float(q)*q) - (g[r] + float(r)*r)) / (2.f*q - 2.f*r); if (s > z[k] || k == 0) break; k--; } if (s > z[k]) k++; v[k] = q; z[k] = s; z[k+1] = 1e20f; }
  k = 0; for (int q = 0; q < n; q++) { while (z[k+1] < q) k++; float e = float(q - v[k]); d[q * st] = e*e + g[v[k]]; }
}
static std::vector<float> glyphSDF(NSString* ch, int m) { const int SS = 3, n = m * SS; // 글꼴 윤곽 -> 부호 거리장 (월드 단위, 한 변 5.4)
  std::vector<uint8_t> px; auto c = gray(px, n, n); CGFloat u = n / 5.4, size = 4.35 * u; CTLineRef l; CGRect b;
  while (true) { l = makeLine(ch, @"AppleSDGothicNeo-Heavy", size); b = CTLineGetImageBounds(l, c); if (b.size.width <= 4.9 * u) break; size *= .98; CFRelease(l); }
  CGContextSetTextPosition(c, (n - b.size.width) / 2 - b.origin.x, .4 * u - b.origin.y); CTLineDraw(l, c); CFRelease(l); CGContextRelease(c);
  auto run = [&](bool inv) { std::vector<float> f(n * n); for (int i = 0; i < n*n; i++) f[i] = ((px[i] > 127) != inv) ? 0 : 1e12f;
    for (int x = 0; x < n; x++) edt1(&f[x], &f[x], n, n); for (int y = 0; y < n; y++) edt1(&f[y*n], &f[y*n], n, 1); return f; };
  auto a = run(false), b2 = run(true); for (int i = 0; i < n*n; i++) a[i] = float((std::sqrt(a[i]) - std::sqrt(b2[i])) / u);
  std::vector<float> o(m * m); for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) o[y / SS * m + x / SS] += a[y * n + x] / (SS * SS); return o;
}
int main(int argc, char** argv) { @autoreleasepool {
  int W = 1080, H = 1920, fps = 30, subs = 32, spp = 4; float t0 = 0, t1 = tl::kDur; std::string out = "out/film_tall.mp4", still, dir = "src_tall/";
  for (int i = 1; i + 1 < argc; i += 2) { std::string k = argv[i], v = argv[i+1];
    if (k == "-w") { W = stoi(v); H = W * 16 / 9; } else if (k == "-fps") fps = stoi(v); else if (k == "-subs") subs = stoi(v); else if (k == "-spp") spp = stoi(v);
    else if (k == "-from") t0 = stof(v); else if (k == "-to") t1 = stof(v); else if (k == "-o") out = v; else if (k == "-still") still = v; }
  if (still.empty()) soundtrack("out/audio_tall.raw");
  id<MTLDevice> dev = MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q = [dev newCommandQueue]; NSError* err = nil;
  std::string src = "#include <metal_stdlib>\n" + slurp(dir + "shared.h") + slurp(dir + "scene.metal");
  id<MTLLibrary> lib = [dev newLibraryWithSource:@(src.c_str()) options:nil error:&err]; if (!lib) { NSLog(@"%@", err); return 1; }
  auto pipe = [&](NSString* n) { id<MTLComputePipelineState> p = [dev newComputePipelineStateWithFunction:[lib newFunctionWithName:n] error:&err]; if (!p) NSLog(@"%@", err); return p; };
  id<MTLComputePipelineState> trace = pipe(@"trace"), post = pipe(@"post");
  // 글자 거리장 5장
  const int GN = 768; auto* gd = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatR32Float width:GN height:GN mipmapped:NO];
  gd.textureType = MTLTextureType2DArray; gd.arrayLength = 5; id<MTLTexture> glyphs = [dev newTextureWithDescriptor:gd];
  NSArray* chars = @[@"점", @"선", @"면", @"입체", @"빛"];
  dispatch_apply(5, DISPATCH_APPLY_AUTO, ^(size_t gi) { auto d = glyphSDF(chars[gi], GN); [glyphs replaceRegion:MTLRegionMake2D(0, 0, GN, GN) mipmapLevel:0 slice:gi withBytes:d.data() bytesPerRow:GN * 4 bytesPerImage:0]; });
  // 마지막 자막
  std::vector<uint8_t> tp; auto tc = gray(tp, W, H); CGFloat k = W / 1080.0;
  auto draw = [&](NSString* s, NSString* f, CGFloat sz, CGFloat y) { CGContextSetTextPosition(tc, 0, 0); auto l = makeLine(s, f, sz * k); auto b = CTLineGetImageBounds(l, tc); CGContextSetTextPosition(tc, (W - b.size.width) / 2 - b.origin.x, H - y * k); CTLineDraw(l, tc); CFRelease(l); };
  draw([NSString stringWithFormat:@"이미지 0장, 음원 0개, 코드 %d줄", SRC_LINES], @"AppleSDGothicNeo-Bold", 58, 268);
  auto* xd = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatR8Unorm width:W height:H mipmapped:NO]; id<MTLTexture> text = [dev newTextureWithDescriptor:xd];
  [text replaceRegion:MTLRegionMake2D(0, 0, W, H) mipmapLevel:0 withBytes:tp.data() bytesPerRow:W]; CGContextRelease(tc);
  auto* ad = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA32Float width:W height:H mipmapped:YES]; ad.usage = MTLTextureUsageShaderRead | MTLTextureUsageShaderWrite; ad.storageMode = MTLStorageModePrivate;
  id<MTLTexture> acc = [dev newTextureWithDescriptor:ad]; id<MTLBuffer> frame = [dev newBufferWithLength:size_t(W) * H * 4 options:MTLResourceStorageModeShared];
  std::string size = std::to_string(W) + "x" + std::to_string(H), cmd = "ffmpeg -y -loglevel error -f rawvideo -pix_fmt bgra -s " + size + " -r " + std::to_string(fps) + " -i - ";
  if (still.empty()) cmd += "-ss " + std::to_string(t0) + " -f s16le -ar 48000 -ac 2 -i out/audio_tall.raw -shortest -af loudnorm=I=-15:TP=-1.5 -ar 48000 -c:a aac -b:a 256k "
    "-vf scale=out_color_matrix=bt709:out_range=tv,format=yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -preset slow -crf 17 -movflags +faststart '" + out + "'";
  else cmd += "-frames:v 1 '" + still + "'";
  FILE* ff = popen(cmd.c_str(), "w"); int n0 = int(t0 * fps), n1 = still.empty() ? int(std::lround(t1 * fps)) : n0 + 1; auto start = std::chrono::steady_clock::now();
  for (int n = n0; n < n1; n++) @autoreleasepool {
    id<MTLCommandBuffer> last = nil; FrameInfo fi{{uint(W), uint(H), 0, uint(spp)}, {float(subs * spp), tl::ss(tl::kText - .05f, tl::kText + .35f, float(n) / fps), float(n), 0}};
    for (int s = 0; s < subs; s++) { // 셔터 180도: 프레임 간격의 절반을 subs번 나눠 노출 -> 진짜 모션블러
      Sub sub = tl::eval((n + .5f * (s + .5f) / subs) / fps); fi.dim.z = s;
      id<MTLCommandBuffer> cb = [q commandBuffer]; id<MTLComputeCommandEncoder> e = [cb computeCommandEncoder]; [e setComputePipelineState:trace];
      [e setBytes:&sub length:sizeof sub atIndex:0]; [e setBytes:&fi length:sizeof fi atIndex:1]; [e setTexture:glyphs atIndex:0]; [e setTexture:acc atIndex:1];
      [e dispatchThreads:MTLSizeMake(W, H, 1) threadsPerThreadgroup:MTLSizeMake(8, 8, 1)]; [e endEncoding]; [cb commit];
    }
    last = [q commandBuffer]; id<MTLBlitCommandEncoder> bl = [last blitCommandEncoder]; [bl generateMipmapsForTexture:acc]; [bl endEncoding];
    id<MTLComputeCommandEncoder> e = [last computeCommandEncoder]; [e setComputePipelineState:post]; [e setBytes:&fi length:sizeof fi atIndex:1]; [e setBuffer:frame offset:0 atIndex:2]; [e setTexture:acc atIndex:0]; [e setTexture:text atIndex:1];
    [e dispatchThreads:MTLSizeMake(W, H, 1) threadsPerThreadgroup:MTLSizeMake(8, 8, 1)]; [e endEncoding]; [last commit]; [last waitUntilCompleted];
    if (last.error) { NSLog(@"%@", last.error); return 1; }
    fwrite(frame.contents, 1, size_t(W) * H * 4, ff);
    if (n % 60 == 0 || n == n1 - 1) { double s = std::chrono::duration<double>(std::chrono::steady_clock::now() - start).count(); fprintf(stderr, "frame %d/%d  %.1fs  %.3fs/frame\n", n + 1, n1, s, s / (n - n0 + 1)); }
  }
  return pclose(ff);
}}
