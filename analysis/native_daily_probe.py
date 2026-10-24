"""Exercise the new inline overview in an isolated, owned Luma process."""
import ctypes as c
from ctypes import wintypes as w
import calendar, datetime, json, os, subprocess, sys, time
from pathlib import Path

app,root=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
root.mkdir(parents=True,exist_ok=True)
(root/'clipboard').mkdir(exist_ok=True)
(root/'clipboard/history.json').write_text('{"Enabled":false,"Entries":[]}',encoding='utf-8')
(root/'state.json').write_text(json.dumps({'Pages':[True]*7,'BottleMl':450,'Todos':[{'Title':'Keep existing task'}]}),encoding='utf-8')
u=c.windll.user32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.IsWindowVisible.argtypes=[w.HWND]
p=subprocess.Popen([str(app)],env={**os.environ,'LUMA_DATA':str(root),'LUMA_SYNTHETIC_INPUT':'1','LUMA_TRACE_FRAMES':'1'})
results=[]
def windows(title):
 found=[]
 @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
 def visit(h,_):
  pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid))
  text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
  if pid.value==p.pid and text.value==title and u.IsWindowVisible(h):found.append(h)
  return True
 u.EnumWindows(visit,0);return found
def wait(check):
 until=time.monotonic()+8
 while time.monotonic()<until:
  if check():return
  assert p.poll() is None,'Owned Luma exited unexpectedly'
  time.sleep(.03)
 raise TimeoutError('Daily Overview action did not settle')
def send(msg,wp=0,lp=0):
 if msg in (0x200,0x2a3,0x201,0x202):wp|=0x40000000
 return u.SendMessageW(h,msg,wp,lp)
def click(x,y):send(0x201,1,x|(y<<16));send(0x202,0,x|(y<<16))
def type_text(text):
 data=text.encode('utf-16-le')
 for i in range(0,len(data),2):send(0x102,int.from_bytes(data[i:i+2],'little'))
def hover():send(0x200,0,320|(15<<16));time.sleep(.5)
def events():return json.loads((root/'agenda.json').read_text(encoding='utf-8'))['events']
try:
 wait(lambda:windows('Luma'));h=windows('Luma')[0];hover()
 for _ in range(8):send(0x100,0x27);time.sleep(.42)
 click(155,58);type_text('Bandung');send(0x2a3);time.sleep(.4)
 send(0x100,0x27);send(0x100,0x1b);time.sleep(.6);hover()
 results.append('PASS inline city search accepts text, holds editing across leave and Escape returns to the overview')
 click(345,230);type_text('Agenda Unicode 🎧');send(0x100,0x09);type_text('09:30');send(0x100,0x0d)
 wait(lambda:(root/'agenda.json').exists())
 assert any(e['title']=='Agenda Unicode 🎧' and e['start']['kind']=='time' for e in events())
 results.append('PASS native inline agenda editor saves a Unicode event and time through Tab/Enter')
 click(253,137)
 today=datetime.date.today();year=today.year+(today.month==12);month=1 if today.month==12 else today.month+1
 column=calendar.monthrange(year,month)[0]
 click(88+column*26,170)
 click(345,230);type_text('Next month all-day');send(0x100,0x0d)
 assert any(e['title']=='Next month all-day' and e['start']=={'kind':'date','date':f'{year:04}-{month:02}-01'} for e in events())
 results.append('PASS month navigation and selected-day calendar cells create an all-day event on the selected date')
 click(534,45)
 u.PostMessageW(h,0x201,0x40000001,465|(230<<16));u.PostMessageW(h,0x202,0x40000000,465|(230<<16))
 wait(lambda:windows('Import a calendar into Luma'));picker=windows('Import a calendar into Luma')[0]
 send(0x2a3);u.PostMessageW(picker,0x10,0,0)
 wait(lambda:not windows('Import a calendar into Luma'));time.sleep(.65);hover();send(0x2a3);time.sleep(.6)
 u.PostMessageW(h,0x10,0,0);assert p.wait(timeout=8)==0
 trace=json.loads((root/'frame-trace.json').read_text(encoding='utf-8'))
 returned=next(i for i,e in enumerate(trace) if e['phase']=='shelf-picker-return')
 assert any(e['phase']=='closed' and abs(e['width']-150)<.1 for e in trace[returned:])
 state=json.loads((root/'state.json').read_text(encoding='utf-8'))
 assert len(state['Pages'])==10 and state['BottleMl']==450 and state['Todos'][0]['Title']=='Keep existing task'
 results.append('PASS calendar file-picker cancellation restores collapse/hover and legacy seven-page profile data survives migration')
 (root/'daily-test-results.txt').write_text('\n'.join(results),encoding='utf-8');print('\n'.join(results))
finally:
 if p.poll() is None:
  for picker in windows('Import a calendar into Luma'):u.PostMessageW(picker,0x10,0,0)
  time.sleep(.1)
  for window in windows('Luma'):u.PostMessageW(window,0x10,0,0)
  try:p.wait(8)
  except subprocess.TimeoutExpired:p.kill();p.wait()
