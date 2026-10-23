"""Exercise native foreground events with owned browser-shaped fixture windows."""
import ctypes as c
from ctypes import wintypes as w
import json,os,shutil,subprocess,sys,time
from pathlib import Path

app,root=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
root.mkdir(parents=True,exist_ok=True)
u=c.windll.user32;k=c.windll.kernel32
u.GetForegroundWindow.restype=w.HWND
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)];u.GetWindowThreadProcessId.restype=w.DWORD
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.IsWindowVisible.argtypes=[w.HWND]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.SetForegroundWindow.argtypes=[w.HWND]
u.BringWindowToTop.argtypes=[w.HWND]
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.WindowFromPoint.argtypes=[w.POINT];u.WindowFromPoint.restype=w.HWND
u.AttachThreadInput.argtypes=[w.DWORD,w.DWORD,w.BOOL]
u.SetProcessDPIAware()
saved_focus=u.GetForegroundWindow();processes=[];handles={};results=[]

def wait(check,seconds=5):
    until=time.monotonic()+seconds
    while time.monotonic()<until:
        if check():return
        time.sleep(.03)
    raise TimeoutError('Foreground/browser context did not settle')

def find(process,title):
    found=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(h,_):
        pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid));text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
        if pid.value==process.pid and text.value==title and u.IsWindowVisible(h):found.append(h)
        return True
    def locate():
        found.clear();u.EnumWindows(visit,0);return bool(found)
    wait(locate);handles[process.pid]=found[0];return found[0]

def fixture(name,fullscreen=False):
    folder=root/name;folder.mkdir()
    exe=folder/name;shutil.copyfile(app,exe)
    p=subprocess.Popen([str(exe),'--foreground-fixture-fullscreen' if fullscreen else '--foreground-fixture'])
    processes.append(p);return find(p,'Luma foreground fixture')

def focus(h):
    active=u.GetForegroundWindow();tid=u.GetWindowThreadProcessId(active,None);current=k.GetCurrentThreadId()
    attached=tid!=current and bool(u.AttachThreadInput(current,tid,True))
    try:u.BringWindowToTop(h);u.SetForegroundWindow(h)
    finally:
        if attached:u.AttachThreadInput(current,tid,False)
    wait(lambda:u.GetForegroundWindow()==h)

def send(h,msg,wp=0,lp=0):
    if msg in (0x200,0x2A3):wp|=0x40000000
    u.SendMessageW(h,msg,wp,lp)

try:
    p=subprocess.Popen([str(app)],env={**os.environ,'LUMA_DATA':str(root/'profile'),'LUMA_SYNTHETIC_INPUT':'1','LUMA_TEST_FOREGROUND':'1','LUMA_TRACE_FRAMES':'1'})
    processes.append(p);hwnd=find(p,'Luma')
    rect=w.RECT();u.GetWindowRect(hwnd,c.byref(rect));scale=(rect.right-rect.left)/640
    def hit(y):return u.WindowFromPoint(w.POINT(rect.left+round(320*scale),round(y*scale)))==hwnd
    def line():return hit(2) and not hit(15)
    def normal():return hit(2) and hit(15) and not hit(60)
    other=fixture('Codex.exe');focus(other);wait(normal)
    chrome=fixture('chrome.exe');focus(chrome);wait(line)
    results.append('PASS browser foreground event shrinks the notch to a hoverable thin line')
    send(hwnd,0x200,0,320|(2<<16));wait(lambda:hit(80));time.sleep(.4)
    send(hwnd,0x2A3);wait(line)
    results.append('PASS hover opens the browser line and leave returns to the line')
    focus(hwnd);time.sleep(.3);assert line()
    results.append('PASS focusing Luma itself preserves the browser context')
    focus(other);wait(normal)
    results.append('PASS non-browser Electron-style window restores normal size')
    firefox=fixture('firefox.exe');focus(firefox);wait(line)
    results.append('PASS Firefox process is recognized independently of Chromium window class')
    full_dir=root/'full';full_dir.mkdir();shutil.copyfile(app,full_dir/'chrome.exe')
    full_p=subprocess.Popen([str(full_dir/'chrome.exe'),'--foreground-fixture-fullscreen']);processes.append(full_p)
    full=find(full_p,'Luma foreground fixture');focus(full);wait(line)
    assert u.IsWindowVisible(hwnd)
    send(hwnd,0x200,0,320|(2<<16));wait(lambda:hit(80));time.sleep(.4);send(hwnd,0x2A3);wait(line)
    results.append('PASS fullscreen browser keeps the line visible and hoverable')
    focus(other);wait(normal)
    game=fixture('cs2.exe',True);focus(game);wait(line)
    assert u.IsWindowVisible(hwnd)
    send(hwnd,0x200,0,320|(2<<16));wait(lambda:hit(80));time.sleep(.4);send(hwnd,0x2A3);wait(line)
    results.append('PASS fullscreen game process enters minimal mode and remains hoverable')
    focus(other);wait(normal)
    results.append('PASS leaving the game restores the normal notch')
    send(hwnd,0x10);p.wait(8)
    state=json.loads((root/'profile/state.json').read_text(encoding='utf-8'));assert state['Minimal'] is False
    results.append('PASS automatic browser compaction leaves saved manual preference unchanged')
    trace=json.loads((root/'profile/frame-trace.json').read_text(encoding='utf-8'))
    assert any(f['phase']=='browser-focus' for f in trace)
    assert any(f['phase']=='closed' and abs(f['width']-112)<.1 and abs(f['height']-5)<.1 for f in trace)
    assert any(f['phase']=='open' and abs(f['width']-420)<.1 for f in trace)
    (root/'browser-results.txt').write_text('\n'.join(results),encoding='utf-8')
    print('\n'.join(results))
finally:
    current=u.GetForegroundWindow();owner=w.DWORD();u.GetWindowThreadProcessId(current,c.byref(owner));owned=owner.value in {p.pid for p in processes}
    for process in reversed(processes):
        if process.poll() is None:
            h=handles.get(process.pid)
            if h:u.PostMessageW(h,0x10,0,0)
            try:process.wait(8)
            except subprocess.TimeoutExpired:process.terminate();process.wait(5)
    if owned and saved_focus:
        u.SetForegroundWindow(saved_focus)
