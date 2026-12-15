#version 330
in vec3 point,norm;
in float surface;
out vec3 wp,objectP,normal;
uniform mat4 matrix;
uniform vec2 hinge;
uniform int base;
uniform float mirror;
flat out int material;
void main(){
 objectP=point;
 wp=point;normal=norm;
 if(gl_VertexID>=base){
   mat2 rot=mat2(hinge.x,hinge.y,-hinge.y,hinge.x);
   wp.yz=rot*(point.yz-vec2(0.,.018))+vec2(0.,.018);
   normal.yz=rot*norm.yz;
 }
 material=int(surface+.1);
 vec3 p=wp;
 if(mirror>0.) p.z=-p.z-.185;
 gl_Position=matrix*vec4(p,1.);
}
