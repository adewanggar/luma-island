"""Blender 5.x. Build a studio notebook in a dedicated background process.
Run with --background --factory-startup --python machine.py -- OUTPUT_DIR .
The split at lid.txt is a vertex offset, not a byte or triangle count.
"""
import bpy, sys, math, numpy as np
from math import sin,cos,pi,radians
from mathutils import Matrix
from pathlib import Path
if not bpy.app.background:
    raise RuntimeError('Run in a separate background Blender process')
bpy.ops.wm.read_factory_settings(use_empty=True)
out=Path(sys.argv[-1]).resolve()
out.mkdir(parents=True,exist_ok=True)
bpy.context.preferences.filepaths.save_version=0
layers=['Alloy','Chamfer','Onyx','Display','Keys','Trackpad','Mint enamel','Lens','Rubber']
colors=[(.119,.132,.158),(.49,.52,.59),(.004,.005,.008),(.035,.2,.3),(.015,.017,.022),(.085,.096,.127),(.42,1.,.82),(.017,.036,.065),(.005,.006,.008)]
materials=[]
for i,(label,color) in enumerate(zip(layers,colors)):
    mat=bpy.data.materials.new(label)
    mat.diffuse_color=(*color,1)
    mat.metallic=[.81,.92,.22,0,.08,.24,.2,.5,0][i]
    mat.roughness=[.32,.135,.065,.125,.39,.43,.2,.073,.79][i]
    materials.append(mat)
scene=bpy.context.scene
groups=[]
for label in ['01 · CNC unibody','02 · Display assembly']:
    c=bpy.data.collections.new(label)
    scene.collection.children.link(c)
    groups.append(c)
pivot=Matrix.Translation((0,0,.018))
lid_origin=pivot@Matrix.Rotation(radians(80),4,'X')
lid=bpy.data.objects.new('Display pivot • X',None)
lid.empty_display_type='PLAIN_AXES'
lid.empty_display_size=.09
lid.matrix_world=lid_origin
groups[1].objects.link(lid)
flip=Matrix.Rotation(pi,4,'X')
side_axis=Matrix(((0,0,1,0),(1,0,0,0),(0,1,0,0),(0,0,0,1)))
objects=[[],[]]

def rounded(w,h,r,n,front=False):
    x=w/2; y=h/2
    r=min(r,x*.999,y*.999)
    pts=[]
    for i,(sx,sy) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))):
        for j in range(n+1):
            a=pi*.5*(i+j/n);c,s=cos(a),sin(a)
            pts.append((sx*(x-r)+r*c,sy*(y-r)+r*s,c,s))
        if front and i==2:
            pts.extend((u,-y,0,-1) for u in scoop_x)
    return pts

def oval(w,h,n):
    pts=[]
    for i in range(n):
        a=2*pi*i/n; c,s=cos(a),sin(a); mag=math.hypot(c/w,s/h)
        pts.append((w*.5*c,h*.5*s,c/w/mag,s/h/mag))
    return pts

def mesh(label,verts,faces,normals,slots):
    me=bpy.data.meshes.new(label)
    me.from_pydata(verts,[],faces)
    for mat in materials: me.materials.append(mat)
    me.polygons.foreach_set('material_index',np.asarray(slots,dtype='i'))
    me.polygons.foreach_set('use_smooth',np.ones(len(slots),dtype=bool))
    me.update()
    me.normals_split_custom_set(normals)
    return me

def instance(me,center=(0,0,0),screen=False,orient=None,name=None):
    ob=bpy.data.objects.new(name or me.name,me)
    groups[int(screen)].objects.link(ob)
    if screen: ob.parent=lid
    ob.matrix_local=Matrix.Translation(center)@(orient if orient is not None else Matrix.Identity(4))
    objects[int(screen)].append(ob)
    return ob

# Loft a series of explicit machining profiles. Per-corner split normals keep
# tangent joins smooth while preserving transitions to the flat polished lands.
def loft(label,profiles,n=8,start=0,end=0,front=False):
    V=[]; F=[]; N=[]; M=[]
    for k,(w,h,r,z,tilt,material) in enumerate(profiles):
        points=oval(w,h,n) if r is None else rounded(w,h,r,n,front)
        L=len(points);base=len(V)
        normals=[]
        for x,y,nx,ny in points:
            a=radians(tilt)
            u=nx*sin(a);v=ny*sin(a);s=cos(a);zz=z
            if front and y<-.60 and abs(x)<.225 and z>=-.017:
                m=max(0.,min(1.,(.21-abs(x))/.087))
                g=m*m*(3-2*m)
                t=min(1.,max(0.,(-y-.631)/.024))
                d=t*t*(3-2*t)
                zz-=.014*g*d
                u-=math.copysign(.014*d*6*m*(1-m)*s/.087,x)
                v-=.014*g*6*t*(1-t)*s/.024
            mag=math.sqrt(u*u+v*v+s*s)
            V.append((x,y,zz));normals.append((u/mag,v/mag,s/mag))
        if k==0:
            if start is not None:
                F.append(tuple(range(L-1,-1,-1)));M.append(start);N.extend([(0,0,-1)]*L)
        else:
            for i in range(L):
                j=(i+1)%L
                if front and z==-.017 and abs(points[i][1]-points[j][1])>1.1:
                    continue
                F.append((base-L+i,base-L+j,base+j,base+i));M.append(material)
                N.extend((prev[i],prev[j],normals[j],normals[i]))
        prev=normals
    if end is not None:
        F.append(tuple(range(base,base+L)));M.append(end);N.extend([(0,0,1)]*L)
    return mesh(label,V,F,N,M)

def slab(name,mat,p,w,h,r,depth,b=.001,screen=False,orient=None,n=6):
    z=depth*.5
    b=min(b,z*.88)
    profiles=[]
    for angle in [180,138,90,89.99,44,0]:
        step=sin(radians(angle))
        inset=b*(1-step)
        profiles.append((w-2*inset,h-2*inset,None if r is None else r-inset,(-1 if angle>=90 else 1)*(z-b)+b*cos(radians(angle)),angle,mat))
    return instance(loft(name,profiles,n,mat,mat),p,screen,orient)

# Inner relief tapers smoothly across the front lip over 14 mm.
scoop_x=[-u for u in np.linspace(.21,.123,17)]+[0.]+list(np.linspace(.123,.21,17))
profile=[
 (1.931,1.251,.044,-.085,176,0),
 (1.959,1.279,.047,-.083,160,0),
 (1.979,1.299,.050,-.079,143,0),
 (1.991,1.311,.052,-.073,126,0),
 (1.998,1.318,.054,-.066,107,0),
 (2.,1.320,.055,-.060,90,0),
 (2.,1.320,.055,-.017,90,0),
 (2.,1.320,.055,-.004,89,0),
 (1.9995,1.3195,.05475,-.0033,65,0),
 (1.9955,1.3155,.05275,-.0013,43,1),
 (1.9935,1.3135,.05175,-.001,0,0)]
for j in range(10):
    d=.655-.024*j/9
    profile.append((.67+2*d,2*d,d-.602,-.001,0,0))
instance(loft('Anodized billet • sculpted thumb cutout',profile,17,0,0,True),(0,-.637,0))
# Trackpad perimeter, lightly chamfered, fine shadow reveal.
slab('Trackpad · reveal',8,(0,-1.040,-.00084),.765,.405,.026,.0014,.00035,n=12)
slab('Trackpad · cut glass',5,(0,-1.040,.00012),.756,.396,.022,.0017,.00054,n=14)
slab('Keyboard · gasket',8,(0,-.448,-.00086),1.711,.712,.023,.0023,.0009,n=10)
# Recessed, subtly dished keycaps. Coordinates match the 1.20 key legend atlas.
rows=[[1]*15,[1]*13+[2],[1.5]+[1]*12+[1.5],[1.8]+[1]*11+[2.2],[2.3]+[1]*10+[2.7],[1,1,1.25,1.25,5.5,1.25,1,1,1,0.75]]
keymeshes={}
for row,keys in enumerate(rows):
    x=-.836
    for j,unit in enumerate(keys):
        dx=1.672*unit/sum(keys)
        w=dx-.009;h=.086 if row==0 else .104
        if (w,h) not in keymeshes:
            p=[(w,h,.011,.0001,90,8),
               (w-.002,h-.002,.011,.0072,81,8),
               (w-.0034,h-.0034,.010,.0093,58,4),
               (w-.0064,h-.0064,.009,.0109,33,4),
               (w-.011,h-.011,.008,.0116,2,4),
               (w-.015,h-.015,.008,.0115,-5.8,4),
               ((w-.015)*.68,(h-.015)*.68,.006,.01046,-3.4,4),
               ((w-.015)*.30,(h-.015)*.30,.004,.0098,-.7,4)]
            keymeshes[(w,h)]=loft('Sculpted keycap',p,4,None,4)
        instance(keymeshes[(w,h)],(x+dx*.5,-.163-row*.115,0),name='Key %02d.%02d'%(row+1,j+1))
        x+=dx
# Diamond-drilled speaker pattern, grouped in two compact meshes.
for sign in (-1,1):
    V=[];F=[];N=[];M=[]
    for col in range(8):
        for i in range(60-col%2):
            x=sign*(.878+.0093*col);y=-.445+(i-29.5+col%2*.5)*.01045
            o=len(V)
            for d,z in [(.006,-.00086),(.00476,-.00042)]:
                for u,v,c,s in oval(d,d,8):V.append((x+u,y+v,z))
            for k in range(8):
                j=(k+1)%8
                F.append((o+k,o+j,o+8+j,o+8+k));N.extend([(0.,0.,1.)]*4);M.append(5)
            F.append(tuple(range(o+8,o+16)));N.extend([(0,0,1)]*8);M.append(8)
    instance(mesh('Speaker · laser perforations',V,F,N,M))
# Side ports are actual recessed wall openings with bezels, cavities and tongues.
def wall_cell(side,axis,spec,low,high):
    point,w,h,r,kind=spec
    center=(side,point,-.0385)
    width=high-low
    shift=side*((high+low)*.5-point)
    steps=12
    V=[];F=[];M=[];N=[]
    for i,(sx,sy) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))):
        for j in range(steps+1):
            t=j/steps if i%2==0 else 1-j/steps
            V.append((shift+sx*width*.5*min(1,1.55-1.10*t),sy*.0215*min(1,.45+1.10*t),0))
    L=len(V)
    prev=[(0,0,1)]*L
    for grow,z,tilt,m in [(.003,0,0,0),(.001,-.00042,42,0),(0,-.00127,58,1),(-.00042,-.0022,90,2),(-.0006,-.011,90,8)]:
        new=[]
        base=len(V)
        for x,y,c,s in rounded(w+2*grow,h+2*grow,r+grow,steps):
            V.append((x,y,z))
            new.append((-c*sin(radians(tilt)),-s*sin(radians(tilt)),cos(radians(tilt))))
        for i in range(L):
            j=(i+1)%L
            F.append((base-L+i,base-L+j,base+j,base+i));M.append(m)
            N.extend((prev[i],prev[j],new[j],new[i]))
        prev=new
    F.append(tuple(range(base,base+L)));M.append(8);N.extend([(0,0,1)]*L)
    instance(mesh(kind+' · milled wall',V,F,N,M),center,False,axis)
    if kind=='USB-C':
        slab(kind+' · inner tongue',5,(side*.9935,point,-.0385),.036,.005,.00185,.010,.0007,False,axis)
    if kind=='USB-A':
        slab(kind+' · inner tongue',2,(side*.9935,point,-.043),.065,.008,.00185,.010,.0007,False,axis)

for side,ports in [(-1,[(-.219,.055,.019,.0094,'USB-C'),(-.333,.055,.019,.0094,'USB-C'),(-.47,.024,.024,.012,'Audio')]),
                   (1,[(-.235,.076,.029,.003,'USB-A'),(-.381,.055,.019,.0094,'USB-C'),(-.578,.146,.012,.0035,'Card reader')])]:
    axis=side_axis if side==1 else Matrix.Rotation(pi,4,'Z')@side_axis
    for i,spec in enumerate(ports):
        low=-1.242 if i==len(ports)-1 else (spec[0]+ports[i+1][0])*.5
        high=-.032 if not i else (ports[i-1][0]+spec[0])*.5
        wall_cell(side,axis,spec,low,high)
# A central rolling hinge and two brushed bearing collars.
def barrel(label,x,w,r,mat):
    p=[(r*1.9,r*1.9,None,-w/2,180,mat),(r*2,r*2,None,-w/2+.00085,90,mat),
       (r*2,r*2,None,w/2-.00085,90,mat),(r*1.9,r*1.9,None,w/2,0,mat)]
    instance(loft(label,p,48,mat,mat),(x,0,.018),False,side_axis)
barrel('Hinge · spine',0,1.30,.0208,2)
for side in [-1,1]:
    barrel('Hinge · journal',side*.734,.165,.0215,0)
    barrel('Hinge · radial cut',side*.653,.004,.022,1)
    barrel('Hinge · cap',side*.822,.008,.021,8)
    slab('Hinge · bracket',0,(side*.738,.001,.003),.169,.05,.009,.015,.003)
    for y in [-.14,-1.158]:
        slab('Feet · graphite',8,(side*.795,y,-.0875),.228,.054,.026,.009,.003,n=11)
    for y in [-.243,-.62,-1.06]:
        slab('Torx · collar',5,(side*.919,y,-.0854),.020,.020,None,.0016,.0004,False,flip,n=16)
        slab('Torx · socket',8,(side*.919,y,-.0863),.008,.008,None,.00065,.00017,False,flip,n=6)
for j in range(-38,39):
    slab('Intake · slot',8,(j*.018,-.147,-.08513),.0078,.084,.0038,.00076,.00023,False,flip,n=3)
# Display machined profile, black inset, glass land and single emissive face.
profiles=[
    (1.955,1.205,.038,-.0385,179.99,0),
    (1.975,1.225,.040,-.0378,168,0),
    (1.989,1.239,.042,-.0353,151,0),
    (1.997,1.247,.0425,-.0319,127,0),
    (2.,1.25,.043,-.0276,90,0),
    (2.,1.25,.043,-.009,90,0),
    (1.9992,1.2492,.0426,-.0078,59,0),
    (1.9952,1.2452,.0406,-.0058,45,1),
    (1.9932,1.2432,.0396,-.0054,0,0),
    (1.990,1.24,.038,-.0054,0,8)]
instance(loft('Cover · spun aluminium',profiles,23,0,8),(0,.625,0),True)
slab('Cover · glazing',2,(0,.625,-.00275),1.989,1.239,.038,.0055,.00138,True,n=24)
panel=rounded(1.958,1.182,.023,30)
instance(mesh('Luma · pixel surface',[(x,y,.001) for x,y,_,_ in panel],[tuple(range(len(panel)))],[(0,0,1)]*len(panel),[3]),(0,.637,0),True)
# Low-profile camera lens with nested dark annuli and sapphire convex optics.
def disc(name,mat,x,y,z,w,h,back=False):
    instance(loft(name,[(w,h,None,z,0,mat)],48,None,mat),(x,y,0),True,flip if back else None)
def optic(x,y,r,z,name):
    p=[(r*2,r*2,None,.00005,45,2),(r*1.88,r*1.88,None,z*.38,22,2),
       (r*1.7,r*1.7,None,z*.51,0,5),(r*1.45,r*1.45,None,z*.48,-7,8),
       (r*1.23,r*1.23,None,z*.31,-26,2),(r*1.02,r*1.02,None,z*.28,-3,8),
       (r*.98,r*.98,None,z*.31,31,7),(r*.78,r*.78,None,z*.69,22,7),
       (r*.41,r*.41,None,z*.94,12,7),(r*.16,r*.16,None,z,0,7)]
    instance(loft(name,p,56,None,7),(x,y,0),True)
optic(0,1.23635,.00585,.00132,'Webcam · sapphire stack')
optic(-.021,1.23635,.00224,.00072,'Ambient sensor')
disc('Camera · pinhole',8,.021,1.23635,.0003,.003,.003)
for sign in [-1,1]:
    disc('Mic array',8,.064*sign,1.23635,.0003,.00265,.00265)
    disc('Luma · logo recess',2,.035*sign,.643,.03865,.034,.059,True)
    disc('Luma · mint inlay',6,.035*sign,.643,.03905,.031,.056,True)

# Export Blender split normals and final triangles grouped by their moving part.
bpy.context.view_layer.update()
chunks=[]
for part,obs in enumerate(objects):
    if part: split=sum(len(x) for x in chunks)
    for ob in obs:
        me=ob.data
        me.calc_loop_triangles()
        v=np.empty(len(me.vertices)*3,np.float32);me.vertices.foreach_get('co',v)
        n=np.empty(len(me.loops)*3,np.float32);me.corner_normals.foreach_get('vector',n)
        t=np.empty(len(me.loop_triangles)*3,np.int32);me.loop_triangles.foreach_get('loops',t)
        idx=np.empty(len(me.loops),np.int32);me.loops.foreach_get('vertex_index',idx)
        ids=np.empty(len(me.loop_triangles),np.int32);me.loop_triangles.foreach_get('material_index',ids)
        matrix=np.array(ob.matrix_world)
        pts=v.reshape(-1,3)[idx[t]]@matrix[:3,:3].T+matrix[:3,3]
        norm=n.reshape(-1,3)[t]@matrix[:3,:3].T
        chunks.append(np.c_[pts,norm,np.repeat(ids,3)])
data=np.concatenate(chunks).astype('<f4')
assert len(data)%3==0 and split%3==0 and np.isfinite(data).all()
assert len(data)<450000 and np.all(abs(np.linalg.norm(data[:,3:6],axis=1)-1)<1e-4)
assert set(data[:,6])==set(range(9))
assert not np.any(data[:split,6]==3)
uv=data[data[:,6]==3,:3]
assert np.allclose(uv[:,0].min(),-.979)
assert np.allclose((uv@[0,.17364818,.98480775]).max(),1.228+.018*.98480775)
assert np.allclose((uv@[0,.17364818,.98480775]).min(),.046+.018*.98480775)
triangle=data[:,:3].reshape((-1,3,3))
area=np.linalg.norm(np.cross(triangle[:,1]-triangle[:,0],triangle[:,2]-triangle[:,0]),axis=1)/2
assert area.min()>0
print("Base vertices",split,"Lid vertices",len(data)-split,"Total triangles",len(data)//3)
print("Areas",area.min(),area.max(),"bounds",data[:,:3].min(0),data[:,:3].max(0))
data.tofile(out/'device.bin')
(out/'lid.txt').write_text(str(split),encoding='ascii')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'Luma-Pulse.blend'))
