#version 330
in vec2 uv;
out vec4 pixel;
uniform float t,ratio;
uniform sampler2D shot,soft1,soft2;
uniform sampler2D names,claim,caption,beats;
#include <light>
vec3 fetch(vec2 p){return texture(shot,vec2(p.x,1.-p.y)).rgb;}
vec3 studio(vec2 p){
 float back=gauss(1.85*p.x)*gauss((p.y-.22)*4.5);
 vec3 col=vec3(.009,.013,.028)+vec3(.06,.093,.126)*back;
 float key=p.x+.30-.92*sin(t*.7);
 col+=ice*.059*gauss(1.85*key)*gauss(3.*p.y);
 col+=orchid*.045*gauss((key-1.1)*3.)*gauss(p.y*4.);
 col+=mint*.042*gauss((p.y-.375)*19.)*gauss(p.x*1.72);
 return col;
}
vec3 stamp(vec3 base,sampler2D mask,vec2 xy,vec3 ink,float opacity){
 return mix(base,ink,texture(mask,xy/vec2(1920.,1080.)).r*opacity);
}
float arch(vec2 p){
 p.x=abs(p.x)-32.;
 float smile=ease(18.68,18.86)*(1.-ease(19.22,19.48));
 float blink=(1.-.96*gauss((t-18.64)/.066))*(1.-.88*gauss((t-19.40)/.065));
 float wake=out4((t-17.51)/.34);
 float h=23.8*blink*wake;
 float d=length(p/vec2(14.5,max(.15,h)));
 vec2 a=vec2(p.x,p.y+10.*cos(clamp(p.x/18.,-1.,1.)*1.62));
 float b=length(vec2(max(0.,abs(a.x)-18.),a.y))/5.9;
 float v=mix(d,b,smile);
 float aa=max(.006,fwidth(v));
 return (1.-smoothstep(1.-aa,1.+aa,v))*wake;
}
void main(){
 bool tall=ratio<1.;
 vec2 st=vec2(uv.x,1.-uv.y);
 vec2 p=(uv-.5)*vec2(1.7777778,1.);
 vec2 xy=uv*vec2(1920.,1080.);
 if(tall) {
  p=vec2((uv.x-.5)*.95,(uv.y-.5)*1.12);
  if(t>=14.&&t<17.5)xy=(uv-vec2(.50,.28))*vec2(920.,1635.56)+vec2(1494.,530.);
  else if(t>=17.5)xy=(uv-.5)*vec2(918.,1632.)+vec2(960.,536.);
 }
 vec4 pic=texture(shot,st);
 vec3 s1=texture(soft1,st).rgb;
 vec3 s2=texture(soft2,st).rgb;
 vec3 c=pic.rgb;
 if(t<17.5){
  if(t>=3.){
   float wide=gate(3.,5.36,.18)+gate(14.,17.5,.15);
   float reflectivity=1.-smoothstep(.48,.96,pic.a);
   c=mix(c,mix(s1,s2,.49),reflectivity*.94*wide);
   float mask=1.-smoothstep(.47,1.,pic.a);
   c+=studio(p)*mask*wide;
   c+=studio(p)*reflectivity*.21*wide;
   float macro=gate(7.86,8.96,.13);
   float roll=.23-.72*ease(8.09,8.76);
   float tilt=abs(p.y-.063+roll*p.x)+.23*abs(p.x);
   float dof=smoothstep(.12,.52,tilt)*macro;
   dof+=gate(5.29,6.1,.19)*smoothstep(.25,.80,abs(p.x-.17))*.35;
   c=mix(c,s1,sat(dof)*.76);
   c*=.78+.22*ease(3.,3.11);
  }
  // Soft focus on light only. Protect the black screen and type.
  vec3 light=max(s2-vec3(.29),vec3(0.));
  c+=light*.208+max(s1-vec3(.76),vec3(0.))*.31;
  c+=max(s2-c,vec3(0.))*.057;
  float strength=.29+.45*gate(3.,5.,.22)+.29*gate(13.93,17.48,.16);
  c*=1.-strength*smoothstep(.24,1.44,length(p));
  // Fine chromatic separation outside the focal point.
  vec2 v=(uv-.5)*dot(p,p)*(.0016+.01*gauss((t-4.99)/.19)+.012*gauss((t-13.95)/.14));
  c.r+=.44*(fetch(uv+v).r-pic.r);
  c.b+=.44*(fetch(uv-v).b-pic.b);
  c=mix(c,1.-.145*exp(-max(c-.855,vec3(0.))/.145),step(.855,c));
  if(tall && t<14.){
    float start=t<3.?1.5:t<8.?5.82:t<12.?9.04:12.01;
    float end=t<3.?2.87:t<8.?7.56:t<12.?11.62:13.53;
    float beat=t<3.?0.:t<8.?1.:t<12.?2.:3.;
    float reveal=out4((t-start)/.39);
    float exit=ease(end,end+.23);
    float y=(uv.y-.212)*1690.+150.+258.*beat-63.*(1.-reveal)+exit*32.;
    float amount=reveal*(1.-exit)*(1.-smoothstep(.042,.084,abs(uv.y-.212)));
    c=stamp(c,beats,vec2((uv.x-.5)*950.+960.,y),mix(vec3(.99),mint,.32*beat),amount);
    if(t>=3. && t<5.36){
      float k=out4((t-3.56)/.74)*(1.-ease(4.8,5.09));
      vec2 q=vec2((uv.x-.5)*800.+960.,(uv.y-.748)*1422.+646.-(1.-k)*27.);
      c=stamp(c,names,q,vec3(.86,.88,.95),k*smoothstep(.70,.733,uv.y));
    }
  }
  if(t>=14.){
   float z=out4((t-14.46)/.72);
   float b=out4((t-14.70)/.71);
   float slide=pow(ease(17.1,17.52),2.);
   vec2 q=xy-vec2(70.,133.*(1.-z)-54.*slide);
   float stop=1.-smoothstep(589.,633.,xy.y);
   float h=xy.y+.29*xy.x-810.;
   vec3 aluminum=mix(vec3(.51,.72,.76),vec3(.97,1.,1.),.34+.66*gauss(h/175.));
   float key=xy.x-.4*xy.y-(820.+(t-14.15)*589.);
   aluminum+=mint*.29*gauss(key/95.);
   aluminum+=spectral(.0009*xy.x)*.13*gauss((key-98.)/166.);
   c=stamp(c,claim,q,aluminum,z*stop);
   c=stamp(c,caption,xy-vec2(70.,47.*(1.-b)),mint,b);
   c*=1.-ease(17.18,17.5);
  }
 }else{
  c=vec3(.002,.004,.01);
  float xfer=smoothstep(17.78,18.31,t);
  float k=out4((t-17.96)/.55);
  float b=ease(18.22,18.74);
  vec2 center=mix(vec2(960.,540.),vec2(708.,506.),xfer);
  float pop=1.+.63*(1.-xfer)+.18*gauss((t-17.77)/.105);
  vec2 eyes=(xy-center)/pop;
  c+=mint*gauss(length(eyes)/105.)*.062;
  c+=mint*arch(eyes);
  c=stamp(c,names,xy-vec2(40.*(1.-k),0.),mix(vec3(.986,.998,1.),vec3(.69,.74,.78),smoothstep(585.,629.,xy.y)),mix(k,b,smoothstep(580.,618.,xy.y)));
  c*=1.-ease(19.81,20.);
 }
 c+=(noise(gl_FragCoord.xy+vec2(floor(t*60.),0.))-.5)*.0053;
 pixel=vec4(clamp(c,0.,1.),1.);
}
