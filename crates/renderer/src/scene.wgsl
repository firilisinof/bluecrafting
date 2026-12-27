struct Camera {
    right:vec4f, up:vec4f, back:vec4f, pivot:vec4f,
    size:vec4f, screen:vec4f,
}

struct Face {
    base:vec4f, along:vec4f, rise:vec4f,
    uv:vec4f, style:vec4f, color:vec4f,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<storage,read> faces: array<Face>;

fn project(p:vec3f)->vec4f {
    let v=vec4f(p-camera.pivot.xyz,1.);
    return vec4f(dot(camera.right,v),dot(camera.up,v),dot(camera.back,v),1.);
}

struct Surface {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) color:vec3f,
    @location(2) @interpolate(flat) block:u32,
}

@vertex
fn surface(@builtin(vertex_index) i:u32,@location(0) item:vec2u)->Surface {
    let key=item.x;
    let size=vec3u(camera.size.xyz);
    let cell=vec3f(vec3u(key%size.x,key/(size.x*size.z),(key/size.x)%size.z));
    let f=faces[item.y];
    let uv=vec2f(f32(i%2u),f32(i/2u));
    let p=cell+f.base.xyz+f.along.xyz*uv.x+f.rise.xyz*uv.y;
    return Surface(project(p),uv,f.color.rgb*f.style.z,key+1u);
}

struct Pixel {
    @location(0) color:vec4f,
    @location(1) block:u32,
}

@fragment
fn paint(s:Surface)->Pixel {
    let dist=min(s.uv,1.-s.uv)/max(fwidth(s.uv),vec2f(0.00001));
    let edge=1.-smoothstep(0.,0.9,min(dist.x,dist.y));
    let grid=smoothstep(4.,15.,camera.pivot.w);
    return Pixel(vec4f(s.color*(1.-0.18*edge*grid),1.),s.block);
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
        return vec4f(mix(vec3f(0.1,0.12,0.15),vec3f(1.),step(0.5,edge)),0.58);
    }
    return vec4f(mix(vec3f(1.),vec3f(0.03),step(0.5,edge)),1.);
}
