struct CP{packed_float3 p; float r;};
static float3 env(float3 d,float3 sun){ float y=d.y; float3 c=mix(float3(1.05,.66,.50),float3(.50,.46,.62),smoothstep(-.05f,.65f,y)); c+=float3(1.4,.75,.4)*pow(max(0.f,dot(d,sun)),6.f)*.6f; if(y<0)c*=mix(1.f,.45f,smoothstep(0.f,-.35f,y)); return c; }
kernel void trace(uint2 id[[thread_position_in_grid]],constant U&u[[buffer(0)]],constant Cam&cam[[buffer(1)]],device const CP*cp[[buffer(2)]],device const uint*ix[[buffer(3)]],device const uchar4*col[[buffer(4)]],device float4*oC[[buffer(5)]],device float4*oA[[buffer(6)]],device float4*oN[[buffer(7)]],primitive_acceleration_structure as[[buffer(8)]]){
  uint k=id.x+id.y*u.w; float3 C=0,A=0,N=0; float3 sun=normalize(u.sun.xyz);
  intersector<curve_data> I; I.assume_geometry_type(geometry_type::curve); I.assume_curve_type(curve_type::round); I.assume_curve_basis(curve_basis::bspline); I.assume_curve_control_point_count(4); intersector<curve_data> S=I; S.accept_any_intersection(true);
  for(uint s=0;s<u.spp;s++){ R r{hs(k*9781u+hs(u.it*131u+s))}; float2 uv=(2*(float2(id)+r.f2())-float2(u.w,u.h))/float(u.h)*cam.pos.w; float3 d=cam.fwd.xyz+cam.right.xyz*uv.x-cam.up.xyz*uv.y; float2 l=r.f2(); l=sqrt(l.x)*float2(cos(6.2831853f*l.y),sin(6.2831853f*l.y))*cam.right.w; float3 o=cam.pos.xyz+cam.right.xyz*l.x+cam.up.xyz*l.y; d=normalize(cam.pos.xyz+d*cam.up.w-o);
    float3 T=1,L=0;
    for(int b=0;b<6;b++){ auto h=I.intersect(ray(o,d,.002f,1e4f),as); if(h.type==intersection_type::none){ L+=T*min(env(d,sun),float3(3)); if(b==0){A+=min(env(d,sun),float3(1));} break; }
      uint i=ix[h.primitive_id]; float t=h.curve_parameter,t2=t*t,t3=t2*t; float4 B=float4(1-3*t+3*t2-t3,4-6*t2+3*t3,1+3*t+3*t2-3*t3,t3)/6, D=float4(-1+2*t-t2,-4*t+3*t2,1+2*t-3*t2,t2)*.5f; float3 c=0,g=0; for(int j=0;j<4;j++){c+=B[j]*float3(cp[i+j].p);g+=D[j]*float3(cp[i+j].p);}
      float3 p=o+d*h.distance,tg=normalize(g),n=p-c; n=normalize(n-tg*dot(n,tg)); if(dot(n,d)>0)n=-n; float3 al=float3(col[i].xyz)/255; al*=al; if(b==0){A+=al;N+=n;}
      // 섬유: 난반사 + 결을 따라 흐르는 약한 광택
      float3 q=p+n*1e-3f; float3 ld=cone(sun,.9975f,r.f2()); float nl=dot(n,ld); if(nl>0&&S.intersect(ray(q,ld,.002f,1e4f),as).type==intersection_type::none){ float3 hh=normalize(ld-d); float sh=pow(sqrt(max(0.f,1-pow(dot(tg,hh),2.f))),40.f); L+=T*(al*nl+.10f*sh*nl)*float3(1,.80,.58)*u.sun.w; }
      T*=al; o=q; d=cosd(n,r.f2()); if(b>2){float m=max(T.x,max(T.y,T.z)); if(r.f()>m)break; T/=m;} }
    C+=min(L,float3(12)); }
  float f=1.f/u.spp; if(u.it==0){oC[k]=0;oA[k]=0;oN[k]=0;} oC[k]+=float4(C*f,1);oA[k]+=float4(A*f,1);oN[k]+=float4(N*f,1); }
