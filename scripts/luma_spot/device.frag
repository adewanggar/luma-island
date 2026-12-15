#version 330
in vec3 wp, normal;
flat in int mat;
uniform float t;
uniform vec3 eye;
uniform sampler2D ui;
uniform sampler2D desktop,keys;
out vec4 pixel;
const vec3 mint=vec3(.49,1.,.90);
const vec3 violet=vec3(.66,.47,1.);
float gauss(float x){return exp(-x*x);}
float ramp(float x,float a,float b){return smoothstep(a,b,x);}
float noise(vec2 uv){return fract(52.982*fract(dot(uv,vec2(.06711056,.00583715))));}
float band(float x,float lo,float hi,float blur){return ramp(x,lo-blur,lo+blur)*(1.-ramp(x,hi-blur,hi+blur));}
vec3 spectrum(float p){
 return .59+.38*cos(6.28318*(vec3(.08,.81,.54)+p));
}
// Curved bands of light on the desktop. Each layer has a bright rim and a translucent underside.
vec3 silk(vec2 uv){
 float x=uv.x,y=uv.y;
 float phase=t*.28;
 vec3 ink=vec3(.017,.034,.088);
 vec3 blue=vec3(.17,.33,.84);
 vec3 sea=vec3(.21,.87,.88);
 vec3 lilac=vec3(.63,.48,.98);
 float k=.5+.5*sin(phase+x*4.);
 vec3 col=mix(ink,mix(blue,lilac,k),.78*gauss((x-.49)*3.)*gauss(y*3.2));
 col+=vec3(.02,.10,.20)*gauss((x-.26)*5.);
 for(int i=0;i<5;i++){
  float j=float(i);
  float d=y-.11-.167*j-.16*sin(5.0*x+phase+j*.59)-.062*cos(x*9.-phase*.93+j*.57);
  float tilt=.5+.5*sin(6.*x-j*.81+phase);
  vec3 edge=mix(sea,lilac,tilt);
  float bright=.32+.61*pow(.5+.5*cos(11.*x+j*.7+phase),1.6);
  vec3 rim=mix(edge,vec3(.98,.87,.79),.64*gauss((x-.68-.17*sin(phase+j))/.13));
  vec3 strip=mix(ink*.72,edge*.58,bright*exp(-max(d,0.)*10.));
  strip+=edge*gauss((d-.038)*12.)*(.17+.29*tilt);
  strip+=rim*bright*(.28*exp(-abs(d)*55.)+.3*exp(-abs(d)*240.));
  strip+=edge*.25*gauss((d-.13+.046*sin(x*9.+j))*32.);
  col=mix(col,strip,ramp(d,-.008,.002));
  col+=rim*bright*.36*gauss(d*470.);
 }
 return col;
}
vec3 desktopColor(vec2 uv){
 vec2 px=(uv*vec2(1.958,1.182)-vec2(.979,0.))*697.65;
 vec2 st=(px+vec2(320.,0.))/vec2(640.,300.);
 vec4 native=texture(ui,st);
 if(st.x<0.||st.x>1.||st.y>1.)native=vec4(0.);
 float open=ramp(t,2.70,4.18);
 vec3 bg=silk(uv);
 // During tight shots the wallpaper blooms from the notch into the glass.
 float nearby=length(px*vec2(1.,1.3));
 vec3 accent=mix(vec3(.06,.53,.98),vec3(.10,.96,.89),ramp(t,5.4,7.7));
 accent=mix(accent,vec3(.65,.38,1.),ramp(t,8.2,9.1));
 accent=mix(accent,vec3(.15,.92,.81),ramp(t,11.6,12.3));
 float dram=(1.-ramp(t,3.75,4.32))+ramp(t,5.48,5.87)*(1.-ramp(t,13.43,14.1));
 bg=mix(bg,bg*.56+accent*(.19+.38*gauss(nearby/210.)),dram);
 float dist=length(vec2(max(0.,abs(px.x)-61.),max(0.,px.y-16.)))-14.;
 float track=t*.61+px.x*.003;
 vec3 ir=mix(spectrum(track),mint,.16);
 ir=mix(ir,vec3(.37,.58,1.),ramp(t,1.32,1.79));
 ir=mix(ir,mint,ramp(t,1.94,2.54));
 ir=mix(ir,vec3(.76,.4,1.),ramp(t,2.55,3.03));
 vec3 aura=ir*(.78*exp(-max(0.,dist)*.015)+.20*gauss(dist*.052));
 aura+=vec3(.96,.96,1.)*.27*exp(-abs(dist)*.32);
 aura*=.88+.12*cos(t*12.);
 bg=mix(aura,bg,open);
 vec4 task=texture(desktop,uv);
 bg=mix(bg,task.rgb,task.a);
 // Native artwork and text use the same alpha mask as the production window.
 native.rgb*=ramp(t,1.69,1.99);
 native.rgb*=1.-band(t,6.21,6.43,.06);
 native.rgb*=1.-band(t,10.23,10.475,.045);
 return mix(bg,native.rgb,native.a);
}
void main(){
 vec3 n=normalize(normal);
 vec3 v=normalize(eye-wp);
 float fr=pow(1.-max(0.,dot(v,n)),3.);
 vec3 refl=reflect(-v,n);
 float sweep=(wp.x+.31*wp.z)+.53*v.x;
 float streak=gauss((sweep-.47*sin(t*1.57))/.145);
 float panel=band(sweep-.58*sin(t*2.1),-.23,.08,.09);
 float top=gauss((refl.z-.56)*4.);
 float soft=gauss((refl.x-.65*sin(t*.77))*3.);
 vec3 silver=mix(vec3(.52,.78,1.),vec3(1.,.75,.98),.48+.48*sin(t*.92+wp.x));
 float rim=pow(abs(refl.x),12.)+pow(abs(refl.z),20.);
 vec3 col=vec3(0.);
 if(mat==3 && n.z>0.1 && n.y<-.9){
  vec2 uv=vec2(wp.x/1.958+.5,(1.228-dot(wp-vec3(0,0,.018),vec3(0,.17364818,.98480775)))/1.182);
  col=desktopColor(uv);
  col*=1.-.23*fr;
  float flash=gauss((wp.x+wp.z*.37-.44-.7*(t-5.82))/.069)*band(t,5.45,6.27,.12);
  flash+=gauss((wp.x+wp.z*.31-.38-.86*(t-8.8))/.048)*band(t,8.2,9.4,.24);
  flash+=gauss((wp.x+.35*wp.z-.43-1.58*(t-6.345))/.086)*band(t,6.16,6.46,.11);
  flash+=gauss((wp.x+.24*wp.z-.27+1.94*(t-10.36))/.069)*band(t,10.18,10.48,.09);
  col+=silver*(.012+flash*.24+.13*fr+.046*panel)*ramp(t,1.6,3.9);
 } else if(mat==2 || mat==3){
  col=vec3(.008,.011,.017)+silver*(.14*fr+.068*panel+.016*soft);
 } else if(mat==4){
  col=vec3(.033,.036,.047)+silver*(.018*soft+.10*fr+.026*streak+.10*top);
  col+=vec3(.61,.66,.74)*texture(keys,vec2((wp.x+.86)/1.72,(-wp.y-.1)/.72)).a;
 } else if(mat==8){
  col=vec3(.009);
 } else {
  float mul=mat==1?1.52:(mat==5?.47:1.);
  col=(vec3(.097,.111,.147)+silver*(.16*panel+.098*soft+.27*fr+.37*top+.14*streak+.14*rim))*mul;
  if(wp.z<.013 && wp.y<-.07)col*=.68;
  if(mat==1)col+=silver*(.3+.34*streak);
 }
 if(mat!=3)col*=mix(.14,1.,ramp(t,1.42,3.3));
 col+=(noise(gl_FragCoord.xy)-.5)/225.;
 pixel=vec4(col,1.);
}
