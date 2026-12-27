struct Camera {
    right:vec4f, up:vec4f, back:vec4f, pivot:vec4f,
    size:vec4f, screen:vec4f,
    ink:vec4f, accent:vec4f, contrast:vec4f,
}

struct Face {
    base:vec4f, along:vec4f, rise:vec4f,
    uv:vec4f, style:vec4f, color:vec4f,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<storage,read> faces: array<Face>;

@group(0) @binding(2) var atlas:texture_2d<f32>;

fn project(p:vec3f)->vec4f {
    let v=vec4f(p-camera.pivot.xyz,1.);
    return vec4f(dot(camera.right,v),dot(camera.up,v),dot(camera.back,v),1.);
}

struct Surface {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) color:vec3f,
    @location(2) @interpolate(flat) block:u32,
    @location(3) sampleUV:vec2f,
    @location(4) @interpolate(flat) tint:vec4f,
    @location(5) @interpolate(flat) material:f32,
}

@vertex
fn surface(@builtin(vertex_index) i:u32,@location(0) item:vec2u)->Surface {
    let key=item.x;
    let size=vec3u(camera.size.xyz);
    var cell=vec3f(vec3u(key%size.x,key/(size.x*size.z),(key/size.x)%size.z));
    if key>=size.x*size.y*size.z {cell=vec3f(0.);}
    let f=faces[item.y&0x7fffffffu];
    let uv=vec2f(f32(i%2u),f32(i/2u));
    var p=f.base.xyz+f.along.xyz*uv.x+f.rise.xyz*uv.y;
    if f.style.w>0. && item.y<0x80000000u {p.y*=f.style.w;}
    let tex=f.uv.xy+f.uv.zw*uv.x+f.style.xy*uv.y;
    let flatColor=vec3f(f.base.w,f.along.w,f.rise.w);
    return Surface(project(p+cell),uv,flatColor*f.style.z,key+1u,tex,vec4f(f.color.rgb*f.style.z,f.color.w),f.style.w);
}

struct Pixel {
    @location(0) color:vec4f,
    @location(1) block:u32,
}

@fragment
fn paint(s:Surface)->Pixel {
    let unit=max(fwidth(s.uv),vec2f(0.00001));
    let dist=min(s.uv,1.-s.uv)/unit;
    let edge=1.-smoothstep(0.,0.9,min(dist.x,dist.y));
    let grid=smoothstep(4.,15.,camera.pivot.w);
    if s.material == -1. {
        let diag=min(abs(s.uv.x-s.uv.y),abs(1.-s.uv.x-s.uv.y))/length(unit);
        let line=smoothstep(0.6,1.35,min(diag,min(dist.x,dist.y)));
        return Pixel(vec4f(vec3f(line),1.),s.block);
    }
    var color=s.color;
    var alpha=1.;
    if s.material>=0. {
        let texel=textureLoad(atlas,vec2i(floor(s.sampleUV)),0);
        if texel.a<0.08 {discard;}
        alpha=texel.a;
        if s.material>0. && (u32(s.tint.w)&8u)!=0u {alpha=min(alpha,0.64);}
        let detail=select(smoothstep(1.5,12.,camera.pivot.w),0.,camera.screen.z>0.);
        color=mix(color,texel.rgb*s.tint.xyz,detail);
    }
    let line=select(0.085,0.2,camera.screen.z>0.);
    return Pixel(vec4f(color*(1.-line*edge*grid),alpha),s.block);
}

struct Line {
    @builtin(position) clip:vec4f,
    @location(0) attr:vec3f,
}

@vertex
fn line(@builtin(vertex_index) i:u32, @location(0) a:vec4f, @location(1) b:vec4f)->Line {
    let startXY=project(a.xyz).xy;
    let endXY=project(b.xyz).xy;
    let vector=(endXY-startXY)*camera.screen.xy*0.5;
    let dir=vector/max(length(vector),0.00001);
    let side=f32(i/2u)*2.-1.;
    let normal=vec2f(-dir.y,dir.x);
    let size=select(1.3,2.2,a.w>0.);
    let pixel=mix(startXY,endXY,f32(i%2u))+normal*side*size*2./camera.screen.xy;
    return Line(vec4f(pixel,0.,1.),vec3f(side,a.w,f32(i%2u)*length(vector)));
}

@fragment
fn stroke(s:Line)->@location(0) vec4f {
    let edge=abs(s.attr.x);
    if s.attr.y==0. {
        if fract(s.attr.z/8.)>0.67 {discard;}
        return vec4f(mix(camera.ink.rgb,camera.contrast.rgb,step(0.5,edge)),0.58);
    }
    return vec4f(mix(camera.accent.rgb,camera.ink.rgb,step(0.5,edge)),1.);
}
