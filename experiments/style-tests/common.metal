#include <metal_stdlib>
#include <metal_raytracing>
using namespace metal; using namespace raytracing;
struct R{uint s; float f(){ s=s*747796405u+2891336453u; uint w=((s>>((s>>28)+4))^s)*277803737u; w=(w>>22)^w; return float(w)*2.3283064e-10f;} float2 f2(){float a=f();return float2(a,f());}};
static uint hs(uint x){x^=x>>16;x*=0x7feb352du;x^=x>>15;x*=0x846ca68bu;return x^(x>>16);}
static float h2(int2 p,uint k=0){return float(hs(uint(p.x)*73856093u^uint(p.y)*19349663u^(k*83492791u+17u)))*2.3283064e-10f;}
static float vn(float2 p,uint k=0){int2 i=int2(floor(p));float2 f=fract(p);f=f*f*(3-2*f);return mix(mix(h2(i,k),h2(i+int2(1,0),k),f.x),mix(h2(i+int2(0,1),k),h2(i+int2(1,1),k),f.x),f.y);}
static float fbm(float2 p,int o,uint k=0){float a=.5,s=0,w=0;for(int i=0;i<o;i++){s+=a*vn(p,k+i);w+=a;p=float2(p.x*1.6+p.y*1.2,p.y*1.6-p.x*1.2)+11.3;a*=.5;}return s/w;}
static void onb(float3 n,thread float3&t,thread float3&b){float s=n.z>=0?1.f:-1.f,a=-1/(s+n.z),c=n.x*n.y*a;t=float3(1+s*n.x*n.x*a,s*c,-s*n.x);b=float3(c,s+n.y*n.y*a,-n.y);}
static float3 cosd(float3 n,float2 u){float3 t,b;onb(n,t,b);float r=sqrt(u.x),f=6.2831853f*u.y;return normalize(t*r*cos(f)+b*r*sin(f)+n*sqrt(max(0.f,1-u.x)));}
static float3 cone(float3 n,float cm,float2 u){float3 t,b;onb(n,t,b);float c=mix(cm,1.f,u.x),s=sqrt(1-c*c),f=6.2831853f*u.y;return t*s*cos(f)+b*s*sin(f)+n*c;}
static float3 tone(float3 c){ c=max(c,0.f); c=c*(2.51f*c+.03f)/(c*(2.43f*c+.59f)+.14f); return pow(saturate(c),1/2.2f);}
struct Cam{float4 pos,right,up,fwd;}; struct U{uint w,h,spp,it;float4 sun,a;};
kernel void post(uint2 id[[thread_position_in_grid]],constant U&u[[buffer(0)]],device const float4*c[[buffer(1)]],device uchar4*o[[buffer(2)]]){ uint k=id.x+id.y*u.w; float2 q=(float2(id)/float2(u.w,u.h)-.5); float3 v=tone(c[k].xyz*u.a.x*(1-.55f*dot(q,q))); v+=(h2(int2(id),5)-.5f)*.012f; o[k]=uchar4(uchar3(saturate(v)*255+.5f),255); }
