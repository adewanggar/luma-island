from math import sin,cos,pi,radians,exp
import numpy as np
from scipy.interpolate import PchipInterpolator
def ease(a,b,t):
 k=min(1,max(0,(t-a)/(b-a)));return k*k*(3-2*k)
def norm(x):return x/np.linalg.norm(x)
# t, width at focal point, x, distance down panel, yaw, elevation, camera roll, shift, focal-length factor.
blocks=[
# Back lid to hinge to front. A beat of negative space precedes the dive.
[(3.,.39,0,.587,-173,77,-5,.0,3.47),(3.18,1.87,0,.672,-135,43,-7,-.088,3.21),(3.34,3.72,0,.839,-109,27,-10,-.18,3.1),(3.86,4.66,0,.886,-47,17,-6,.025,3.6),(4.36,4.16,0,.92,-12,12,-1,.004,3.6),(4.66,3.89,0,.88,12,10,2,.012,3.6),(5.02,2.57,0,.50,37,10,10,-.11,3.25),(5.45,.37,0,.046,62,21,18,2e-2,2.12),(5.5,.325,.01,.038,64,22,19,0,2.14)],
# Skim the surface.
[(5.50,.322,.01,.038,64,22,19,0,2.14),(5.86,.275,.012,.025,31,19,13,0,2.63),(6.19,.305,0,.032,11,13,5,0,3.45),(6.455,.798,0,.129,-6,11,-2,0,3.72),(6.76,.833,0,.138,-11,13,-4,0,3.68),(7.36,.818,0,.138,2,10,0,0,3.92),(7.71,.801,0,.14,8,11,2,0,3.41),(7.97,.288,.036,.22,33,21,11,0,2.73),
# Glide along the dock, macro at the focus glyph.
(8.,.267,.032,.227,33,23,11,0,2.7),(8.44,.244,-.114,.228,8,16,0,0,2.52),(8.76,.258,-.126,.225,-11,13,-3,0,2.55),(8.96,.54,-.078,.164,-24,15,-6,0,2.85),(9.25,.86,0,.133,-10,14,-3,0,3.17),(9.55,.807,0,.13,0,10,0,0,3.7),(9.93,.76,.016,.13,4,11,1,0,3.54),(10.19,.763,.011,.128,6,9,2,0,3.53),(10.42,.336,0,.038,-22,5,-8,0,2.6),(10.499,.326,0,.032,-40,6,-12,0,2.3)],
[(10.50,.31,0,.03,31,16,10,0,2.52),(10.94,.29,0,.03,10,13,4,0,3.05),(11.41,.282,0,.032,0,10,0,0,3.2),(11.93,.274,0,.031,-4,10,-2,0,3.3),(12.16,.612,0,.068,-12,14,-5,0,3.46),(12.4,.699,0,.078,-6,14,-2,0,3.92),(12.84,.655,0,.07,0,10,0,0,4.35),(13.42,.635,-.009,.067,5,11,2,0,3.2),(13.70,.696,0,.069,10,12,3,0,3.1),(13.999,3.19,0,.60,49,17,7,-.146,3.55),
# Product lockup with copy right.
(14.57,4.94,0,.87,32,13,0,-.312,4.4),(15.42,4.84,0,.84,25,12,0,-.347,4.56),(16.87,4.79,0,.84,14,11,0,-.375,4.61),(17.18,4.63,0,.84,11,10.5,0,-.386,4.6),(17.51,4.83,0,.85,0,10,0,-.42,4.71)]]
curves=[]
for block in blocks:
 b=np.array(block,float)
 b[:,1]=np.log(b[:,1])
 curves.append((b[0,0],b[-1,0],PchipInterpolator(b[:,0],b[:,1:])))
def camera(t,portrait=False):
 lo,hi,curve=next(s for s in reversed(curves) if t>=s[0])
 span,x,down,yaw,pitch,roll,shift,f=curve(min(hi,t))
 span=exp(span)
 lift=0.
 if portrait:
  # Compose for 9:16 optically, with reserved space above for type.
  full=ease(3.12,3.5,t)*(1.-ease(4.69,5.35,t))+ease(13.67,14.14,t)
  span*=1.-.28*full
  # Soften the tilt in very tight shots. Hold the foreground glyphs in the safe area.
  roll*=.94-.28*full
  shift*=1.-ease(13.4,14.,t)
  shift-=.012*ease(14.,14.5,t)
  shift+=.128*ease(4.21,4.77,t)*(1.-ease(4.95,5.27,t))
  shift+=.115*ease(14.,14.64,t)*(1.-ease(14.76,17.15,t))
  lift=-.32*ease(13.76,14.48,t)
  lift+=.067*ease(3.25,3.74,t)*(1.-ease(4.67,5.11,t))
  lift-=.025*ease(5.1,5.55,t)*(1.-ease(13.62,13.79,t))
  f+=.75*full
 yaw,pitch,roll=map(radians,(yaw,pitch,roll))
 back=np.array([sin(yaw)*cos(pitch),-cos(yaw)*cos(pitch),sin(pitch)])
 right=norm(np.cross([0,0,1],back))
 up=np.cross(back,right)
 rot=np.stack([right*cos(roll)+up*sin(roll),up*cos(roll)-right*sin(roll),back])
 angle=radians(90*(1.-ease(3.,3.93,t)))
 lid=angle+radians(80)
 look=np.array([x,cos(lid)*(1.228-down),.018+sin(lid)*(1.228-down)])
 look[1]-=.40*ease(.25,.9,down)*ease(3.15,3.84,t)
 eye=look+back*span*f*.5
 view=np.eye(4);view[:3,:3]=rot;view[:3,3]=-rot@eye
 near,far=span*.13,24.
 proj=np.array([[f,0,-shift,0],[0,f*(9/16 if portrait else 16/9),-lift,0],[0,0,-(far+near)/(far-near),-2*far*near/(far-near)],[0,0,-1,0]])
 return tuple(eye),(proj@view).T.astype('f').tobytes(),(cos(angle),sin(angle))
