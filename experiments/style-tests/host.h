#import <Metal/Metal.h>
#import <Foundation/Foundation.h>
#import <ImageIO/ImageIO.h>
#import <CoreGraphics/CoreGraphics.h>
#include <OpenImageDenoise/oidn.h>
#include <simd/simd.h>
#include <vector>
#include <random>
#include <cmath>
#include <cstdio>
#include <chrono>
typedef simd_float3 V3; typedef simd_float4 V4;
static double now(){return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count();}
struct Host { id<MTLDevice> d; id<MTLCommandQueue> q; id<MTLLibrary> lib;
  Host(const char* f){ d=MTLCreateSystemDefaultDevice(); q=[d newCommandQueue]; NSError*e=nil; NSString*s=[[NSString stringWithContentsOfFile:@"common.metal" encoding:4 error:&e] stringByAppendingString:[NSString stringWithContentsOfFile:@(f) encoding:4 error:&e]]; MTLCompileOptions*o=[MTLCompileOptions new]; o.languageVersion=MTLLanguageVersion3_1; lib=[d newLibraryWithSource:s options:o error:&e]; if(!lib){NSLog(@"%@",e);exit(1);} }
  id<MTLComputePipelineState> pipe(NSString*n){ NSError*e=nil; id p=[d newComputePipelineStateWithFunction:[lib newFunctionWithName:n] error:&e]; if(!p){NSLog(@"%@ %@",n,e);exit(1);} return p; }
  id<MTLBuffer> buf(size_t n){return [d newBufferWithLength:n options:MTLResourceStorageModeShared];}
  id<MTLAccelerationStructure> accel(MTLAccelerationStructureGeometryDescriptor*g){ auto*a=[MTLPrimitiveAccelerationStructureDescriptor descriptor]; a.geometryDescriptors=@[g]; auto z=[d accelerationStructureSizesWithDescriptor:a]; id<MTLAccelerationStructure> as=[d newAccelerationStructureWithSize:z.accelerationStructureSize]; id<MTLBuffer> sc=[d newBufferWithLength:z.buildScratchBufferSize options:MTLResourceStorageModePrivate]; auto cb=[q commandBuffer]; auto e=[cb accelerationStructureCommandEncoder]; [e buildAccelerationStructure:as descriptor:a scratchBuffer:sc scratchBufferOffset:0]; [e endEncoding]; [cb commit]; [cb waitUntilCompleted]; if(cb.error){NSLog(@"accel %@",cb.error);exit(1);} printf("accel %.0f MB\n",z.accelerationStructureSize/1e6); return as; }
};
static void denoise(int w,int h,id<MTLBuffer> c,id<MTLBuffer> a,id<MTLBuffer> n){ OIDNDevice o=oidnNewDevice(OIDN_DEVICE_TYPE_CPU); oidnCommitDevice(o); OIDNFilter f=oidnNewFilter(o,"RT"); auto I=[&](const char*k,id<MTLBuffer> b){oidnSetSharedFilterImage(f,k,b.contents,OIDN_FORMAT_FLOAT3,w,h,0,16,0);}; I("color",c);I("albedo",a);I("normal",n);I("output",c); oidnSetFilterBool(f,"hdr",true); oidnCommitFilter(f); oidnExecuteFilter(f); const char*m; if(oidnGetDeviceError(o,&m)){printf("oidn %s\n",m);exit(1);} }
static void png(const char*path,int w,int h,void*rgba){ CGColorSpaceRef cs=CGColorSpaceCreateWithName(kCGColorSpaceSRGB); CGContextRef c=CGBitmapContextCreate(rgba,w,h,8,w*4,cs,kCGImageAlphaNoneSkipLast); CGImageRef i=CGBitmapContextCreateImage(c); CGImageDestinationRef d=CGImageDestinationCreateWithURL((__bridge CFURLRef)[NSURL fileURLWithPath:@(path)],CFSTR("public.png"),1,0); CGImageDestinationAddImage(d,i,0); if(!CGImageDestinationFinalize(d)){printf("png fail\n");exit(1);} }
