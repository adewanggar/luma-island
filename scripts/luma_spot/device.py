# Blender 5.x, run via --background --factory-startup. No live scene changes.
import bpy, math, sys, numpy as np
from pathlib import Path
from mathutils import Matrix
bpy.ops.wm.read_factory_settings(use_empty=True)
folder=Path(sys.argv[-1])
layers=['Alloy','Chamfer','Onyx','Display','Keys','Trackpad','Edge','Lens','Rubber']
colors=[(.12,.14,.19),(.48,.49,.56),(.006,.007,.012),(.035,.2,.3),(.017,.019,.025),(.085,.098,.13),(.24,.29,.37),(.04,.05,.1),(.012,.013,.016)]
mats=[]
for name,c in zip(layers,colors):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.metallic=.72 if name in ('Alloy','Chamfer','Edge') else .1;m.roughness=.24
 mats.append(m)
hinge=Matrix.Translation((0,0,.018))@Matrix.Rotation(math.radians(80),4,'X')
cache={}
def box(name,mat,center,size,r,b,lid=False,seg=9):
 x,y,z=[v/2 for v in size];r=min(x*.99,y*.99,r)
 k=(mat,size,r,b,seg)
 if k not in cache:
  pts=[]
  for i,(sx,sy) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)]):
   for j in range(seg+1):
    a=math.pi*.5*(i+j/seg)
    pts.append(((x-r)*sx+r*math.cos(a),(y-r)*sy+r*math.sin(a)))
  n=len(pts)
  v=[(u,w,h) for h in (-z,z) for u,w in pts]
  f=[list(reversed(range(n))),list(range(n,n*2))]+[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
  me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();me.materials.append(mats[mat]);cache[k]=me
 ob=bpy.data.objects.new(name,cache[k]);bpy.context.collection.objects.link(ob)
 ob.matrix_world=(hinge if lid else Matrix.Identity(4))@Matrix.Translation(center)
 if b:
  mod=ob.modifiers.new("Radiused edge","BEVEL");mod.width=min(z*.9,b);mod.segments=5 if seg>4 else 2;mod.limit_method='ANGLE';mod.angle_limit=1.;mod.harden_normals=True
  for p in ob.data.polygons:p.use_smooth=True
  norm=ob.modifiers.new("Machined normals","WEIGHTED_NORMAL");norm.keep_sharp=True
 return ob
box('Display shell',0,(0,.625,-.022),(2,1.25,.033),.043,.009,True,24)
box('Bright cut',1,(0,.625,-.006),(1.997,1.247,.004),.042,.0016,True,24)
box('Glass',2,(0,.625,-.003),(1.992,1.242,.006),.04,.0018,True,24)
box('Panel',3,(0,.637,.0005),(1.958,1.182,.001),.023,0,True,28)
box('Hinge',2,(0,0,.001),(1.67,.061,.053),.025,.017)
box('Undertray',0,(0,-.637,-.056),(1.992,1.316,.069),.062,.025)
box('Perimeter',1,(0,-.637,-.022),(2,1.32,.008),.064,.003)
box('Deck',0,(0,-.637,-.012),(1.998,1.318,.022),.063,.004)
box('Keyboard recess',8,(0,-.448,0),(1.714,.71,.006),.024,.002)
box('Glass pad surround',2,(0,-1.043,0),(.76,.405,.005),.027,.001)
box('Trackpad',5,(0,-1.043,.002),(.752,.396,.005),.023,.001)
box('Front notch',2,(0,-1.291,-.007),(.31,.014,.014),.006,.002)
for side in [-1,1]:
 for j in range(5):
  box("Speaker",8,(side*(.896+j*.009),-.455,.0001),(.003,.596,.002),.001,0,seg=2)
 for i in range(2):
  box("Connector",2,(side*.999,-.23-i*.155,-.039),(.005,.075,.023),.002,.002,seg=2)
rows=[[1]*15,[1]*13+[2],[1.5]+[1]*12+[1.5],[1.8]+[1]*11+[2.2],[2.3]+[1]*10+[2.7],[1,1,1.25,1.25,5.5,1.25,1,1,1,0.75]]
for row,keys in enumerate(rows):
 x=-.836
 for j,w in enumerate(keys):
  dx=1.672*w/sum(keys)
  box(f'Key {row+1}.{j+1}',4,(x+dx*.5,-.163-row*.115,.011),(dx-.009,.087 if row==0 else .104,.021),.012,.004,seg=4)
  x+=dx
bpy.context.view_layer.update()
dg=bpy.context.evaluated_depsgraph_get()
data=[]
for ob in bpy.context.scene.objects:
 obj=ob.evaluated_get(dg)
 me=obj.to_mesh()
 me.calc_loop_triangles()
 V=np.empty(len(me.vertices)*3,np.float32);me.vertices.foreach_get('co',V)
 N=np.empty(len(me.loops)*3,np.float32);me.corner_normals.foreach_get('vector',N)
 tris=np.empty(len(me.loop_triangles)*3,np.int32); me.loop_triangles.foreach_get('loops',tris)
 idx=np.empty(len(me.loops),np.int32);me.loops.foreach_get('vertex_index',idx)
 m=np.array(obj.matrix_world)
 v=V.reshape(-1,3)[idx[tris]]@m[:3,:3].T+m[:3,3]
 n=N.reshape(-1,3)[tris]@m[:3,:3].T
 data.append(np.c_[v,n,np.full(len(v),layers.index(me.materials[0].name))])
 obj.to_mesh_clear()
mesh=np.concatenate(data).astype('f')
mesh.tofile(folder/'device.bin')
print("Laptop triangles",len(mesh)//3)
bpy.ops.wm.save_as_mainfile(filepath=str(folder/'Luma-studio.blend'))
