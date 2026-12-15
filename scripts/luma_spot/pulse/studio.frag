#version 330
in vec3 wp,objectP,normal;
flat in int material;
out vec4 pixel;
uniform vec3 eye;
uniform float t,mirror;
uniform sampler2D desk,icons,legends;
#include <light>
// Desktop wallpaper. Tilted annuli with closer specular caustics along the edges.
vec3 glass(vec2 st){
 vec2 p=(st-vec2(.52,.49))*vec2(1.6565,1.);
 float slow=.16*t;
 float focus=ease(8.55,9.55)*(1.-ease(11.83,12.41));
 float rest=gate(12.11,13.93,.36);
 float play=gate(5.34,8.93,.38);
 float wide=1.-play-focus-rest;
 vec3 dark=vec3(.009,.022,.079);
 vec3 accent=mix(vec3(.22,.94,.89),vec3(.84,.41,1.),.5+.5*cos(t*.86));
 accent=mix(accent,vec3(.45,.35,1.),focus);
 accent=mix(accent,vec3(.25,1.,.77),rest);
 accent=mix(accent,vec3(.29,.71,1.),play);
 vec3 c=dark+accent*(.25+.39*gauss((p.x+.20)*3.1))*exp(-st.y*4.);
 p=turn(-.10+.26*sin(.4*t)+focus*.19)*p;
 p+=vec2(.06*sin(slow),.015*cos(2.*slow));

 for(int i=0;i<5;i++){
   float j=float(i);
   vec2 q=p+vec2(.37-.255*j,.53-.258*j);
   q.x+=.084*sin(3.*q.y+.72*j-.58*t);
   q.y+=.09*cos(4.2*q.x-.49*j+.6*t);
   q*=vec2(.711,1.42);
   float ang=atan(q.y,q.x);
   float field=length(q)-.62-.10*sin(ang*2.+slow+j*.72);
   float e=abs(field);
   float a=.5+.5*sin(ang*2.+.61*slow+.72*j);
   float lumin=.5+.5*cos(ang*3.-1.55*j+slow*1.6);
   vec3 cool=mix(vec3(.12,.31,1.),vec3(.12,.96,.87),a);
   vec3 warm=mix(vec3(.94,.41,.66),vec3(.86,.71,1.),a);
   vec3 tint=mix(cool,warm,smoothstep(.23,1.,lumin)*.88);
   tint=mix(tint,accent,.40*(1.-wide));
   float fr=exp(-e*7.4);
   float shine=ringlight(field,.0035+.004*a)+.39*ringlight(field+.018,.004);
   float backlit=gauss((field+.056)*17.);
   float caustic=gauss((field-.029)*53.);
   float micro=(.5+.5*cos((field+sin(field*5.)*.08)*465.+12.*q.x))*exp(-e*12.);
   vec3 radiant=mix(tint,vec3(.98,.81,.64),.56*sq(lumin));
   vec3 slab=dark+(.22+.62*lumin)*tint*fr*(.81+micro*.085);
   slab+=tint*backlit*.30 + (.38+.42*lumin)*shine*radiant;
   slab+=vec3(.26,.25,.57)*gauss((field+.142)*20.)*.28;
   float opacity=(1.-smoothstep(-.003,.005,field))*(.67+.31*lumin);
   c=mix(c,slab,opacity);
   c+=radiant*(.46*shine+.28*caustic+.08*exp(-e*8.))*(.62+.38*a);
 }
 // The sheen follows the playback, focus and completion beats.
 float near=length((st-vec2(.5,.016))*vec2(1.656,1.));
 vec3 flood=accent*exp(-near*3.3)*.63+vec3(.03,.04,.135);
 float macro=gate(5.33,13.83,.26);
 c=mix(c,flood,.44*macro);
 c+=flood*.22;
 float time=t<9.?t-6.22:t<12.?t-8.96:t-12.;
 float front=near-.76*time;
 c+=accent*gate(t-time+.35,t-time+.58,.43)*(.44*gauss(front*13.)+.59*ringlight(front,.007));
 return c;
}
vec3 panel(vec2 st){
 vec2 px=(st*vec2(1.958,1.182)-vec2(.979,0.))*697.65;
 vec2 uv0=(px+vec2(240.,0.))/vec2(480.,200.);
 vec4 ui=texture(icons,uv0);
 if(uv0.x<0.||uv0.x>1.||uv0.y>1.)ui=vec4(0.);
 vec3 wall=glass(st);
 vec4 bar=texture(desk,st);
 wall=mix(wall,bar.rgb,bar.a);
 ui.rgb*=1.-gate(6.19,6.45,.061);
 ui.rgb*=1.-gate(10.22,10.37,.057);
 // Local light from the click at Start, then an emissive ring.
 float delta=t-9.986;
 float d=length(px-vec2(144.,72.));
 float u=sat(delta/.38);
 ui.rgb+=orchid*(.39*ringlight(d-10.-33.*sqrt(u),.56)+.16*gauss(d/24.))*(1.-u)*ease(9.97,10.02);
 vec3 c=mix(wall,ui.rgb,ui.a);
 c*=.07+.93*ease(3.37,3.81);
 return c;
}
float strip(float q,float w,float r){return 1.-smoothstep(w-r,w+r,abs(q));}
void main(){
 vec3 n=normalize(normal);
 vec3 v=normalize(eye-wp);
 if(mirror>0.)v=normalize(vec3(eye.xy,-.185-eye.z)-wp);
 vec3 r=reflect(-v,n);
 float nv=abs(dot(n,v));
 float fr=pow(1.-nv,4.);
 float key=dot(r,normalize(vec3(.23,-.6,.74)))+.19*wp.x;
 float longline=r.x+.31*r.z+.102*wp.x+.01*wp.z;
 float light1=strip(longline-.68,.18,.082)+.21*gauss((longline-.61)*2.);
 float light2=strip(longline+.86,.109,.019)+.62*strip(longline+.69,.014,.008);
 float sides=.52*gauss((r.x-.78)*5.)+.25*gauss((r.x+.41)*4.);
 float light3=gauss((key-.47)*5.4)*gauss(r.x*2.);
 float edge=ringlight(key-.76,.025)+.42*ringlight(r.z-.13,.035);
 vec3 lights=vec3(.97,.92,1.)*light1+ice*light2+vec3(.77,.89,1.)*light3+vec3(.87,.9,.99)*sides;
 float streakPos=wp.x+wp.z*.37+.003*wp.y;
 float drift=streakPos-1.48*sin((t-3.53)*2.14-.39);
 float soft=gauss(drift*2.6);
 vec3 kick=vec3(.72,.99,1.)*soft+.21*orchid*(1.-soft);
 vec3 col=vec3(0.);
 if(material==3){
    vec2 st=vec2(objectP.x/1.958+.5,(1.228-dot(objectP-vec3(0,0,.018),vec3(0,.17364818,.98480775)))/1.182);
    col=panel(clamp(st,vec2(0.),vec2(1.)))*(1.-.45*fr);
 }else if(material==2){
    col=vec3(.009,.011,.016);
 }else if(material==4){
    float label=texture(legends,vec2((wp.x+.86)/1.72,(-wp.y-.10)/.72)).a;
    float tilted=max(0.,1.-n.z);
    col=vec3(.042,.045,.067)+lights*(.082+.17*tilted)+kick*.043+.22*edge*ice*tilted;
    col*=.52+.48*smoothstep(.004,.020,wp.z);
    col+=ice*.054*gauss((wp.x-.3*wp.y-1.2*sin(t*1.8))/.68);
    col+=label*vec3(.84,.91,1.)*(.36+.42*soft);
 }else if(material==6){
    col=mix(mint,vec3(.9,1.,1.),soft*.63)*1.11;
 }else if(material==7){
    col=vec3(.007,.037,.07)+fr*ice*.28+lights*vec3(.08,.16,.44)+.23*orchid*edge;
 }else if(material==8){
    col=vec3(.009,.009,.015)+fr*vec3(.06,.063,.084);
 }else{
    float b=material==1?.91:material==5?.24:.31;
    float keyFill=.19+.11*n.x+.14*n.z;
    float brushed=.979+.042*noise(floor(gl_FragCoord.xy)+vec2(71.,37.));
    col=(vec3(.71,.76,.86)*keyFill+lights*(.64+fr*.14)+kick*.32+ice*edge*.58)*b*brushed;
    col+=fr*.24*lights;
    // A travelling studio softbox catches the brushed shell and the bevels.
    float highlight=wp.x+.30*wp.z-.73*wp.y-2.18*(t-3.19);
    col+=gate(3.12,3.96,.37)*(.28*ice*gauss(highlight/.26)+.15*mint*gauss(highlight/.033));
    col+=gate(3.5,4.9,.33)*float(wp.z<.05)*ice*.17*gauss((wp.x-.32*wp.y+wp.z-1.65*(t-3.95))/.49);
    col+=gate(14.08,17.35,.18)*(.17*ice+.05*orchid)*gauss((wp.x-.11*wp.y-1.4*(t-15.35))/.48);

    col+=.27*mint*ringlight(drift,.028)*(material==1?1.:.17);
    if(wp.z<.02){
     col*=.49+.51*smoothstep(-.077,-.017,wp.z);
     if(wp.y<-.056)col+=.12*ice*exp(wp.y*3.9)*ease(3.6,4.);
    }
 }
 if(material==3||material==2){
    float macro=gate(5.24,13.93,.36);
    vec3 reflection=(.12+.49*fr)*lights*mix(.71,.40,macro);
    float p=wp.x+wp.z*.39-.469;
    float sweep=p-.48*sin(1.84*t+1.1);
    reflection+=vec3(.82,.90,1.)*(.123*gauss(sweep/.068)+.041*gauss(sweep/.016))*(.51+fr);
    reflection+=ice*.26*gauss((p-1.46*(t-6.346))/.092)*gate(6.14,6.5,.08);
    reflection+=vec3(.84,.77,1.)*.24*gauss((p+1.53*(t-10.325))/.067)*gate(10.15,10.44,.06);
    col+=reflection;
 }
 if(mirror>0.){
    col*=exp(-max(0.,wp.z+.092)*11.)*.43;
 }
 pixel=vec4(max(vec3(0.),col),mirror>0.?.47:1.);
}
