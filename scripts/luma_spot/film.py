"""Luma 1.20 launch film. GPU raster pass on the Blender mesh, then kinetic type."""
from pathlib import Path
import sys, time, math, subprocess as sp, json
S=Path(__file__).resolve().parent
D=S.parents[1]/'analysis/luma-ad-120'
sys.path.insert(0,str(D/'lib'))
import moderngl as gl
import numpy as np, cv2
from PIL import Image, ImageFont, ImageDraw
from scipy.interpolate import PchipInterpolator
from math import sin,cos,pi,radians
W,H=(1920,1080) if '--draft' not in sys.argv else (960,540)
FPS=60
def sat(q):return max(0,min(1,q))
def ease(a,b,q):
 u=sat((q-a)/(b-a));return u*u*(3-2*u)
def out(q):return 1-(1-sat(q))**4
def norm(v):return v/np.linalg.norm(v)
# shot start, span across target, pan, vertical distance from panel top, yaw, elevation, roll, screen-space shift.
keys=[
 [[0,.104,.089,.047,29,26,-18,0],[.58,.137,.089,.042,18,19,-12,0],[.97,.163,.097,.029,9,14,-7,0]],
 [[1,.112,-.097,.029,-33,29,29,0],[1.43,.156,-.069,.035,-21,20,16,0],[1.98,.367,0,.038,0,10,0,0],[2.95,.425,0,.042,0,10,0,0],[3.6,.49,0,.058,0,10,0,0],[3.97,.85,0,.142,-3,11,-2,0]],
 [[4,4.86,0,.96,-74,15,-11,.22],[4.55,4.68,0,.978,-26,16,-4,.152],[5.07,4.49,0,.96,7,13,1,-.04],[5.48,2.33,0,.385,28,15,6,-.05]],
 [[5.5,.335,.029,.044,48,23,17,0],[5.96,.285,.003,.025,30,21,11,0],[6.2,.355,0,.037,17,17,6,0],[6.68,.865,0,.131,-7,15,-2,0],[7.73,.84,0,.134,-2,11,-1,0],[8.38,.807,0,.139,4,12,1,0],[8.92,.816,0,.138,10,15,2.5,0]],
 [[9,.92,0,.142,-17,19,-5,0],[9.53,.824,0,.13,-3,11,-1,0],[10.17,.798,0,.13,3,10,0,0],[10.49,.422,0,.056,9,13,1,0]],
 [[10.5,.337,0,.038,22,15,7,0],[11.55,.302,0,.028,1,10,0,0],[11.93,.354,0,.033,-4,12,-1,0],[12.37,.695,0,.072,-7,16,-2,0],[13.50,.731,0,.08,-2,11,0,0],[13.98,1.26,0,.19,11,15,3,0]],
 [[14,3.21,0,.77,52,13,6,-.57],[14.65,5.06,0,.962,31,14,0,-.247],[16.45,5.02,0,.945,21,13,0,-.281],[17.21,4.96,0,.93,15,12,0,-.295],[17.5,5.36,0,.85,3,10,0,-.45]]]
shots=[]
for shot in keys:
 arr=np.array(shot,float);arr[:,1]=np.log(arr[:,1]);shots.append((arr[0,0],arr[-1,0],PchipInterpolator(arr[:,0],arr[:,1:])))
def camera(t):
 lo,hi,curve=next(shot for shot in reversed(shots) if t>=shot[0])
 span,x,down,yaw,pitch,roll,shift=curve(min(t,hi))
 span=math.exp(span)
 yaw,pitch,roll=map(radians,(yaw,pitch,roll))
 back=np.array([sin(yaw)*cos(pitch),-cos(yaw)*cos(pitch),sin(pitch)])
 up=np.array([0,0,1])
 right=norm(np.cross(up,back))
 up=np.cross(back,right)
 rot=np.stack([right*cos(roll)+up*sin(roll),up*cos(roll)-right*sin(roll),back])
 look=np.array([x,.17364818*(1.228-down),.018+.98480775*(1.228-down)])
 f=2.55
 eye=look+back*span*f*.5
 view=np.eye(4);view[:3,:3]=rot;view[:3,3]=-rot@eye
 near,far=.12*span,20
 proj=np.array([[f,0,-shift,0],[0,f*W/H,0,0],[0,0,-(far+near)/(far-near),-2*far*near/(far-near)],[0,0,-1,0]])
 return eye,(proj@view).T.astype('f')
def font(sz,weight='sb'):
 return ImageFont.truetype('C:/Windows/Fonts/'+{'sb':'seguisb','b':'segoeuib','r':'segoeui','l':'segoeuil','m':'seguisli','ar':'arialbd'}[weight]+'.ttf',sz)
def desktop():
 im=Image.new('RGBA',(2720,1642))
 d=ImageDraw.Draw(im)
 d.rectangle((0,1557,2720,1642),fill=(14,21,37,212))
 d.line((0,1557,2720,1557),fill=(220,225,255,60))
 for x in [1125,1149]:
  for y in [1577,1601]: d.rectangle((x,y,x+20,y+20),fill='#55b9ff')
 d.ellipse((1221,1581,1248,1608),outline='white',width=4);d.line((1245,1604,1256,1616),fill='white',width=5)
 d.rounded_rectangle((1301,1583,1343,1616),5,fill='#8bc6ff');d.rounded_rectangle((1312,1578,1349,1610),4,fill='white')
 d.rounded_rectangle((1382,1579,1405,1601),4,fill='#ffca41');d.rounded_rectangle((1382,1585,1430,1618),5,fill='#ffb62b');d.rounded_rectangle((1382,1592,1430,1618),5,fill='#ffda61')
 d.ellipse((1465,1576,1511,1622),fill='#4596fb');d.arc((1465,1576,1511,1622),185,356,fill='#56f5d6',width=12)
 d.ellipse((1479,1590,1497,1608),fill='#10294c')
 d.rounded_rectangle((1549,1577,1593,1620),9,fill='#050812');d.ellipse((1558,1590,1566,1606),fill='#85fddc');d.ellipse((1576,1590,1584,1606),fill='#85fddc')
 d.text((2669,1598),'09:41',font=font(23),anchor='rm',fill='white')
 d.rounded_rectangle((2544,1589,2574,1606),4,outline='white',width=2);d.rectangle((2548,1593,2565,1602),fill='white')
 for i in range(3):d.arc((2500-7*i,1595-7*i,2506+7*i,1601+7*i),220,320,fill='white',width=3)
 return im
def keys_image():
 im=Image.new('RGBA',(2500,1050));d=ImageDraw.Draw(im)
 labels=[['esc']+['F'+str(i) for i in range(1,13)]+['del','O'],list('`1234567890-=')+['Back'],['Tab']+list('QWERTYUIOP[]')+['|'],['Caps']+list("ASDFGHJKL;:")+['Enter'],['Shift']+list('ZXCVBNM,./')+['Shift'],['Ctrl','Fn','Win','Alt','','Alt','<','^','v','>']]
 rows=[[1]*15,[1]*13+[2],[1.5]+[1]*12+[1.5],[1.8]+[1]*11+[2.2],[2.3]+[1]*10+[2.7],[1,1,1.25,1.25,5.5,1.25,1,1,1,0.75]]
 for i,row in enumerate(rows):
  x=-.836
  for w,label in zip(row,labels[i]):
   dx=1.672*w/sum(row)
   d.text(((x+dx/2+.86)/1.72*2500,(.063+i*.115)/.72*1050),label,font=font(40 if len(label)==1 else 29),anchor='mm',fill='white')
   x+=dx
 return im
def words(name):
 im=Image.new('RGBA',(1920,1080));d=ImageDraw.Draw(im)
 if name=='ram':
  num=round(json.loads((D/'ram.json').read_text())['median_MB'])
  d.text((1190,529),'≈',font=font(74,'r'),anchor='ls',fill='#8beddb')
  d.text((1256,542),str(num),font=font(182,'sb'),anchor='ls',fill='#f8fcff')
  d.text((1470,540),'MB',font=font(91,'sb'),anchor='ls',fill='#f8fcff')
 elif name=='note':
  d.text((1410,612),'RAM saat idle',font=font(48,'sb'),anchor='mm',fill='#91efdc')
  d.text((1410,684),'Median 15 detik di PC uji Windows 11',font=font(29,'r'),anchor='mm',fill='#b9bfc9')
 elif name=='brand':
  d.text((1028,493),'Luma',font=font(145,'sb'),anchor='mm',fill='white',stroke_width=1)
 elif name=='win':
  d.text((960,637),'Notch untuk Windows',font=font(40,'r'),anchor='mm',fill='#c0c8d3')
 return im
ctx=gl.create_standalone_context(require=330)
print(ctx.info['GL_RENDERER'],flush=True)
gpu=ctx.program(vertex_shader="""#version 330
in vec3 point, norm;in float surface;
uniform mat4 mvp;
out vec3 wp,normal;flat out int mat;
void main(){gl_Position=mvp*vec4(point,1.);wp=point;normal=norm;mat=int(surface+.5);}
""",fragment_shader=(S/'device.frag').read_text(encoding='utf-8-sig'))
mesh=ctx.vertex_array(gpu,[(ctx.buffer((D/'device.bin').read_bytes()),'3f 3f 1f','point','norm','surface')])
samples=min(4,ctx.max_samples)
stage=ctx.framebuffer([ctx.renderbuffer((W,H),samples=samples)],ctx.depth_renderbuffer((W,H),samples=samples))
model=ctx.texture((W,H),4)
proof=ctx.framebuffer([model])
result=ctx.simple_framebuffer((W,H),components=4)
def rgba(im):
 tex=ctx.texture(im.size,4,im.tobytes())
 tex.repeat_x=tex.repeat_y=False
 return tex
desk=rgba(desktop());desk.build_mipmaps()
keycap=rgba(keys_image());keycap.build_mipmaps();gpu["keys"]=2
native=ctx.texture((2560,1200),4)
native.repeat_x=native.repeat_y=False
native.swizzle='BGRA'
native.filter=(gl.LINEAR,gl.LINEAR)
gpu['ui']=0;gpu['desktop']=1
post=ctx.program(vertex_shader="""#version 330
out vec2 uv;
void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);uv=vec2(p.x,1.-p.y);}
""",fragment_shader="""#version 330
in vec2 uv;out vec4 color;
uniform sampler2D shot,ram,note,brand,win;
uniform float t;
float ease(float a,float b){return smoothstep(a,b,t);}
float pop(float a,float b){return 1.-pow(1.-clamp((t-a)/(b-a),0.,1.),4.);}
vec3 textLayer(vec3 under,sampler2D txt,float k,float scroll){
 vec4 f=texture(txt,uv-vec2(0.,scroll*(1.-k)));
 return mix(under,f.rgb,f.a*k);
}
void main(){
 vec2 p=uv*vec2(1920.,1080.);
 vec3 c=texture(shot,vec2(uv.x,1.-uv.y)).rgb;
 if(t>=14.){
  c=textLayer(c,ram,pop(14.31,14.97),.094);
  c=textLayer(c,note,pop(14.65,15.38),.04);
 }
 c*=1.-ease(17.14,17.49);
 if(t>=17.5){
  float k=pop(17.52,18.07);
  float blink=1.-.92*exp(-pow(abs(t-19.12)/.068,2.));
  vec2 xy=p-vec2(mix(960.,722.,ease(17.74,18.32)),mix(540.,507.,ease(17.74,18.32)));
  xy.x=abs(xy.x)-mix(40.,33.,ease(17.74,18.32));
  float d=length(xy/vec2(15.,24.*blink*max(.01,k)));
  c+=vec3(.53,1.,.892)*(1.-smoothstep(.93,1.03,d))*k;
  c=textLayer(c,brand,ease(17.94,18.34),.034);
  c=textLayer(c,win,ease(18.22,18.69),.017);
  c*=1.-ease(19.78,20.);
 }
 color=vec4(c,1.);
}""")
quad=ctx.vertex_array(post,[])
cards=[model]+[rgba(words(name)) for name in ['ram','note','brand','win']]
for i,label in enumerate(['shot','ram','note','brand','win']):post[label]=i
last=-1
def render(frame,shutter=0.):
 global last
 t=(frame+shutter)/FPS
 stage.use();stage.clear(0,0,0,1)
 if t<17.5:
  idx=0 if frame<90 else 315 if 245<frame<315 else 825 if 825<frame<840 else min(frame,945)
  if idx!=last:
   a=cv2.imread(str(D/('retina' if (D/'retina'/f'{idx:04}.png').is_file() else 'native')/f'{idx:04}.png'),cv2.IMREAD_UNCHANGED)
   assert a is not None and a.shape==(1200,2560,4),idx
   native.write(a)
   last=idx
  eye,mvp=camera(t);gpu['mvp'].write(mvp.tobytes());gpu['t']=t;gpu['eye']=tuple(eye)
  native.use(0);desk.use(1);keycap.use(2)
  ctx.enable_only(gl.DEPTH_TEST)
  mesh.render()
  ctx.copy_framebuffer(proof,stage)
 result.use();ctx.enable_only(0)
 for i,card in enumerate(cards):card.use(i)
 post['t']=t;quad.render(vertices=3)
 return np.frombuffer(result.read(components=3,alignment=1),np.uint8).reshape(H,W,3)[::-1].copy()
if __name__=='__main__':
 start=time.time()
 if '--render' in sys.argv:
  cmd=['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}','-r','60','-i','-','-an','-vf','scale=out_color_matrix=bt709:out_range=tv,format=yuv420p','-colorspace','bt709','-color_trc','bt709','-color_primaries','bt709','-c:v','libx264','-threads','6','-preset','veryfast','-crf','14',str(D/'picture.mp4')]
  enc=sp.Popen(cmd,stdin=sp.PIPE)
  for i in range(1200):
   if any(a<i/60<b for a,b in [(0,1.),(1.,2.),(3.6,4.),(4.,5.5),(5.5,6.68),(10.18,10.5),(12.,12.35),(13.5,14.),(14.,14.6)]):
    a=render(i,-.23)
    b=render(i,.23)
    image=cv2.addWeighted(a,.5,b,.5,0)
   else:
    image=render(i)
   enc.stdin.write(image.tobytes())
   if i%60==59: print(i+1,round(time.time()-start,1),flush=True)
  enc.stdin.close();assert enc.wait()==0
 else:
  times=[.05,.75,1.1,1.7,2.25,3.42,4.05,4.76,5.24,5.58,6.12,6.9,7.48,8.55,9.58,10.19,10.72,11.46,12.65,13.74,14.75,16.55,17.78,18.85]
  frames=[]
  for t in times:
   im=render(round(t*60))
   cv2.imwrite(str(D/f'look{t}.png'),im[:,:,::-1])
   frames.append(cv2.resize(im,(400,225),interpolation=cv2.INTER_AREA))
  cv2.imwrite(str(D/'board.jpg'),np.vstack([np.hstack(frames[i:i+4]) for i in range(0,len(frames),4)])[:,:,::-1],[cv2.IMWRITE_JPEG_QUALITY,92])
  print(time.time()-start)
