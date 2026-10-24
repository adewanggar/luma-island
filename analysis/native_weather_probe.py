"""Optional live API + native city-picker workflow, isolated from the user's Luma profile."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app,root=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
root.mkdir(parents=True,exist_ok=True)
(root/'state.json').write_text(json.dumps({'Pages':[False]*8+[True],'ContextAware':False,'Mascot':False,'Expressions':False,'WaterReminders':False,'LauncherEnabled':False}),encoding='utf-8')
env={**os.environ,'LUMA_DATA':str(root),'LUMA_SYNTHETIC_INPUT':'1','LUMA_TEST_WEATHER':'1'}
u=c.windll.user32
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.IsWindowVisible.argtypes=[w.HWND]
p=subprocess.Popen([str(app)],env=env)
def main():
 found=[]
 @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
 def visit(h,_):
  pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid));text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
  if pid.value==p.pid and text.value=='Luma' and u.IsWindowVisible(h):found.append(h)
  return True
 u.EnumWindows(visit,0);return found[0] if found else None
def wait(test,seconds=30):
 until=time.monotonic()+seconds
 while time.monotonic()<until:
  if test():return
  assert p.poll() is None,'Owned weather UI process exited'
  time.sleep(.05)
 raise TimeoutError('Live weather UI flow')
def data():
 try:return json.loads((root/'weather.json').read_text(encoding='utf-8'))
 except (OSError,ValueError):return {}
try:
 wait(main);h=main()
 def send(msg,wp=0,lp=0):
  if msg in (0x200,0x201,0x202,0x2a3):wp|=0x40000000
  u.SendMessageW(h,msg,wp,lp)
 def click(x,y):send(0x201,1,x|(y<<16));send(0x202,0,x|(y<<16))
 send(0x200,0,320|(15<<16));time.sleep(.5)
 click(155,58)
 for char in 'Bandung':send(0x102,ord(char))
 time.sleep(3)
 send(0x100,0x0d)
 def saved():
  value=data();location=value.get('location')or{};forecast=value.get('forecast')or{}
  return location.get('name')=='Bandung' and forecast.get('rain_probability') is not None
 wait(saved)
 first=data()
 assert first['location']['country_code']=='ID' and -100<first['forecast']['temperature_c']<80
 u.PostMessageW(h,0x10,0,0);assert p.wait(timeout=8)==0
 p=subprocess.Popen([str(app)],env=env);wait(main);h=main();time.sleep(.3)
 assert data()['location']==first['location'] and data()['forecast']==first['forecast']
 results=['PASS native city search selects a disambiguated live location and persists actual current/daily weather',
          'PASS selected city and last good forecast survive process restart without another selection']
 (root/'weather-ui-results.txt').write_text('\n'.join(results),encoding='utf-8');print('\n'.join(results))
finally:
 if p.poll() is None:
  h=main()
  if h:u.PostMessageW(h,0x10,0,0)
  try:p.wait(8)
  except subprocess.TimeoutExpired:p.kill();p.wait()
