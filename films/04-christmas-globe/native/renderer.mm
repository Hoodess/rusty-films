// C++ 렌더러: Metal 하드웨어 레이트레이싱 + OIDN 노이즈 제거. Rust가 extern "C"로 호출한다.
#import <Metal/Metal.h>
#import <CoreText/CoreText.h>
#include <OpenImageDenoise/oidn.h>
#include <vector>
#include <string>
#include "shared.h"
struct Slot { id<MTLBuffer> c, a, n, dn, out; id<MTLTexture> tex; OIDNFilter filter; Cam cam; FrameU f; };
struct RT {
  int w, h; id<MTLDevice> dev; id<MTLCommandQueue> q; id<MTLComputePipelineState> trace, load, post; std::vector<Slot> slots; OIDNDevice oidn;
  std::vector<float> verts; std::vector<uint32_t> idx; struct M { uint32_t v, i, nv, ni; }; std::vector<M> meshes; id<MTLBuffer> vb, ib, mb; NSMutableArray* blas;
  std::vector<id<MTLAccelerationStructure>> tlas; std::vector<id<MTLBuffer>> desc, insts; id<MTLBuffer> scratch; id<MTLTexture> vol; int maxInst, vx, vy, vz;
};
#define CHECK(x) if (err) { NSLog(@"%s: %@", x, err); return 0; }
extern "C" void* rt_new(int w, int h, int slots, const char* src) { @autoreleasepool {
  RT* r = new RT; r->w = w; r->h = h; r->dev = MTLCreateSystemDefaultDevice(); r->q = [r->dev newCommandQueue]; NSError* err = nil; MTLCompileOptions* o = [MTLCompileOptions new]; o.languageVersion = MTLLanguageVersion3_1;
  id<MTLLibrary> lib = [r->dev newLibraryWithSource:@(src) options:o error:&err]; if (!lib) { NSLog(@"%@", err); return 0; }
  auto pipe = [&](NSString* n) { err = nil; id<MTLComputePipelineState> p = [r->dev newComputePipelineStateWithFunction:[lib newFunctionWithName:n] error:&err]; if (!p) NSLog(@"%@", err); return p; };
  r->trace = pipe(@"trace"); r->load = pipe(@"load"); r->post = pipe(@"post"); if (!r->trace || !r->load || !r->post) return 0; r->blas = [NSMutableArray new];
  r->oidn = oidnNewDevice(OIDN_DEVICE_TYPE_CPU); oidnCommitDevice(r->oidn);
  for (int s = 0; s < slots; s++) { Slot S; size_t n = size_t(w) * h * 16; auto B = [&](size_t k) { return [r->dev newBufferWithLength:k options:MTLResourceStorageModeShared]; }; S.c = B(n); S.a = B(n); S.n = B(n); S.dn = B(n); S.out = B(n / 4);
    auto* d = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA16Float width:w height:h mipmapped:YES]; d.usage = MTLTextureUsageShaderRead | MTLTextureUsageShaderWrite; d.storageMode = MTLStorageModePrivate; S.tex = [r->dev newTextureWithDescriptor:d];
    S.filter = oidnNewFilter(r->oidn, "RT"); auto I = [&](const char* k, id<MTLBuffer> b) { oidnSetSharedFilterImage(S.filter, k, b.contents, OIDN_FORMAT_FLOAT3, w, h, 0, 16, 0); }; I("color", S.c); I("albedo", S.a); I("normal", S.n); I("output", S.dn); oidnSetFilterBool(S.filter, "hdr", true); oidnCommitFilter(S.filter); r->slots.push_back(S); }
  return r; } }
extern "C" int rt_mesh(void* p, const float* pos, const float* nrm, int nv, const uint32_t* ix, int ni) { RT* r = (RT*)p; r->meshes.push_back({uint32_t(r->verts.size() / 6), uint32_t(r->idx.size()), uint32_t(nv), uint32_t(ni)});
  for (int i = 0; i < nv; i++) { r->verts.insert(r->verts.end(), pos + i*3, pos + i*3 + 3); r->verts.insert(r->verts.end(), nrm + i*3, nrm + i*3 + 3); } r->idx.insert(r->idx.end(), ix, ix + ni); return int(r->meshes.size()) - 1; }
extern "C" int rt_commit(void* p, int maxInst, int subs, int vx, int vy, int vz) { @autoreleasepool { RT* r = (RT*)p; r->maxInst = maxInst; r->vx = vx; r->vy = vy; r->vz = vz; auto S = MTLResourceStorageModeShared;
  r->vb = [r->dev newBufferWithBytes:r->verts.data() length:r->verts.size() * 4 options:S]; r->ib = [r->dev newBufferWithBytes:r->idx.data() length:r->idx.size() * 4 options:S];
  std::vector<uint32_t> mr; for (auto& m : r->meshes) { mr.push_back(m.v); mr.push_back(m.i); } r->mb = [r->dev newBufferWithBytes:mr.data() length:mr.size() * 4 options:S];
  for (size_t at = 0; at < r->meshes.size();) @autoreleasepool { id<MTLCommandBuffer> cb = [r->q commandBuffer]; NSMutableArray* keep = [NSMutableArray new]; id<MTLAccelerationStructureCommandEncoder> e = [cb accelerationStructureCommandEncoder];
    for (int k = 0; k < 256 && at < r->meshes.size(); k++, at++) { auto& m = r->meshes[at]; auto* g = [MTLAccelerationStructureTriangleGeometryDescriptor descriptor]; g.vertexBuffer = r->vb; g.vertexBufferOffset = m.v * 24; g.vertexStride = 24; g.vertexFormat = MTLAttributeFormatFloat3; g.indexBuffer = r->ib; g.indexBufferOffset = m.i * 4; g.indexType = MTLIndexTypeUInt32; g.triangleCount = m.ni / 3; g.opaque = YES;
      auto* d = [MTLPrimitiveAccelerationStructureDescriptor descriptor]; d.geometryDescriptors = @[g]; auto z = [r->dev accelerationStructureSizesWithDescriptor:d]; id<MTLAccelerationStructure> as = [r->dev newAccelerationStructureWithSize:z.accelerationStructureSize]; id<MTLBuffer> sc = [r->dev newBufferWithLength:z.buildScratchBufferSize options:MTLResourceStorageModePrivate]; [keep addObject:sc];
      [e buildAccelerationStructure:as descriptor:d scratchBuffer:sc scratchBufferOffset:0]; [r->blas addObject:as]; } [e endEncoding]; [cb commit]; [cb waitUntilCompleted]; if (cb.error) { NSLog(@"blas %@", cb.error); return 0; } }
  auto* d = [MTLInstanceAccelerationStructureDescriptor descriptor]; d.instanceCount = maxInst; d.instancedAccelerationStructures = r->blas; auto z = [r->dev accelerationStructureSizesWithDescriptor:d];
  for (int s = 0; s < subs; s++) { r->tlas.push_back([r->dev newAccelerationStructureWithSize:z.accelerationStructureSize]); r->desc.push_back([r->dev newBufferWithLength:maxInst * sizeof(MTLAccelerationStructureInstanceDescriptor) options:S]); r->insts.push_back([r->dev newBufferWithLength:maxInst * sizeof(Inst) options:S]); }
  r->scratch = [r->dev newBufferWithLength:z.buildScratchBufferSize options:MTLResourceStorageModePrivate];
  auto* t = [MTLTextureDescriptor new]; t.textureType = MTLTextureType3D; t.pixelFormat = MTLPixelFormatR16Float; t.width = vx; t.height = vy; t.depth = vz; t.usage = MTLTextureUsageShaderRead; t.storageMode = MTLStorageModeShared; r->vol = [r->dev newTextureWithDescriptor:t]; return 1; } }
extern "C" void rt_volume(void* p, int x, int y, int z) { @autoreleasepool { RT* r = (RT*)p; r->vx = x; r->vy = y; r->vz = z; auto* t = [MTLTextureDescriptor new]; t.textureType = MTLTextureType3D; t.pixelFormat = MTLPixelFormatR16Float; t.width = x; t.height = y; t.depth = z; t.usage = MTLTextureUsageShaderRead; t.storageMode = MTLStorageModeShared; r->vol = [r->dev newTextureWithDescriptor:t]; } }
extern "C" int rt_trace(void* p, int slot, const FrameU* fu, const Cam* cams, const Inst* insts, int n, const uint16_t* vol) { @autoreleasepool { RT* r = (RT*)p; Slot& S = r->slots[slot]; S.f = *fu; S.cam = cams[fu->subs / 2]; if (n > r->maxInst) { NSLog(@"too many instances %d", n); return 0; }
  [r->vol replaceRegion:MTLRegionMake3D(0, 0, 0, r->vx, r->vy, r->vz) mipmapLevel:0 slice:0 withBytes:vol bytesPerRow:r->vx * 2 bytesPerImage:r->vx * r->vy * 2]; id<MTLCommandBuffer> cb = nil;
  for (uint s = 0; s < fu->subs; s++) { const Inst* in = insts + size_t(s) * n; memcpy(r->insts[s].contents, in, n * sizeof(Inst)); auto* de = (MTLAccelerationStructureInstanceDescriptor*)r->desc[s].contents;
    for (int i = 0; i < n; i++) { auto& I = in[i]; auto& D = de[i]; for (int c = 0; c < 4; c++) D.transformationMatrix.columns[c] = MTLPackedFloat3Make(I.r0[c], I.r1[c], I.r2[c]); D.options = MTLAccelerationStructureInstanceOptionDisableTriangleCulling | MTLAccelerationStructureInstanceOptionOpaque; D.mask = I.mat == 5 ? 2 : (I.mat == 8 || I.mat == 19 || I.mat == 22 || I.mat == 27 || I.mat == 29) ? 4 : 1; D.intersectionFunctionTableOffset = 0; D.accelerationStructureIndex = I.mesh; }
    auto* d = [MTLInstanceAccelerationStructureDescriptor descriptor]; d.instanceCount = n; d.instanceDescriptorBuffer = r->desc[s]; d.instancedAccelerationStructures = r->blas; cb = [r->q commandBuffer];
    id<MTLAccelerationStructureCommandEncoder> ae = [cb accelerationStructureCommandEncoder]; [ae buildAccelerationStructure:r->tlas[s] descriptor:d scratchBuffer:r->scratch scratchBufferOffset:0]; [ae endEncoding];
    FrameU f = *fu; f.sub = s; id<MTLComputeCommandEncoder> e = [cb computeCommandEncoder]; [e setComputePipelineState:r->trace]; [e setBytes:&f length:sizeof f atIndex:0]; [e setBytes:&cams[s] length:sizeof(Cam) atIndex:1]; [e setBuffer:r->insts[s] offset:0 atIndex:2]; [e setBuffer:r->mb offset:0 atIndex:3]; [e setBuffer:r->vb offset:0 atIndex:4]; [e setBuffer:r->ib offset:0 atIndex:5];
    [e setBuffer:S.c offset:0 atIndex:6]; [e setBuffer:S.a offset:0 atIndex:7]; [e setBuffer:S.n offset:0 atIndex:8]; [e setAccelerationStructure:r->tlas[s] atBufferIndex:9]; [e setTexture:r->vol atIndex:0]; for (id<MTLAccelerationStructure> b in r->blas) [e useResource:b usage:MTLResourceUsageRead];
    [e dispatchThreads:MTLSizeMake(r->w, r->h, 1) threadsPerThreadgroup:MTLSizeMake(8, 4, 1)]; [e endEncoding]; [cb commit]; }
  [cb waitUntilCompleted]; if (cb.error) { NSLog(@"trace %@", cb.error); return 0; } return 1; } }
extern "C" int rt_finish(void* p, int slot, uint8_t* out) { @autoreleasepool { RT* r = (RT*)p; Slot& S = r->slots[slot]; oidnExecuteFilter(S.filter); const char* msg; if (oidnGetDeviceError(r->oidn, &msg) != OIDN_ERROR_NONE) { NSLog(@"oidn %s", msg); return 0; }
  id<MTLCommandBuffer> cb = [r->q commandBuffer]; auto G = MTLSizeMake(r->w, r->h, 1), T = MTLSizeMake(8, 8, 1);
  id<MTLComputeCommandEncoder> e = [cb computeCommandEncoder]; [e setComputePipelineState:r->load]; [e setBytes:&S.f length:sizeof S.f atIndex:0]; [e setBuffer:S.dn offset:0 atIndex:1]; [e setTexture:S.tex atIndex:0]; [e dispatchThreads:G threadsPerThreadgroup:T]; [e endEncoding];
  id<MTLBlitCommandEncoder> b = [cb blitCommandEncoder]; [b generateMipmapsForTexture:S.tex]; [b endEncoding];
  e = [cb computeCommandEncoder]; [e setComputePipelineState:r->post]; [e setBytes:&S.f length:sizeof S.f atIndex:0]; [e setBytes:&S.cam length:sizeof S.cam atIndex:1]; [e setBuffer:S.out offset:0 atIndex:2]; [e setTexture:S.tex atIndex:0]; [e dispatchThreads:G threadsPerThreadgroup:T]; [e endEncoding]; [cb commit]; [cb waitUntilCompleted];
  memcpy(out, S.out.contents, size_t(r->w) * r->h * 4); return cb.error ? 0 : 1; } }
// 글자 윤곽을 흑백 그림으로 그린다(메리 크리스마스 글씨의 원본). 줄 너비에 맞춰 크기를 정한다
extern "C" void text_mask(const char* font, const char* str, int w, int h, uint8_t* out) { @autoreleasepool { memset(out, 0, size_t(w) * h); CGColorSpaceRef cs = CGColorSpaceCreateDeviceGray(); CGContextRef c = CGBitmapContextCreate(out, w, h, 8, w, cs, kCGImageAlphaNone);
  auto line = [&](double size) { CTFontRef f = CTFontCreateWithName((__bridge CFStringRef)@(font), size, 0); NSDictionary* a = @{(id)kCTFontAttributeName: (__bridge id)f, (id)kCTForegroundColorAttributeName: (__bridge id)CGColorGetConstantColor(kCGColorWhite)}; CTLineRef l = CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)[[NSAttributedString alloc] initWithString:@(str) attributes:a]); CFRelease(f); return l; };
  CTLineRef l = line(100); CGRect b = CTLineGetImageBounds(l, c); double k = std::min(w * .97 / b.size.width, h * .92 / b.size.height); CFRelease(l); l = line(100 * k); b = CTLineGetImageBounds(l, c);
  CGContextSetTextPosition(c, (w - b.size.width) / 2 - b.origin.x, (h - b.size.height) / 2 - b.origin.y); CTLineDraw(l, c); CFRelease(l); CGContextRelease(c); CGColorSpaceRelease(cs); } }
