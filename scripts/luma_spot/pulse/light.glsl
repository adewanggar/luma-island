const float PI=3.14159265;
const vec3 mint=vec3(.51,1.,.875),orchid=vec3(.73,.54,1.),ice=vec3(.52,.76,1.);
float sq(float x){return x*x;}
float sat(float x){return clamp(x,0.,1.);}
float gauss(float x){return exp(-x*x);}
float ease(float a,float b){return smoothstep(a,b,t);}
float gate(float a,float b,float r){return ease(a-r,a+r)*(1.-ease(b-r,b+r));}
float out4(float f){return 1.-sq(sq(1.-sat(f)));}
mat2 turn(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
float noise(vec2 uv){return fract(52.982*fract(dot(uv,vec2(.06711056,.00583715))));}
vec3 spectral(float x){return .51+.49*cos(6.283185*(vec3(.09,.84,.61)+x));}
float ringlight(float v,float w){float q=v/w;return 1./(1.+q*q);}
vec3 flare(float x,float h,float w){
 float s=ringlight(h,w);
 return vec3(1.,.82,.74)*s*exp(-abs(x)*5.)+vec3(.32,.55,1.)*(.5*gauss(x*2.)*gauss(h*7.)+.32*s*gauss(x*1.44));
}
