#version 330
in vec2 uv;
out vec4 pixel;
uniform float t, ratio;
#include <light>
// Distance and tangent coordinate along an inset notch with reverse shoulders.
vec2 edge(vec2 v){
 float x=abs(v.x),y=v.y;
 vec2 q=vec2(x-61.,y-16.);
 float body=length(max(q,0.))+min(max(q.x,q.y),0.)-14.;
 float shoulder=x>=85.?y:10.-length(vec2(x-85.,y-10.));
 float d=y<10.?shoulder:min(body,y);
 float arc=v.x+sign(v.x)*(.66*(30.-y)*smoothstep(53.,75.,x));
 return vec2(d,arc);
}
void main(){
 vec2 p=vec2(uv.x-.5,(uv.y-.5)/ratio);
 float frame,tilt;vec2 target;
 if(t<.75){
  float k=out4(t*.83);
  frame=mix(24.,69.,k);
  tilt=mix(-.74,-.3,k);
  target=mix(vec2(65.,29.5),vec2(74.,18.),k);
 }else if(t<1.5){
  float k=(t-.75)/.75;
  frame=mix(48.,92.,k*k);
  tilt=.56-.47*k;
  target=mix(vec2(-76.,6.),vec2(-62.,27.),smoothstep(-.1,1.1,k));
 }else{
  float k=out4((t-1.5)/1.22);
  frame=mix(135.,246.,k)+18.*(t-1.5);
  tilt=.18*(1.-k);
  target=vec2(0.,mix(15.,21.,k));
  float push=sq(sq(ease(2.67,3.07)));
  frame*=1.-.83*push;
  target.y=mix(target.y,15.,push);
 }
 if(ratio<1.){
   frame*=1.-.15*ease(1.51,1.96);
   p.y-=.073*gate(1.6,2.85,.26);
  }
  vec2 v=turn(tilt)*p*frame+target;
 vec2 ds=edge(v);
 float d=ds.x,along=ds.y;
 float fw=clamp(fwidth(d),.008,.45);
 float top=smoothstep(-.1,.35,v.y);
 float flow=t<.75 ? (along-44.-t*76.) : t<1.5 ? (along+112.-(t-.75)*88.) : along-143.*(t-2.11);
 float reach=1.-.65*ease(1.52,2.3);
 float arc=sin(along*.048+t*4.1);
 float phase=t*.29+along*.0029+arc*.068;
 vec3 glass=mix(spectral(phase),vec3(.22,.49,.96),.16);
 glass=mix(glass,mix(ice,mint,.54+.46*cos(along*.05+4.*t)),ease(1.4,1.98));
 float e=max(d,.0);
 float spec=gauss(flow/13.);
 vec3 color=vec3(.002,.003,.009);
 // Attenuation and internal reflections under a polished glass bevel.
 float caustic=3.1+1.2*cos(.058*along+5.*t);
 float stripe=e-.21*sqrt(e)-caustic;
 float dim=.68+.3*sin(phase*6.28+e*.052);
 vec3 edgeColor=mix(glass,spectral(phase+.20+.002*e),.55*reach);
 vec3 body=edgeColor*(.56*exp(-e*.047)+.14*gauss((e-23.)/32.))*dim;
 float knee=pow(abs(sin(.024*along+t*2.15)),4.);
 body+=glass*gauss(stripe*.32)*.36;
 body+=mix(glass,vec3(.89,.98,1.),.56)*ringlight(stripe,.18+fw)*(.28+.68*knee);
 body+=spectral(phase+stripe*.062)*(.57+.5*spec)*gauss(stripe*.53)*reach;
 float second=7.+8.*sq(sin(along*.035-t*2.4));
 body+=spectral(phase-.18)*.49*exp(-abs(e-second)*.62)*reach;
 body+=mix(ice,vec3(1.,.62,.38),knee)*.81*ringlight(e-second,.13+fw)*reach;
 body+=glass*.68*gauss((e-1.1)/.65);
 body+=vec3(.88,.97,1.)*1.47*ringlight(e-.49,.14+fw)*(.34+.66*spec);
 body+=mix(glass,mint,.45)*spec*exp(-e*.033)*.70;
 float unroll=ease(1.52,2.46);
 vec3 sky=vec3(.016,.022,.064)+mix(vec3(.12,.24,.91),vec3(.08,.91,.80),.5+.49*cos(2.*t+along*.016))*exp(-e*.026)*(.75+.26*cos(phase*5.));
 sky+=vec3(.53,.23,.99)*gauss((e-31.)*.027)*(.52-.43*sin(2.*t+along*.027));
 body=mix(body,sky,.84*unroll);
 float light=smoothstep(-.5*fw,.5*fw,d);
 color+=body*light;
 color+=glass*exp(-abs(d)*1.6)*.40;
 color+=vec3(1.)*ringlight(d,.05+fw*.7)*(.59+.62*spec);
 color+=spec*glass*.26*exp(-abs(d)*.15);
 // A streak of light moves across each bend and falls off into the shadow.
 color+=(gauss(flow/4.)*.38+.23*gauss(flow/15.))*gauss(d/3.7)*vec3(.86,.93,1.);
 color*=mix(.68,.91,ease(1.45,1.96));
 color*=mix(.07,1.,smoothstep(-.26,.29,t));
 color*=mix(1.,top,ease(1.50,1.83));
 if(t>1.5){
  float power=out4((t-1.52)/.44);
  float blink=1.-.925*gauss((t-2.45)/.058);
  vec2 q=v-vec2(4.6*ease(1.78,2.14)-8.8*ease(2.25,2.59)+4.2*ease(2.65,2.87),15.);
  float signEye=sign(q.x);
  q.x=abs(q.x)-14.;
  q.y+=sin(8.*t+signEye*.31)*.59;
  float r=length(q/vec2(4.85*max(.1,power),max(.12,7.6*blink*power)));
  float aa=max(.003,fwidth(r));
  color+=mix(mint,vec3(.94,1.,1.),.46)*(1.-smoothstep(1.-aa,1.+aa,r))*power;
  color+=mint*.15*gauss(r*.55)*power;
  color+=ice*.19*gauss((v.y+2.)/.17);
  color*=1.-ease(2.93,3.03);
 }
 pixel=vec4(color,1.);
}
