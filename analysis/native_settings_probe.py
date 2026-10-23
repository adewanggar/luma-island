"""Verify Settings in isolated profiles; never change the user's startup preference."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path
u=c.windll.user32;g=c.windll.gdi32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetDlgItem.argtypes=[w.HWND,c.c_int];u.GetDlgItem.restype=w.HWND
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM];u.SendMessageW.restype=w.LPARAM
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.GetWindowDC.argtypes=[w.HWND];u.GetWindowDC.restype=w.HDC
u.PrintWindow.argtypes=[w.HWND,w.HDC,w.UINT]
g.CreateCompatibleDC.argtypes=[w.HDC];g.CreateCompatibleDC.restype=w.HDC
g.CreateCompatibleBitmap.argtypes=[w.HDC,c.c_int,c.c_int];g.CreateCompatibleBitmap.restype=w.HBITMAP
g.SelectObject.argtypes=[w.HDC,w.HANDLE];g.SelectObject.restype=w.HANDLE
g.GetDIBits.argtypes=[w.HDC,w.HBITMAP,w.UINT,w.UINT,c.c_void_p,c.c_void_p,w.UINT]
g.DeleteObject.argtypes=[w.HANDLE];g.DeleteDC.argtypes=[w.HDC];u.ReleaseDC.argtypes=[w.HWND,w.HDC]
app=Path(sys.argv[1]).resolve();root=Path(sys.argv[2]).resolve();root.mkdir(parents=True,exist_ok=True)
env={**os.environ,'LUMA_DATA':str(root),'LUMA_SYNTHETIC_INPUT':'1'}
results=[]
def windows(pid,title):
 found=[]
 @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
 def visit(h,_):
  owner=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(owner));text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
  if owner.value==pid and text.value==title:found.append(h)
  return True
 u.EnumWindows(visit,0);return found

def wait_window(pid,title):
 until=time.monotonic()+8
 while time.monotonic()<until:
  found=windows(pid,title)
  if found and (title!='Luma Settings' or u.GetDlgItem(found[0],311)):return found[0]
  time.sleep(.04)
 raise RuntimeError('Missing '+title)

def capture(hwnd,path):
 from PIL import Image
 class BI(c.Structure):_fields_=[('size',w.DWORD),('width',w.LONG),('height',w.LONG),('planes',w.WORD),('bits',w.WORD),('compression',w.DWORD),('imageSize',w.DWORD),('x',w.LONG),('y',w.LONG),('used',w.DWORD),('important',w.DWORD)]
 r=w.RECT();u.GetWindowRect(hwnd,c.byref(r));width=r.right-r.left;height=r.bottom-r.top
 dc=u.GetWindowDC(hwnd);mem=g.CreateCompatibleDC(dc);bm=g.CreateCompatibleBitmap(dc,width,height);old=g.SelectObject(mem,bm)
 try:
  assert u.PrintWindow(hwnd,mem,2)
  bi=BI(40,width,-height,1,32,0,0,0,0,0,0);buf=c.create_string_buffer(width*height*4);g.SelectObject(mem,old)
  assert g.GetDIBits(dc,bm,0,height,buf,c.byref(bi),0)
  Image.frombuffer('RGB',(width,height),buf,'raw','BGRX',0,1).save(path)
 finally:g.SelectObject(mem,old);g.DeleteObject(bm);g.DeleteDC(mem);u.ReleaseDC(hwnd,dc)

def check(hwnd,id):return u.SendMessageW(u.GetDlgItem(hwnd,id),0xf0,0,0)
def set_check(hwnd,id,on):u.SendMessageW(u.GetDlgItem(hwnd,id),0xf1,on,0)
def launcher():
 p=subprocess.Popen([str(app),'--settings'],env=env);assert p.wait(timeout=8)==0

p=subprocess.Popen([str(app),'--settings'],env=env)
try:
 h=wait_window(p.pid,'Luma Settings');main=wait_window(p.pid,'Luma')
 capture(h,root/'settings.png')
 results.append('PASS cold --settings launch opens the native Settings window')
 initial_startup=check(h,301)
 for id in [302,304,305,306,307,312]:set_check(h,id,0)
 set_check(h,303,1);u.SendMessageW(u.GetDlgItem(h,308),0x14e,3,0)
 u.SendMessageW(h,0x111,311,0)
 state=json.loads((root/'state.json').read_text(encoding='utf-8'))
 assert not state['ContextAware'] and not state['Mascot'] and state['Minimal'] and not state['NetworkNotifications'] and not state['DeviceNotifications'] and not state['WaterReminders']
 clip=json.loads((root/'clipboard/history.json').read_text(encoding='utf-8'));assert clip['Enabled']==False and clip['RetentionHours']==720
 assert check(h,301)==initial_startup
 results.append('PASS Save persists notch, notification and clipboard preferences')
 launcher();assert windows(p.pid,'Luma Settings')==[h]
 results.append('PASS repeated --settings launch reuses the same instance and window')
 set_check(h,302,1);u.PostMessageW(h,0x10,0,0);time.sleep(.15)
 launcher();h=wait_window(p.pid,'Luma Settings');assert check(h,302)==0
 results.append('PASS Close discards unsaved changes and Settings can reopen')
 # Confirm a second isolated profile cannot redirect the first profile launcher.
 env2={**env,'LUMA_DATA':str(root/'other')}
 other=subprocess.Popen([str(app),'--settings'],env=env2)
 try:
  second=wait_window(other.pid,'Luma Settings');launcher();assert windows(p.pid,'Luma Settings')==[h] and windows(other.pid,'Luma Settings')==[second]
  results.append('PASS settings activation stays inside the requested data profile')
 finally:
  for hwnd in windows(other.pid,'Luma'):u.PostMessageW(hwnd,0x10,0,0)
  other.wait(timeout=8)
 u.PostMessageW(main,0x10,0,0);assert p.wait(timeout=8)==0
 p=subprocess.Popen([str(app),'--settings'],env=env);h=wait_window(p.pid,'Luma Settings');assert check(h,302)==0 and check(h,303)==1 and check(h,305)==0
 results.append('PASS saved preferences survive application restart')
finally:
 for hwnd in windows(p.pid,'Luma'):u.PostMessageW(hwnd,0x10,0,0)
 try:p.wait(timeout=8)
 except subprocess.TimeoutExpired:p.kill();p.wait();raise
(root/'settings-test-results.txt').write_text('\n'.join(results),encoding='utf-8')
print('\n'.join(results))
