"""Exercise the owned native palette; no external application or website is opened."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
for folder in ('Documents', 'Programs'):
    (root/folder).mkdir(exist_ok=True)
(root/'Documents'/'report-fixture.txt').write_text('fixture', encoding='utf-8')
(root/'Programs'/'Fixture Editor.lnk').write_text('fixture, never executed', encoding='utf-8')
env = {**os.environ, 'LUMA_DATA':str(root), 'LUMA_SYNTHETIC_INPUT':'1'}
u = c.windll.user32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.GetDlgItem.argtypes=[w.HWND,c.c_int];u.GetDlgItem.restype=w.HWND
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
results=[]
p=subprocess.Popen([str(app),'--launcher'],env=env)

def windows(title):
    found=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(h,_):
        pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid))
        text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
        if pid.value==p.pid and text.value==title:found.append(h)
        return True
    u.EnumWindows(visit,0)
    return found

def wait(test):
    until=time.monotonic()+6
    while time.monotonic()<until:
        if test():return
        assert p.poll() is None,'Luma exited during palette checks'
        time.sleep(.04)
    raise TimeoutError('Palette action did not settle')

def type_query(text):
    for ch in text:u.SendMessageW(hwnd,0x102,ord(ch),0)
    time.sleep(.3)

def click(x,y):
    point=round(x*scale)|(round(y*scale)<<16)
    u.SendMessageW(hwnd,0x201,0x40000001,point)
    u.SendMessageW(hwnd,0x202,0x40000000,point)

try:
    wait(lambda:windows('Luma'))
    hwnd=windows('Luma')[0]
    rect=w.RECT();u.GetWindowRect(hwnd,c.byref(rect));scale=(rect.right-rect.left)/640
    time.sleep(.55)
    assert not windows('Luma Settings')
    type_query('example.com')
    click(559,83)
    favorites=root/'launcher.json'
    wait(lambda:favorites.exists())
    assert any(e['kind']=='Website' and e['target']=='https://example.com' for e in json.loads(favorites.read_text(encoding='utf-8')))
    results.append('PASS --launcher opens the inline palette and its website star persists a favorite')
    u.SendMessageW(hwnd,0x100,0x1b,0);time.sleep(.4)
    request=subprocess.Popen([str(app),'--launcher'],env=env)
    assert request.wait(timeout=6)==0 and windows('Luma')==[hwnd]
    time.sleep(.5)
    type_query('/report')
    click(559,83)
    wait(lambda:any(e['kind']=='File' for e in json.loads(favorites.read_text(encoding='utf-8'))))
    results.append('PASS a running instance receives --launcher and native file result pinning works')
    u.SendMessageW(hwnd,0x100,0x1b,0);time.sleep(.4)
    u.SendMessageW(hwnd,0x312,2,0);time.sleep(.5)
    u.SendMessageW(hwnd,0x2a3,0x40000000,0);time.sleep(.7)
    type_query('>settings')
    u.SendMessageW(hwnd,0x100,0x0d,0)
    time.sleep(.5)
    assert windows('Luma')==[hwnd] and not windows('Luma Settings')
    u.SendMessageW(hwnd,0x100,0x0d,0)
    wait(lambda:(root/'state.json').exists())
    results.append('PASS hotkey handler opens the palette, pointer leave preserves typing and Enter executes Settings')
    u.SendMessageW(hwnd,0x100,0x1b,0);time.sleep(.4)
    u.PostMessageW(hwnd,0x10,0,0)
    assert p.wait(timeout=8)==0
    p=subprocess.Popen([str(app),'--launcher'],env=env)
    wait(lambda:windows('Luma'));hwnd=windows('Luma')[0];time.sleep(.5)
    assert len(json.loads(favorites.read_text(encoding='utf-8')))>=2
    results.append('PASS launcher favorites survive process restart')
finally:
    for h in windows('Luma'):u.PostMessageW(h,0x10,0,0)
    try:p.wait(timeout=8)
    except subprocess.TimeoutExpired:p.terminate();p.wait();raise
(root/'launcher-native-results.txt').write_text('\n'.join(results),encoding='utf-8')
print('\n'.join(results))
