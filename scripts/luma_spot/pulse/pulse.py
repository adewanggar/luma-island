"""Pulse / Luma. Render the camera, optical effects and type. See README.md."""
from pathlib import Path
import sys, os, subprocess, time, argparse
S=Path(__file__).resolve().parent
D=S.parents[2]/'analysis/luma-pulse-120'
sys.path.insert(0,str(D/'lib'))
sys.path.insert(0,str(D.parent/'luma-ad-120/lib'))
import moderngl as gl
import numpy as np
import cv2
from PIL import Image,ImageFont,ImageDraw
from lens import camera
from type_assets import keys_image,desktop

SIZE={'board':(960,540),'tall':(540,960),'vertical':(1080,1920),'hd':(1920,1080),'uhd':(3840,2160)}
FS="""#version 330
out vec2 uv;
void main(){
 vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);
 gl_Position=vec4(p*2.-1.,0.,1.);uv=vec2(p.x,1.-p.y);
}"""
DOWN="""#version 330
in vec2 uv;
out vec4 color;
uniform sampler2D source;
uniform vec2 delta;
void main(){
 vec2 p=vec2(uv.x,1.-uv.y),u=delta;
 vec4 s=texture(source,p)*.28;
 s+=.135*(texture(source,p+u.xy)+texture(source,p-u.xy)+texture(source,p+vec2(u.x,-u.y))+texture(source,p+vec2(-u.x,u.y)));
 s+=.045*(texture(source,p+vec2(2.*u.x,0.))+texture(source,p-vec2(2.*u.x,0.))+texture(source,p+vec2(0.,2.*u.y))+texture(source,p-vec2(0.,2.*u.y)));
 color=s;
}"""
def shader(file):
 return (S/file).read_text(encoding='utf-8-sig').replace('#include <light>',(S/'light.glsl').read_text(encoding='utf-8-sig'))

def title_frame(scene):
 im=Image.new('L',(3840,2160));pen=ImageDraw.Draw(im)
 def text(center,baseline,word,sz,weight,tracking=0):
  file=Path(os.environ['LOCALAPPDATA'])/'Microsoft/Windows/Fonts/Montserrat-VariableFont_wght.ttf'
  if file.exists():
   font=ImageFont.truetype(str(file),sz*2)
   font.set_variation_by_axes([weight])
  else:font=ImageFont.truetype('C:/Windows/Fonts/'+('seguisb' if weight>500 else 'segoeui')+'.ttf',sz*2)
  width=font.getlength(word)+tracking*2*(len(word)-1)
  for i,ch in enumerate(word):
   x=2*center-width*.5+font.getlength(word[:i+1])-font.getlength(ch)+tracking*2*i
   pen.text((x,2*baseline),ch,anchor='ls',font=font,fill=255)
 if scene=='beats':
  for i,word in enumerate(['Luma','Putar.','Fokus.','Rehat.']):
   text(960,208+258*i,word,143,620,-7.2)
 elif scene=='names':
  text(1043,563,'Luma',164,615,-9)
  text(960,660,'Notch untuk Windows',43,480,-1)
 elif scene=='claim':
  # A single Windows Task Manager reading supplied by the project owner.
  text(1308,551,'13,9',219,570,-10)
  text(1614,550,'MB',109,530,-5)
 elif scene=='caption':
  text(1424,654,'RAM saat idle',56,545,-1.8)
 return im

class Film:
 def __init__(self,size):
  self.w,self.h=size
  self.ctx=c=gl.create_standalone_context(require=330)
  print(c.info['GL_RENDERER'],size,flush=True)
  def fullscreen(code):
   p=c.program(vertex_shader=FS,fragment_shader=code)
   return p,c.vertex_array(p,[])
  self.intro,self.hook=fullscreen(shader('overture.frag'))
  self.intro['ratio']=self.w/self.h
  self.down,self.filter=fullscreen(DOWN)
  self.down['source']=0
  self.end,self.post=fullscreen(shader('finish.frag'))
  self.end['ratio']=self.w/self.h
  self.obj=g=c.program(vertex_shader=shader('studio.vert'),fragment_shader=shader('studio.frag'))
  self.mesh=c.vertex_array(g,[(c.buffer((D/'device.bin').read_bytes()),'3f 3f 1f','point','norm','surface')])
  g['base']=int((D/'lid.txt').read_text())
  g['desk']=1;g['icons']=0;g['legends']=2
  self.scene=c.texture(size,4,dtype='f2')
  self.full=c.framebuffer([self.scene])
  ms=4 if self.w<=1920 else 2
  self.stage=c.framebuffer([c.renderbuffer(size,samples=ms,dtype='f2')],c.depth_renderbuffer(size,samples=ms))
  self.final=c.simple_framebuffer(size,components=4)
  self.blur=[]
  for k in [4,12,36]:
   tex=c.texture((self.w//k,self.h//k),4,dtype='f2')
   self.blur.append((tex,c.framebuffer([tex])))
  def bitmap(im):
   tex=c.texture(im.size,len(im.getbands()),im.tobytes());tex.build_mipmaps()
   return tex
  self.texture=c.texture((3840,1600),4)
  self.texture.swizzle='BGRA'
  self.texture.filter=(gl.LINEAR,gl.LINEAR)
  self.textures=[self.texture,bitmap(desktop()),bitmap(keys_image())]
  self.output=[self.scene,self.blur[1][0],self.blur[2][0]]+[bitmap(title_frame(name)) for name in ('names','claim','caption','beats')]
  for tex in self.textures+self.output+[self.blur[0][0]]:tex.repeat_x=tex.repeat_y=False
  for idx,key in enumerate(['shot','soft1','soft2','names','claim','caption','beats']):self.end[key]=idx
  self.last=-1
 def draw(self,t,frame):
  c=self.ctx
  c.enable_only(0)
  if t<3:
   self.full.use();self.intro['t']=t;self.hook.render(vertices=3)
  elif t<17.5:
   self.stage.use();self.stage.clear(0.,0.,0.,0.,depth=1.)
   g=self.obj
   idx=0 if frame<198 else 315 if 251<frame<315 else min(945,frame)
   if idx!=self.last:
    directory='dock' if 463<=idx<564 and (D/'dock'/f'{idx:04}.png').exists() else 'frames'
    im=cv2.imread(str(D/directory/f'{idx:04}.png'),-1)
    assert im is not None and im.shape==(1600,3840,4),idx
    self.texture.write(im)
    self.last=idx
   for idx,tex in enumerate(self.textures):tex.use(idx)
   eye,mvp,hinge=camera(t,self.h>self.w)
   g['matrix'].write(mvp)
   g['eye']=eye;g['hinge']=hinge;g['t']=t
   c.enable_only(gl.DEPTH_TEST)
   if t>=14:
    g['mirror']=1.;self.mesh.render()
   g['mirror']=0.;self.mesh.render()
   c.copy_framebuffer(self.full,self.stage)
   c.enable_only(0)
  if t<17.5:
   prev=self.scene
   for i,(tex,fb) in enumerate(self.blur):
    fb.use();prev.use(0)
    self.down['delta']=(.57/tex.width,.57/tex.height)
    self.filter.render(vertices=3)
    prev=tex
  self.final.use()
  for idx,tex in enumerate(self.output):tex.use(idx)
  self.end['t']=t;self.post.render(vertices=3)
  return np.frombuffer(self.final.read(components=4,alignment=1),np.uint8).reshape(self.h,self.w,4)
 def export(self,start,stop,name):
  args=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgba','-s',f'{self.w}x{self.h}','-r','60','-i','-','-vf','vflip,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p','-colorspace','bt709','-color_trc','bt709','-color_primaries','bt709','-an','-c:v','h264_nvenc','-preset','p5','-tune','hq','-rc','vbr','-b:v','0','-cq','15','-g','120','-bf','3','-movflags','+faststart',str(D/(name+'.mp4'))]
  proc=subprocess.Popen(args,stdin=subprocess.PIPE)
  origin=time.time()
  try:
   for i in range(start,stop):
    t=i/60.
    if any(a<t<b for a,b in [(0,.29),(.75,.94),(1.5,1.86),(3.,3.86),(4.88,5.61),(6.21,6.51),(7.75,7.985),(8.,8.41),(8.77,9.16),(10.2,10.49),(12.,12.24),(13.7,14.),(14.,14.43)]):
     frame=cv2.addWeighted(self.draw(t-.0042,i),.5,self.draw(t+.0042,i),.5,0)
    else:frame=self.draw(t,i)
    proc.stdin.write(frame)
    if (i+1-start)%30==0:print(name,i+1,round(time.time()-origin,1),flush=True)
  finally:
   proc.stdin.close();rc=proc.wait()
  if rc:raise RuntimeError(f'encoder exited {rc}')
 def board(self,stamps,name):
  pics=[]
  for t in stamps:
   pix=cv2.cvtColor(self.draw(t,round(t*60))[::-1],cv2.COLOR_RGBA2BGR)
   cv2.imwrite(str(D/f'{name}-{t}.jpg'),pix,[cv2.IMWRITE_JPEG_QUALITY,96])
   pics.append(cv2.resize(pix,(216,384) if self.h>self.w else (384,216),interpolation=cv2.INTER_AREA))
  while len(pics)%4:pics.append(np.zeros_like(pics[0]))
  cv2.imwrite(str(D/f'{name}.jpg'),np.vstack([np.hstack(pics[i:i+4]) for i in range(0,len(pics),4)]),[cv2.IMWRITE_JPEG_QUALITY,95])
if __name__=='__main__':
 p=argparse.ArgumentParser()
 p.add_argument('--render',nargs=2,type=int)
 p.add_argument('--size',default='board',choices=SIZE)
 p.add_argument('--name',default='look')
 p.add_argument('--frames',nargs='+',type=float)
 a=p.parse_args()
 f=Film(SIZE[a.size])
 if a.render:f.export(*a.render,a.name)
 else:f.board(a.frames or [.1,.6,.88,1.32,1.61,2.15,2.55,2.93,3.1,3.45,3.93,4.44,4.91,5.31,5.74,6.78,7.43,8.07,8.54,8.89,9.55,10.59,11.76,12.63,13.45,14.35,15.23,16.95,17.76,18.43,19.,19.72],a.name)
