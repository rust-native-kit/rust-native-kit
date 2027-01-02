// Single-pass startup cover. The loading arc is indeterminate and represents
// no guessed percentage. No font atlas or game texture needs to be resident.
@group(0) @binding(0) var<uniform> screen: vec4<f32>;

@vertex
fn vertex(@builtin(vertex_index) i:u32) -> @builtin(position) vec4<f32> {
    let xy = vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return vec4<f32>(xy*2.-1.,0.,1.);
}
fn random(v:vec2<f32>) -> f32 {
    var p = fract(vec3<f32>(v.xyx)*vec3<f32>(.1031,.1030,.0973));
    p += dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
fn hill(x:f32) -> f32 {
    let i=floor(x);
    return mix(random(vec2<f32>(i,0.)),random(vec2<f32>(i+1.,0.)),smoothstep(0.,1.,fract(x)));
}
fn ridge(x:f32) -> f32 {
    return hill(x)+.38*hill(x*2.7)+.13*hill(x*7.)+.045*hill(x*25.)+.016*hill(x*73.);
}
fn line(d:f32,w:f32,aa:f32)->f32{
    return 1.-smoothstep(w,w+aa,abs(d));
}
fn rhombus(p:vec2<f32>)->f32{
    return abs(p.x)+abs(p.y);
}
@fragment
fn fragment(@builtin(position) frag:vec4<f32>) -> @location(0) vec4<f32> {
    let scale=min(screen.x,screen.y);
    let p=(frag.xy-.5*screen.xy)/scale;
    let t=screen.z;
    let aa=1.15/scale;
    let night=vec3<f32>(.009,.021,.056);
    let sky=mix(vec3<f32>(.036,.217,.268),vec3<f32>(.221,.070,.174),screen.w);
    let gold=vec3<f32>(1.,.655,.307);
    let halo=exp(-2.4*length(p*vec2<f32>(.85,1.7)-vec2<f32>(0.,.45)));
    var c=mix(night,sky,halo);
    let light=vec3<f32>(1.,.874,.596);
    c+=gold*.16*pow(halo,3.);
    // Ink mountains in three receding layers.
    for (var i=0;i<3;i++){
        let f=f32(i);
        let h=.216+.132*f+.055*halo-.14*ridge(p.x*(3.6-f*.47)+f*13.+.008*t);
        c=mix(c,mix(sky*.43,night*.41,.4*f),smoothstep(h-aa,h+aa,p.y));
        c+=.017*halo*exp(-24.*abs(h-p.y));
    }
    let drift=p*15.+vec2<f32>(-.23*t,.61*t);
    let id=floor(drift);
    let seed=random(id);
    let star=length(fract(drift)-.19-.62*vec2<f32>(seed,random(id+14.)));
    c+=gold*max(.0,.22+.38*sin(t*1.9+seed*36.))*exp(-star*52.);
    // A travelling highlight in a circular astrolabe.
    let q=p+vec2<f32>(0.,.081);
    let r=length(q);
    let beam=dot(q/max(r,.00001),vec2<f32>(cos(2.3*t),sin(2.3*t)));
    let glow=pow(max(beam*.5+.5,0.),6.);
    c=mix(c,night,.43*(1.-smoothstep(.117,.12,r)));
    c+=gold*line(r-.124,.0005,aa)*(.17+.83*glow);
    c+=light*line(r-.118,.0006,aa)*.30;
    c+=gold*.16*exp(-90.*abs(r-.124))*glow;
    let u=vec2<f32>(abs(q.x),abs(q.y));
    let orbit=1.-smoothstep(.006,.006+aa,rhombus(u-vec2<f32>(.124,0.)));
    c+=light*orbit;
    let leaf=vec2<f32>(u.x,u.y*.625);
    let d=rhombus(leaf);
    let lozenge=line(d-.063,.0011,aa)+line(d-.049,.0006,aa);
    let petals=1.-smoothstep(.028,.028+aa,rhombus(leaf-vec2<f32>(.018,.018)));
    let heart=1.-smoothstep(.012,.012+aa,d);
    c+=light*(lozenge+.83*petals+heart)*(.82+.18*sin(3.*t));
    c+=gold*.14*exp(-d*11.);
    let base=vec2<f32>(p.x,p.y-.36);
    let runner=base.x-.27*sin(1.6*t);
    c+=gold*line(base.y,.0004,aa)*(.38+exp(-34.*abs(runner)))
        *(1.-smoothstep(.26,.31,abs(base.x)));
    c+=light*(1.-smoothstep(.006,.006+aa,rhombus(vec2<f32>(runner,base.y))));
    c*=1.-.74*smoothstep(.35,1.2,length(p));
    return vec4<f32>(c,1.);
}
