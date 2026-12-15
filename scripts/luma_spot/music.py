"""Afterglow. Original stereo score and UI sound design at 120 BPM."""
import numpy as np, soundfile as sf
from scipy.signal import butter,sosfilt,resample_poly
from pathlib import Path
root=Path(__file__).resolve().parents[2]
D=root/'analysis/luma-ad-120'
sr=48000
R=np.random.default_rng(120)
time=lambda d:np.arange(int(sr*d))/sr
length=20*sr
bus=np.zeros((length,2))
notes=bus.copy()
room=bus.copy()
tau=2*np.pi
f=lambda n:440*2**((n-69)/12)
def add(start,x,pan=0,send=0,music=False):
 idx=int(round(start*sr));n=min(length-idx,len(x))
 if n<=0:return
 pan=np.broadcast_to(pan,len(x))
 v=np.stack((np.sqrt((1-pan)/2),np.sqrt((1+pan)/2)),axis=1)*x[:,None]
 (notes if music else bus)[idx:idx+n]+=v[:n]
 if send:room[idx:idx+n]+=v[:n]*send
def env(t,a,d,rel=.04):
 return np.minimum(1,t/a)*np.exp(-t/d)*np.minimum(1,(t[-1]-t)/rel)
def bp(x,h,l):
 return sosfilt(butter(2,[h,l],fs=sr,btype='band',output='sos'),x)
def bell(st,n,vol=.14,pan=0,d=.29):
 t=time(d*5);p=tau*t*f(n)
 x=np.sin(p+1.26*np.exp(-t/.071)*np.sin(p*2.005))+.21*np.sin(p*2.002)+.065*np.sin(p*4.01)
 x*=env(t,.003,d)
 add(st,vol*x,pan,.31,True)
 if st<17:add(st+.375,vol*.17*x,-.65*pan,.18,True)
def bass(st,n,d,v=.38):
 t=time(d);p=tau*f(n)*(t+.0018*(1-np.exp(-t/.006)))
 wave=np.sin(p)+.36*np.sin(p*2)+.17*np.sin(p*3+.2)+.065*np.sin(p*5)
 x=np.tanh(1.36*wave)*env(t,.008,.52,.038)
 add(st,x*v,0,0,True)
def pad(st,chord,d,v):
 t=time(d)
 for i,n in enumerate(chord):
  for side in [-1,1]:
   p=tau*t*f(n+side*.07)+R.random()*tau
   x=np.sin(p)+.24*np.sin(2*p)+.08*np.sin(3*p)
   x*=env(t,.155,2.15,.49)*(.89+.11*np.cos(9*t+i))
   add(st,v*x,side*.69,.22,True)
def kick(st,v=1.):
 t=time(.445)
 p=tau*(48*t+3.64*(1-np.exp(-t/.024))+.77*(1-np.exp(-t/.003)))
 x=np.tanh(1.65*np.sin(p))*env(t,.0008,.127,.05)
 x+=.1*R.normal(size=len(t))*env(t,.0003,.003)
 add(st,.79*x*v)
def hat(st,v=.07,pan=.3,open=False):
 t=time(.31 if open else .105)
 x=bp(R.standard_normal(len(t)),6700,15900)*env(t,.001,.076 if open else .023,.024)
 add(st,x*v,pan,.13)
def snap(st,v):
 t=time(.25)
 x=bp(R.standard_normal(len(t)),1200,10300)
 a=sum([np.exp(-np.maximum(t-u,0)/.007)*(t>u) for u in [0,.008,.019]])
 x*=a*.59+.48*np.exp(-t/.053)
 x+=.26*np.sin(tau*t*187)*np.exp(-t/.056)
 add(st,x*v,-.08,.28)
def air(st,d,v,pan,reverse=False):
 t=time(d);u=t/d
 n=R.normal(size=len(t))
 shape=(u**3.1)*np.minimum(1,(1-u)*23)
 x=(bp(n,340,2450)+u*bp(n,2400,10800)*.39)*shape
 if not reverse:x=x[::-1]
 add(st,v*x,pan*(2*u-1),.32)
def tick(st,n,vol,pan=0):
 t=time(.112);p=tau*f(n)*(t+.004*(1-np.exp(-t/.014)))
 x=np.sin(p)*env(t,.001,.024)+.21*bp(R.normal(size=len(t)),1250,6800)*env(t,.0002,.008)
 add(st,vol*x,pan,.23)
chords=[[57,60,64,67,71],[53,57,60,64,67],[57,60,64,67,71],[53,57,60,64,67],[50,57,60,65,69],[55,60,62,67],[52,55,59,62,67],[53,57,60,64,67],[55,59,62,64,69],[48,55,60,64,67]]
for i,chord in enumerate(chords):
 st=2*i
 pad(st,chord,2.23 if i<8 else 1.58,[.024,.025,.037,.034,.037,.019,.021,.035,.031,.028][i])
 if i in [1,2,3,4,7,8]:
  for n in chord[1:]:
   for off in [.26,.87,1.26]:
    if i==8 and off>.94:continue
    t=time(.34);p=tau*f(n+12)*t
    add(st+off,(np.sin(p)+.35*np.sin(p*2))*env(t,.006,.091)*.048,R.uniform(-.5,.5),.15,True)
for i,rootnote in enumerate([33,29,33,29,38,31,36,29,31,36]):
 if i in [0,5,6,9]:
  bass(i*2+.01,rootnote,.88,.27 if i!=6 else .18)
  if i==0:bass(.73,40,.28,.19)
  continue
 for off,jump,d,amp in [(0,0,.43,.4),(.625,12,.175,.28),(.875,7,.27,.28),(1.25,0,.29,.38),(1.76,12,.16,.27)]:
  if i==8 and off>=1.2:continue
  bass(i*2+off,rootnote+jump,d,amp)
# Main two-bar hook and its responses.
for i,seq in [(0,[(.015,76),(.39,79),(.76,83),(1.,81),(1.73,76)]),
              (2,[(0,72),(.25,76),(.645,79),(1.25,81),(1.73,79)]),
              (4,[(0,81),(.375,84),(.635,88),(1.01,86),(1.39,84),(1.76,79)]),
              (6,[(0,81),(.38,76),(.75,79),(1.25,84),(1.76,81)]),
              (8,[(0,77),(.37,81),(.625,84),(1.01,76),(1.27,74),(1.76,72)]),
              (10,[(0,74),(.5,71),(1,67)]),
              (14,[(0,81),(.375,84),(.625,88),(1.01,86),(1.375,84),(1.76,79)]),
              (16,[(0,83),(.375,86),(.75,88),(1.125,91)])]:
 for j,(off,note) in enumerate(seq):
  bell(i+off,note,.123 if j%2==0 else .091,(-1)**j*.29,.22 if i<10 or i>=14 else .32)
for i in [0,1,2,3,4,5,6,7,8,9,10,14,15,16,17,18]:
 kick(i,.57 if i in [0,1,10,17,18] else 1.)
 if i in [2,3,4,5,6,7,8,9,14,15,16]:
  if i in [3,5,7,9,15]:kick(i+.745,.58)
  snap(i+.501,.28)
  hat(i+.246,.129,-.29,True)
  hat(i+.751,.095,.33)
  for j in [.125,.64,.885]:hat(i+j,.042,R.uniform(-.55,.55))
for at in (1.,2.,4.,5.5,6.39,9.,10.5,12.,14.,17.48):
 air(at-.39,.39,.095 if at!=4 else .155,.76,True)
 air(at,.39,.093,-.5)
for i,at in enumerate([7.85,7.99,8.1,8.21,8.32,8.45]):
 tick(at,80+i,.069,.42-i*.143)
tick(9.,76,.16)
tick(10.,83,.155)
tick(10.5,81,.145)
tick(11.,84,.145)
# Match the application's own C5-G5 break signal.
chime,rate=sf.read(root/'assets/focus-complete.wav')
add(12.04,resample_poly(chime,sr,rate)*1.26,0,.36)
bell(13.25,83,.077,.42,.23)
bell(13.5,84,.09,-.22,.28)
tick(17.57,79,.18)
bell(18,72,.18,-.14,.53)
bell(18.125,79,.133,.22,.49)
bell(18.31,84,.13,.12,.38)
tick(19.115,79,.069)
t=time(20)
duck=np.ones_like(t)
for k in list(range(10))+[14,15,16,17,18]:
 duck-=.52*np.exp(-np.maximum(t-k,0.)/.095)*(t>=k)
bus+=notes*duck[:,None]
# Early reflections then a diffuse stereo tail.
for i in range(44):
 dt=.025+i*.018+R.random()*.009
 n=int(sr*dt)
 bus[n:]+=room[:-n,::(-1 if i%2 else 1)]*R.uniform(.09,.21)*np.exp(-dt/.35)
bus=np.tanh(bus*1.34)
bus*=.86/abs(bus).max()
bus*=np.minimum(1,(20-t)/.35)[:,None]
sf.write(D/'Afterglow.wav',bus,sr,subtype='PCM_24')
