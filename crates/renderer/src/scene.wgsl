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
@group(0) @binding(3) var<storage,read> marks:array<u32>;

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
    @location(6) @interpolate(flat) lower:u32,
    @location(7) @interpolate(flat) light:f32,
    @location(8) @interpolate(flat) mark:u32,
}

@vertex
fn surface(@builtin(vertex_index) i:u32,@location(0) item:vec2u)->Surface {
    let key=item.x;
    let size=vec3u(camera.size.xyz);
    var cell=vec3f(vec3u(key%size.x,key/(size.x*size.z),(key/size.x)%size.z));
    var y=cell.y;
    if key>=size.x*size.y*size.z {
        cell=vec3f(0.);
        y=f32((item.y>>20u)&0x1ffu);
    }
    let lower=select(0u,1u,y<camera.size.w && camera.screen.w>0.);
    let f=faces[item.y&0x000fffffu];
    let uv=vec2f(f32(i%2u),f32(i/2u));
    var p=f.base.xyz+f.along.xyz*uv.x+f.rise.xyz*uv.y;
    if f.style.w>0. {
        let level=select(f.style.w,1.,(item.y&0x80000000u)!=0u);
        let bottom=f32((item.y>>20u)&15u)/9.;
        p.y=mix(bottom,level,p.y);
    }
    // stay on this sprite even when a pixel falls exactly on the high edge
    let inner=mix(vec2f(0.001),vec2f(0.999),uv);
    let tex=f.uv.xy+f.uv.zw*inner.x+f.style.xy*inner.y;
    let flatColor=vec3f(f.base.w,f.along.w,f.rise.w);
    // keep the facing side of the visible quad in the three high bits of the pick
    let n=abs(cross(f.along.xyz,f.rise.xyz));
    let axis=select(select(0u,1u,n.y>n.x),2u,n.z>max(n.x,n.y));
    let side=axis*2u+u32(camera.back[axis]<0.);
    let pick=(key+1u)|(side<<29u);
    return Surface(project(p+cell),uv,flatColor*f.style.z,pick,tex,vec4f(f.color.rgb*f.style.z,f.color.w),f.style.w,lower,f.style.z,(item.y>>29u)&3u);
}

struct Pixel {
    @location(0) color:vec4f,
    @location(1) block:u32,
}

@fragment
fn paint(s:Surface)->Pixel {
    let unit=max(fwidth(s.uv),vec2f(0.00001));
    let dist=min(s.uv,1.-s.uv)/unit;
    var color=s.color;
    var alpha=1.;
    if s.material == -1. {
        let diag=min(abs(s.uv.x-s.uv.y),abs(1.-s.uv.x-s.uv.y))/length(unit);
        let line=smoothstep(0.6,1.35,min(diag,min(dist.x,dist.y)));
        if s.lower!=0u {
            let ghost=mix(camera.ink.rgb,vec3f(0.4,0.64,0.89),line);
            return Pixel(vec4f(ghost,0.78),s.block);
        }
        color=vec3f(line);
    } else if s.material>=0. {
        let texel=textureLoad(atlas,vec2i(floor(s.sampleUV)),0);
        if texel.a<0.08 {discard;}
        alpha=texel.a;
        if s.material>0. && (u32(s.tint.w)&8u)!=0u {alpha=min(alpha,0.64);}
        let detail=select(smoothstep(1.5,12.,camera.pivot.w),0.,camera.screen.z>0.);
        color=mix(color,texel.rgb*s.tint.xyz,detail);
    }
    if s.lower!=0u {
        let pattern=vec2u(s.clip.xy)%4u;
        let threshold=array<f32,16>(0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.)[pattern.x+4u*pattern.y]/16.;
        let value=clamp(dot(s.color,vec3f(0.21,0.72,0.07))*1.5-0.1,0.13,0.92)*s.light;
        color=mix(camera.ink.rgb,vec3f(0.24,0.55,0.92)*s.light,step(threshold,value));
        alpha*=0.87;
    }
    if camera.screen.w<0. && (s.mark & 2u)!=0u {
        let pencil=1.-smoothstep(0.025,0.10,abs(fract((s.clip.x+s.clip.y)/15.)-0.5));
        color*=0.76;
        color=mix(color,vec3f(1.,0.49,0.36),pencil*0.97);
    } else if camera.screen.w<0. && (s.mark & 1u)!=0u {
        // short reverse strokes near the edges leave the center of the texture clear
        let legible=smoothstep(7.,19.,camera.pivot.w);
        let band=min(vec2f(5.5),0.115/unit);
        let edge=1.-smoothstep(-0.65,0.65,min(dist.x-band.x,dist.y-band.y));
        let phase=abs(fract((s.clip.x-s.clip.y)/8.)-0.5);
        let hatch=mix(vec3f(1.,0.88,0.45),camera.ink.rgb,smoothstep(0.10,0.18,phase));
        color=mix(color,hatch,legible*edge*(1.-smoothstep(0.18,0.31,phase))*0.95);
    }
    return Pixel(vec4f(color,alpha),s.block);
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
    // leave room for a partial pixel on each side of the solid stroke
    let size=select(1.3,3.,a.w>0.);
    let pixel=mix(startXY,endXY,f32(i%2u))+normal*side*size*2./camera.screen.xy;
    return Line(vec4f(pixel,0.,1.),vec3f(side*size,a.w,f32(i%2u)*length(vector)));
}

@fragment
fn stroke(s:Line)->@location(0) vec4f {
    let edge=abs(s.attr.x);
    let halfPixel=max(0.5*fwidth(s.attr.x),0.00001);
    if s.attr.y==0. {
        if fract(s.attr.z/8.)>0.67 {discard;}
        return vec4f(mix(camera.ink.rgb,camera.contrast.rgb,step(0.65,edge)),0.58);
    }
    let rim=smoothstep(1.1-halfPixel,1.1+halfPixel,edge);
    let coverage=1.-smoothstep(2.2-halfPixel,2.2+halfPixel,edge);
    return vec4f(mix(camera.accent.rgb,camera.ink.rgb,rim),coverage);
}

struct Sheet {
    @builtin(position) clip:vec4f,
    @location(0) point:vec2f,
}

@vertex
fn plane(@builtin(vertex_index) i:u32)->Sheet {
    let corner=vec2f(f32(i%2u),f32(i/2u));
    // rasterize both sides of the outer rules, including subpixel camera turns
    let p=corner*(camera.size.xz+6.)-3.;
    return Sheet(project(vec3f(p.x,camera.size.w+0.001,p.y)),p);
}

@fragment
fn rule(s:Sheet)->@location(0) vec4f {
    let pixels=max(fwidth(s.point),vec2f(0.00001));
    // the grid still ends two blocks beyond the crop
    let outside=max(-2.-s.point,s.point-camera.size.xz-2.)/pixels;
    let dist=max(abs(fract(s.point+0.5)-0.5)/pixels,vec2f(max(outside.x,outside.y)));
    let ink=(1.-smoothstep(vec2f(0.08),vec2f(0.95),dist))*(1.-smoothstep(vec2f(0.18),vec2f(0.65),pixels));
    let opacity=max(ink.x,ink.y);
    return vec4f(camera.accent.rgb,opacity*0.62);
}

// trace the outside of each visible group, leaving the textures between adjacent targets clear
@group(0) @binding(4) var visible:texture_2d<u32>;

@vertex
fn cover(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    return vec4f(vec2f(f32(i%2u),f32(i/2u))*2.-1.,0.,1.);
}

fn selected(p:vec2i)->bool {
    if any(p<vec2i(0)) || any(p>=vec2i(textureDimensions(visible))) {return false;}
    let id=textureLoad(visible,p,0).x&0x1fffffffu;
    if id==0u {return false;}
    let k=id-1u;
    return (marks[k/32u] & (1u<<(k%32u)))!=0u;
}

fn touches(p:vec2i,r:i32)->bool {
    return selected(p+vec2i(r,0)) || selected(p-vec2i(r,0)) ||
        selected(p+vec2i(0,r)) || selected(p-vec2i(0,r));
}

@fragment
fn perimeter(@builtin(position) position:vec4f)->@location(0) vec4f {
    let p=vec2i(position.xy);
    if selected(p) {discard;}
    let r=max(1,i32(round(f32(textureDimensions(visible).x)/camera.screen.x)));
    if touches(p,1) || (r>1 && touches(p,r)) {return vec4f(camera.accent.rgb,0.93);}
    if touches(p,r+1) {return vec4f(camera.ink.rgb,0.65);}
    return vec4f(0.);
}
