// 얕은 물 + 안료 이동. 물이 젖은 곳에서만 흐르고, 마르면서 가장자리에 안료가 쌓인다
struct St{float4 a,b,c;}; // a: x,y,반지름,물 / b: 안료 3색의 흡수량 / c: 씨앗, 갈필, -, -
struct P{uint w,h,n,step;float evap,flow,dep,pad;};
static float paper(float2 p){ return .55f*fbm(p*.045f,4,3)+.30f*vn(float2(p.x*.5f+p.y*.1f,p.y*.06f),9)+.15f*vn(p*.6f,12); }
kernel void stamp(uint2 id[[thread_position_in_grid]],constant P&u[[buffer(0)]],device const St*s[[buffer(1)]],device float4*F[[buffer(2)]]){ uint k=id.x+id.y*u.w; float2 p=float2(id)+.5f; float4 f=F[k]; float hp=paper(p);
  for(uint i=0;i<u.n;i++){ float2 d=p-s[i].a.xy; float r=s[i].a.z; if(abs(d.x)>r*1.3f||abs(d.y)>r*1.3f)continue; float l=length(d)/r+.30f*(vn(p*.055f+s[i].c.z,21)-.5f)+.14f*(vn(p*.3f+s[i].c.z,22)-.5f); float m=smoothstep(1.f,s[i].c.w,l); m*=mix(1.f,smoothstep(.50f,.62f,hp+.25f*vn(float2(p.x*.02f,p.y*.55f)+s[i].c.z,23)-.10f),s[i].c.y); f.w+=m*s[i].a.w; f.xyz+=m*s[i].b.xyz; } F[k]=f; }
kernel void flow(uint2 id[[thread_position_in_grid]],constant P&u[[buffer(0)]],device const float4*F[[buffer(1)]],device float4*G[[buffer(2)]],device const float4*D[[buffer(3)]],device float4*E[[buffer(4)]],device const float*H[[buffer(5)]]){
  int2 p=int2(id); uint k=id.x+id.y*u.w; float4 f=F[k],o=f; float edge=0; const int2 nb[4]={int2(1,0),int2(-1,0),int2(0,1),int2(0,-1)};
  for(int i=0;i<4;i++){ int2 q=p+nb[i]; if(q.x<0||q.y<0||q.x>=int(u.w)||q.y>=int(u.h))continue; uint j=q.x+q.y*u.w; float4 g=F[j]; if(g.w<.02f)edge+=1; float dh=(g.w+.55f*H[j])-(f.w+.55f*H[k]); bool in=dh>0; float4 s=in?g:f; float dst=in?f.w:g.w; float gate=dst>.015f?1.f:smoothstep(.16f,.42f,s.w-.30f*(in?H[k]:H[j])); float v=min(u.flow*abs(dh)*gate,.20f); float4 m=s*v; o+=in?m:-m; float df=.045f*smoothstep(0.f,.25f,min(f.w,g.w)); o.xyz+=(g.xyz-f.xyz)*df; }
  o.w=max(0.f,o.w-u.evap*(1+1.6f*edge)); float dry=smoothstep(.10f,.0f,o.w); float r=saturate(u.dep*(1+.9f*(1-H[k]))+dry*.30f); float3 t=o.xyz*r; o.xyz-=t; E[k]=D[k]+float4(t,0); G[k]=o; }
kernel void hgt(uint2 id[[thread_position_in_grid]],constant P&u[[buffer(0)]],device float*H[[buffer(1)]]){H[id.x+id.y*u.w]=paper(float2(id)+.5f);}
// 쿠벨카-뭉크: 먹, 주사(빨강), 석청(파랑)의 흡수와 산란을 더해 반사율을 구한다
kernel void show(uint2 id[[thread_position_in_grid]],constant P&u[[buffer(0)]],device const float4*F[[buffer(1)]],device const float4*D[[buffer(2)]],device uchar4*O[[buffer(3)]]){ uint k=id.x+id.y*u.w; float2 p=float2(id); float3 c=max(D[k].xyz+F[k].xyz,0.f);
  float h=paper(p),hx=paper(p+float2(1.5,0))-h,hy=paper(p+float2(0,1.5))-h; float fib=0; for(int i=0;i<3;i++){float a=i*1.1f+.3f;float2 q=float2(p.x*cos(a)+p.y*sin(a),p.y*cos(a)-p.x*sin(a)); q.y+=14*vn(q*float2(.012f,.02f),40+i); fib+=smoothstep(.80f,.93f,vn(q*float2(.013f,.42f),50+i));}
  float3 Rg=float3(.90f,.855f,.76f)*(.97f+.05f*h)-fib*float3(.015f,.025f,.045f);
  float3 Kk=float3(2.5f,2.55f,2.45f),Kr=float3(.10f,2.6f,3.3f),Kb=float3(3.1f,1.05f,.28f),Sk=.03f,Sr=float3(.62f,.10f,.04f),Sb=float3(.05f,.20f,.42f);
  float3 K=c.x*Kk+c.y*Kr+c.z*Kb,S=c.x*Sk+c.y*Sr+c.z*Sb+2e-3f; float3 a=1+K/S+1e-4f,b=sqrt(a*a-1),bs=clamp(b*S,1e-3f,20.f),ct=cosh(bs)/sinh(bs); float3 R=(1-Rg*(a-b*ct))/(a-Rg+b*ct); R*=1-1.3f*(hx+hy*.8f); O[k]=uchar4(uchar3(saturate(pow(saturate(R),1/2.2f)+(h2(int2(id),5)-.5f)*.012f)*255+.5f),255); }
