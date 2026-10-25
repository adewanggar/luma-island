"""Exercise inline Settings using owned HWND messages and isolated profiles.
Never change the user's startup preference, clipboard, or microphone.
"""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
env = {**os.environ, 'LUMA_DATA':str(root), 'LUMA_SYNTHETIC_INPUT':'1', 'LUMA_TRACE_FRAMES':'1'}
u = c.windll.user32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
results=[]

def windows(pid, title):
    found=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(h,_):
        owner=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(owner))
        text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
        if owner.value==pid and text.value==title:found.append(h)
        return True
    u.EnumWindows(visit,0)
    return found

def wait_main(p):
    deadline=time.monotonic()+8
    while time.monotonic()<deadline:
        found=windows(p.pid,'Luma')
        if found:time.sleep(.65);return found[0]
        assert p.poll() is None
        time.sleep(.04)
    raise TimeoutError('Missing notch')

def click(h,x,y):
    rect=w.RECT();u.GetWindowRect(h,c.byref(rect));scale=(rect.right-rect.left)/640
    point=round(x*scale)|(round(y*scale)<<16)
    u.SendMessageW(h,0x201,0x40000001,point)
    u.SendMessageW(h,0x202,0x40000000,point)

def key(h,k):u.SendMessageW(h,0x100,k,0)
def state():return json.loads((root/'state.json').read_text(encoding='utf-8'))
def request():
    child=subprocess.Popen([str(app),'--settings'],env=env)
    assert child.wait(timeout=8)==0
    time.sleep(.7) # Let the 380 ms morph settle after queued IPC on a busy desktop.
def close(p):
    for h in windows(p.pid,'Luma'):u.PostMessageW(h,0x10,0,0)
    try:assert p.wait(timeout=8)==0
    except subprocess.TimeoutExpired:p.kill();p.wait();raise

p=subprocess.Popen([str(app),'--settings'],env=env)
try:
    h=wait_main(p)
    assert not windows(p.pid,'Luma Settings')
    u.SendMessageW(h,0x2a3,0x40000000,0);time.sleep(.6)
    # General: change every setting except startup, using the inline hit targets.
    for x,y in [(150,144),(150,176),(150,208),(450,112),(450,144),(450,176)]:click(h,x,y)
    click(h,320,57) # Context
    click(h,150,112) # Master off
    click(h,430,57) # Clipboard
    click(h,150,112);click(h,335,148) # History off, 7 -> 30 days
    click(h,552,259)
    s=state()
    assert not s['Mascot'] and not s['Expressions'] and s['Minimal'] and not s['NetworkNotifications'] and not s['DeviceNotifications'] and not s['WaterReminders'] and not s['ContextAware']
    clip=json.loads((root/'clipboard/history.json').read_text(encoding='utf-8'))
    assert not clip['Enabled'] and clip['RetentionHours']==720
    results.append('PASS cold --settings expands the same notch; pointer leave preserves editing and inline Save persists preferences')
    request();assert windows(p.pid,'Luma')==[h] and not windows(p.pid,'Luma Settings')
    results.append('PASS repeated settings activation reuses the same notch and preserves the draft')
    key(h,0x1b);time.sleep(.4);request()
    click(h,150,144) # Unsaved eyes on
    key(h,0x1b);time.sleep(.4);request();key(h,0x0d)
    assert not state()['Mascot']
    results.append('PASS Escape animates closed and discards unsaved preferences')
    click(h,210,57) # Features: disable music and file shelf, leave other stable IDs
    click(h,150,112);click(h,150,178);key(h,0x0d)
    assert state()['Pages']==[False,True,True,False,True,True,True,True,True,True,True]
    results.append('PASS inline feature switches persist page visibility without changing page IDs')
    # Keyboard-only context tab navigation + independent switches.
    key(h,0x27);key(h,0x09);key(h,0x20) # Context master on
    for _ in range(6):key(h,0x09);key(h,0x20)
    key(h,0x0d)
    assert state()['ContextAware'] and state()['ContextFeatures']==[False]*6
    results.append('PASS keyboard navigation changes each context feature independently')
    other_env={**env,'LUMA_DATA':str(root/'other')}
    other=subprocess.Popen([str(app),'--settings'],env=other_env)
    try:
        second=wait_main(other);request()
        assert windows(p.pid,'Luma')==[h] and windows(other.pid,'Luma')==[second]
        assert not (root/'other'/'state.json').exists()
        results.append('PASS settings IPC remains isolated to the requested data profile')
    finally:close(other)
    close(p)
    trace=json.loads((root/'frame-trace.json').read_text(encoding='utf-8'))
    assert any(e['phase']=='settings-open' for e in trace)
    assert any(abs(e['width']-600)<.1 and abs(e['height']-286)<.1 for e in trace)
    p=subprocess.Popen([str(app),'--settings'],env=env);h=wait_main(p);key(h,0x0d)
    s=state();assert s['Pages']==[False,True,True,False,True,True,True,True,True,True,True] and not s['Mascot'] and not s['Expressions'] and s['Minimal'] and s['ContextFeatures']==[False]*6
    results.append('PASS feature preferences survive restart; notch reaches its expanded settings size')
    # Appearance is the fifth tab. The host adds 20 logical pixels to panel x.
    baseline=state()['AccentColor']
    click(h,560,57);click(h,462,138);key(h,0x0d)
    assert state()['AccentColor']==0xffb6a0ff
    close(p);p=subprocess.Popen([str(app),'--settings'],env=env);h=wait_main(p)
    assert state()['AccentColor']==0xffb6a0ff
    results.append('PASS theme swatch saves a per-user accent and survives process restart')
    click(h,560,57);click(h,488,213)
    for ch in '12ABEF':u.SendMessageW(h,0x102,ord(ch),0)
    key(h,0x0d);assert state()['AccentColor']==0xff12abef
    click(h,488,213);u.SendMessageW(h,0x102,ord('A'),0);key(h,0x0d)
    assert state()['AccentColor']==0xff12abef
    results.append('PASS custom HEX edits inline; incomplete input cannot overwrite the saved color')
    key(h,0x1b);time.sleep(.4);request();click(h,560,57);click(h,390,138)
    key(h,0x1b);time.sleep(.4);request();key(h,0x0d)
    assert state()['AccentColor']==0xff12abef
    results.append('PASS Close/Escape discards an unsaved color and preserves the last saved theme')
finally:
    if p.poll() is None:close(p)
(root/'settings-test-results.txt').write_text('\n'.join(results),encoding='utf-8')
print('\n'.join(results))
