struct Camera {
 eye:vec4f, dir:vec4f, right:vec4f, up:vec4f, sun:vec4f, lu:vec4f, lv:vec4f, fog:vec4f, screen:vec4f, style:vec4f
}
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var atlas:texture_2d_array<f32>;
@group(0) @binding(2) var pixel:sampler;
@group(0) @binding(3) var depth:texture_depth_2d;
@group(0) @binding(4) var comparison:sampler_comparison;
@group(0) @binding(5) var font:texture_2d<f32>;
@group(0) @binding(6) var linear_samp:sampler;
struct Voxel {
 @builtin(position) pos:vec4f,
 @location(0) tile:vec3f,
 @location(1) light:vec2f,
 @location(2) shadow:vec3f,
 @location(3) rel:vec3f,
 @location(4) @interpolate(flat) tint:u32
}
fn light_map(p:vec3f)->vec3f{
 let l=p-floor(cam.eye.xyz);
 return vec3f(dot(l,cam.lu.xyz)/48.,dot(l,cam.lv.xyz)/48.,.5-dot(l,cam.sun.xyz)/212.);
}
@vertex fn shadow_vs(@location(0) pos:vec3f)->@builtin(position) vec4f{
 return vec4f(light_map(pos),1.);
}
@vertex fn terrain_vs(@location(0) pos:vec3f,@location(1) tile:vec3f,@location(2) light:vec2f)->Voxel {
 var o:Voxel;
 let r=pos-cam.eye.xyz;
 let d=dot(r,cam.dir.xyz);
 o.pos=vec4f(dot(r,cam.right.xyz)/cam.right.w,dot(r,cam.up.xyz)/cam.up.w,1.00015*d-.05,d);
 o.rel=r;
 o.shadow=light_map(pos)*vec3f(.5,-.5,1.)+vec3f(.5,.5,0.);
 o.tile=tile;o.light=light;
 o.tint=u32(max(0.,-1.-tile.z));
 if(tile.z<0.){o.tile.z=-1.;}
 if(light.x < -15.) {
  let z=-pos.z;
  o.pos=vec4f(pos.x/cam.right.w,pos.y/cam.up.w,z-.025,z);
  o.shadow=vec3f(2.);
 }else if(light.x < -5.) {
  o.pos=vec4f(pos.xy/cam.screen.xy*vec2f(2.,-2.)+vec2f(-1.,1.),pos.z,1.);
  o.shadow=vec3f(2.);
 }
 return o;
}
// Shared horizon colour keeps distant geometry and the sky continuous.
fn horizon(ray:vec3f)->vec3f{
 let warmth=cam.style.y*cam.style.z;
 let sunward=max(0.,dot(ray,cam.sun.xyz));
 let day=mix(vec3f(.88,.835,.745),vec3f(1.,.60,.35),warmth*(.52+.48*sunward));
 let blue=mix(vec3f(.37,.38,.55),vec3f(.09,.15,.26),cam.screen.z);
 return mix(day,blue,cam.screen.z);
}
fn outdoor_sky(ray:vec3f)->vec3f{
 let night=cam.screen.z;
 let golden=cam.style.y*cam.style.z;
 let top=mix(vec3f(.12,.43,.73),vec3f(.23,.36,.58),golden);
 let zenith=mix(top,vec3f(.014,.025,.086),night);
 let low=mix(vec3f(.49,.76,.92),vec3f(.91,.58,.43),golden);
 let mid=mix(low,vec3f(.034,.083,.17),night);
 let sky=mix(horizon(ray),mid,smoothstep(-.065,.24,ray.y));
 return mix(sky,zenith,smoothstep(.15,.84,ray.y));
}
fn canyon(v:Voxel, albedo:vec3f, normal:vec3f, shadow:f32, lamp:vec3f, alpha:f32)->vec4f{
 let p=cam.eye.xyz+v.rel;
 let d=length(v.rel);
 let ray=v.rel/max(.001,d);
 let night=cam.screen.z;
 let golden=cam.style.y*cam.style.z;
 let exposed=clamp(v.light.x,0.,1.22);
 let sunward=max(dot(ray,cam.sun.xyz),0.);
 let sky_light=mix(vec3f(.51,.60,.72),vec3f(.56,.53,.61),golden);
 let ambient=mix(sky_light,vec3f(.148,.185,.28),night);
 let warmth=mix(vec3f(.70,.613,.49),vec3f(.97,.52,.22),golden);
 let beam=mix(warmth,vec3f(.19,.24,.36),night);
 let diffuse=max(dot(normal,cam.sun.xyz),0.);
 // Soft, slow patches of shade move independently of the voxel textures.
 let cloud=p.xz-p.y*cam.sun.xz/cam.sun.y+vec2f(cam.eye.w*1.25,0.);
 let shade=.93+.07*sin(cloud.x*.066+sin(cloud.y*.072))*sin(cloud.y*.094);
 let light=shadow*shade*cam.style.w*clamp(1.7*exposed,0.,1.);
 let bounce=vec3f(.134,.069,.022)*(1.-max(normal.y,0.))*(1.-night);
 let sky=(ambient+bounce)*exposed;
 let sun=beam*diffuse*light;
 let indoors=cam.screen.w>.5;
 let submerged=cam.fog.w<30.;
 let nearby=select(lamp*(.31+.69*night),lamp,indoors||submerged);
 var rgb=albedo*max(sky+sun,nearby);
 var opacity=alpha;
 if(indoors){
  // Quartz facets catch the lamp, even in the cool fill of the deep vaults.
  let facet=max(0.,dot(normal,-ray));
  if(abs(v.tile.z-242.)<.4){rgb+=vec3f(.055,.19,.255)*(.64+.36*facet);}
  rgb+=albedo*lamp*.089*facet;
 }else if(submerged){
  let q=p.xz+p.y*.43;
  let band=sin(q.x*4.3+sin(q.y*2.6+cam.eye.w))+sin(q.y*4.6+cam.eye.w*.84+q.x);
  rgb+=vec3f(.055,.205,.179)*smoothstep(1.5,2.,band)*light*(1.-night);
 }else if(alpha<.99 && v.tile.z>0.){
  // Fresnel sky reflection and moving specular ripples on exposed water.
  let q=p.xz;
  let t=cam.eye.w;
  let a=sin(dot(q,vec2f(3.7,1.6))+t*1.75);
  let b=cos(dot(q,vec2f(-2.8,5.4))+t*2.1+.69*a);
  let ripple=normalize(normal+vec3f(.068*a,.008*b,.065*b+.025*a));
  let reflection=reflect(ray,ripple);
  let fresnel=pow(1.-clamp(dot(-ray,ripple),0.,1.),3.);
  let glitter=pow(max(0.,dot(reflection,cam.sun.xyz)),135.);
  let body=mix(mix(vec3f(.03,.28,.365),vec3f(.053,.71,.656),.53+.18*a+.14*b),albedo,.23);
  let reflected=outdoor_sky(reflection)*(.57+.43*shadow);
  rgb=mix(body*(sky+sun),reflected,.12+.77*fresnel)+beam*light*glitter*1.51;
  opacity=.74+.24*fresnel;
 }
 var fog=cam.fog.xyz;
 var haze=smoothstep(.29*cam.fog.w,cam.fog.w,d);
 if(!indoors&&!submerged){
  fog=outdoor_sky(ray);
  haze=1.-(1.-haze)*exp(-d*(.0024+.0029*golden));
  // Scattering is strongest along the light direction in the low canyon.
  let scatter=(1.-exp(-d*.037))*pow(sunward,5.)*(1.-night);
  rgb+=vec3f(1.,.74,.38)*scatter*(.12+.22*golden);
 }
 // Soft highlight roll-off retains detail on snow, pale bark and wool.
 let peak=max(rgb-vec3f(.82),vec3f(0.));
 rgb=min(rgb,vec3f(.82))+peak/(1.+4.6*peak);
 return vec4f(mix(rgb,fog,haze),opacity);
}
fn octet(c:u32,s:u32)->u32{return (c>>s)&255u;}
@fragment fn terrain_fs(v:Voxel)->@location(0) vec4f {
 let d=length(v.rel);
 // Position derivatives follow rotated limbs and leaflets as well as cube faces.
 let n=cross(dpdy(v.rel),dpdx(v.rel));
 let normal=select(n,-n,dot(n,v.rel)>0.)*inverseSqrt(max(dot(n,n),1e-22));
 var lit=1.;
 if(max(abs(v.shadow.x-.5),abs(v.shadow.y-.5))<.499&&d<47.){
  var m=0.;
  for(var i=-1;i<=1;i++){for(var j=-1;j<=1;j++){
   m+=textureSampleCompareLevel(depth,comparison,v.shadow.xy+vec2f(f32(i),f32(j))/2048.,v.shadow.z-.00057);
  }}
  lit=mix(m/9.,1.,smoothstep(35.,47.,d));
 }
 let tile=i32(round(v.tile.z));
 // Painted faces carry their own UVs, so the grain turns with the model.
 let layer=select(select(tile,6,tile>=300),187,tile<0);
 var base=textureSample(atlas,pixel,v.tile.xy,layer).rgb;
 if(tile<0){
  let color=vec3f(f32(octet(v.tint,16u)),f32(octet(v.tint,8u)),f32(octet(v.tint,0u)))/255.;
  let edge=min(v.tile.xy,1.-v.tile.xy);
  let rim=1.-smoothstep(0.,.045,min(edge.x,edge.y));
  base=color*(.79+base.r*.42+rim*.065);
 }
 if(tile==300){base*=vec3f(1.36,.90,1.04);}
 if(tile==301){base*=vec3f(.98,.88,1.47);}
 if(tile==302){base*=vec3f(.76,.95,1.30);}
 var alpha=1.;
 if(v.light.x < -5.){
  if(v.light.x < -15. && cam.fog.w<30.){base=mix(base,cam.fog.xyz,.28);}
  return vec4f(base*(.64+.57*v.light.y),1.);
 }
 if(v.tile.z>109.5&&v.tile.z<110.5){
  let p=floor(16.*(v.rel.xz+cam.eye.xz));
  let glint=sin(p.x*.51+p.y*3.13+cam.eye.w*2.);
  base=mix(base,vec3f(.64,.95,.94),smoothstep(.84,1.,glint)*.55);
 }else if(v.tile.z>55.5&&v.tile.z<56.5){
  let p=floor((v.rel+cam.eye.xyz)*12.);
  let heat=sin(1.6*p.x+p.z*.5+cam.eye.w*3.)+cos(.7*p.z+p.y+.8*p.x+cam.eye.w);
  base=mix(base,vec3f(1.,.81,.12),clamp(heat*.37+.25,0.,1.));
  return vec4f(mix(base,cam.fog.xyz,smoothstep(cam.fog.w*.32,cam.fog.w,d)),1.);
 }else if(v.tile.z>0. && v.tile.z<1.5){
  let pos=cam.eye.xyz+v.rel;
  var q=floor(pos.xz*vec2f(4.,10.));
  if(v.tile.z>1.1){
   q=vec2f(floor((pos.x+pos.z)*15.),floor((pos.y+cam.eye.w*2.6)*4.));
  }
  let a=sin(q.x*.21+cam.eye.w+q.y*2.23)+cos(q.x*.57+q.y*1.92+cam.eye.w*1.4);
  base=mix(base,vec3f(.36,.84,.83),clamp(.3+a*.13+d*.003,0.,1.));
  if(a>1.84){base+=vec3f(.36);}
  alpha=.78;
 }
 let sky=vec3f(.55,.61,.71)*v.light.x*mix(vec3f(1.),vec3f(.19,.25,.44),cam.screen.z);
 let direct=vec3f(.58,.50,.36)*v.light.y*lit*(1.-cam.screen.z);
 var lamp=vec3f(1.,.78,.50)*.90*(1.-smoothstep(0.,8.,d));
 if(cam.screen.w>.5){
  var bounce=vec3f(.24,.25,.32);
  if(cam.screen.w==1.){bounce=vec3f(.32,.50,.68);}
  if(cam.screen.w==2.){bounce=vec3f(.35,.50,.38);}
  if(cam.screen.w==3.){bounce=vec3f(.54,.33,.27);}
  if(cam.screen.w==4.){bounce=vec3f(.41,.38,.35);}
  lamp=max(bounce*(.72+.38*clamp(v.light.y,0.,1.)),vec3f(1.,.87,.68)*.96*(1.-smoothstep(1.,14.,d)));
 }
 if(cam.style.x>.5){return canyon(v,base,normal,lit,lamp,alpha);}
 let mist=smoothstep(cam.fog.w*.32,cam.fog.w,d);
 return vec4f(mix(base*max(sky+direct,lamp),mix(cam.fog.xyz,vec3f(.09,.15,.25),cam.screen.z),mist),alpha);
}
struct SkyOut{@builtin(position) pos:vec4f,@location(0) coord:vec2f}
@vertex fn sky_vs(@builtin(vertex_index) index:u32)->SkyOut{
 let p=vec2f(select(-1.,3.,index==1),select(-1.,3.,index==2));
 return SkyOut(vec4f(p,1.,1.),p);
}
fn hash(p:vec2f)->f32{return fract(sin(dot(p-floor(p/400.)*400.,vec2f(73.73,137.1)))*4123.5);}
fn noise(p:vec2f)->f32{
 let i=floor(p);let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
 return mix(mix(hash(i),hash(i+vec2f(1,0)),f.x),mix(hash(i+vec2f(0,1)),hash(i+vec2f(1.)),f.x),f.y);
}
@fragment fn sky_fs(v:SkyOut)->@location(0) vec4f{
 if(cam.fog.w<50.){return vec4f(cam.fog.xyz,1.);}
 let d=normalize(cam.dir.xyz+cam.right.xyz*cam.right.w*v.coord.x+cam.up.xyz*cam.up.w*v.coord.y);
 if(cam.style.x>.5){
  let night=cam.screen.z;
  let golden=cam.style.y*cam.style.z;
  let glow=max(0.,dot(d,cam.sun.xyz));
  var dome=outdoor_sky(d);
  let stars=hash(floor(d.xz/(1.+abs(d.y))*467.));
  dome+=vec3f(.81,.85,1.)*night*smoothstep(.9981,1.,stars)*smoothstep(.06,.43,d.y);
  let light=mix(vec3f(1.,.80,.48),vec3f(.54,.72,1.),night);
  dome+=light*cam.style.w*(.18*pow(glow,9.)+.42*pow(glow,149.)+1.15*smoothstep(.9989,.9992,glow));
  if(d.y>.035){
   let p=floor((d.xz/d.y*85.+cam.eye.xz+vec2f(cam.eye.w*1.25,0.))/2.)*.053;
   let h=noise(p)+.32*noise(3.*p)+.1*noise(8.*p);
   let cover=smoothstep(.694,.86,h)*smoothstep(.035,.223,d.y);
   let shade=mix(vec3f(.69,.745,.81),vec3f(.72,.445,.365),golden);
   let edge=mix(vec3f(1.,.985,.92),vec3f(1.,.754,.48),golden);
   let cloud=mix(edge,shade,smoothstep(.78,1.22,h));
   dome=mix(dome,mix(cloud,vec3f(.085,.119,.21),night),cover*.93);
  }
  return vec4f(dome,1.);
 }
 var sky=mix(vec3f(1,.87,.69),vec3f(.19,.62,.86),smoothstep(-.10,.43,d.y));
 sky=mix(sky,vec3f(.09,.34,.69),smoothstep(.38,1.,d.y));
 let glow=max(dot(d,cam.sun.xyz),0.);
 sky+=vec3f(1,.77,.32)*(.26*pow(glow,9.)+1.6*pow(glow,500.));
 if(d.y>.02){
  let p=floor((d.xz/d.y*85.+cam.eye.xz+vec2f(cam.eye.w*1.25,0.))/2.)*.053;
  let h=noise(p)+.32*noise(3.*p)+.1*noise(8.*p);
  if(h>.76){sky=mix(sky,select(vec3f(.95,.91,.86),vec3f(1.,.985,.90),h>.84),.88*smoothstep(.02,.23,d.y));}
 }
 let stars=select(0.,.81,hash(floor(d.xy*470.))>.9985&&d.y>.06);
 let night=mix(vec3f(.095,.156,.254),vec3f(.016,.03,.094),smoothstep(.0,.55,d.y))+vec3f(stars);
 return vec4f(mix(sky,night,cam.screen.z),1.);
}
struct Overlay{@builtin(position) pos:vec4f,@location(0) uv:vec3f,@location(1) color:vec4f}
@vertex fn ui_vs(@location(0) point:vec2f,@location(1) uv:vec3f,@location(2) tint:vec4f)->Overlay{
 return Overlay(vec4f(point/cam.screen.xy*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),uv,tint);
}
@fragment fn ui_fs(o:Overlay)->@location(0) vec4f{
 var c=o.color;
 if(o.uv.z<0.){c.a*=textureSampleLevel(font,linear_samp,o.uv.xy,0.).r;}
 if(o.uv.z>0.){
  let id=i32(round(o.uv.z));
  if((id>=25 && id<=36)||(id>=111 && id<187)){
   c*=textureSampleLevel(atlas,pixel,o.uv.xy,id,0.);
  }else{
   c*=textureSampleLevel(atlas,linear_samp,o.uv.xy,id,0.);
  }
 }
 return c;
}
