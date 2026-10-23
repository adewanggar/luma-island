"""Exercise only the Luma process created here, through its native window messages."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

u = c.windll.user32
u.FindWindowW.argtypes = [w.LPCWSTR, w.LPCWSTR]
u.FindWindowW.restype = w.HWND
u.GetDlgItem.argtypes = [w.HWND, c.c_int]
u.GetDlgItem.restype = w.HWND
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
u.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.SendMessageW.restype = w.LPARAM
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.SetWindowTextW.argtypes = [w.HWND, w.LPCWSTR]
u.GetWindowTextW.argtypes = [w.HWND,w.LPWSTR,c.c_int]
u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.IsWindowVisible.argtypes = [w.HWND]
u.SetProcessDPIAware()

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
process = subprocess.Popen([str(app)], env={**os.environ, 'LUMA_DATA': str(root), 'LUMA_SYNTHETIC_INPUT': '1'}, cwd=app.parent)
results = []

def find(title):
    until = time.monotonic() + 5
    while time.monotonic() < until:
        matches=[]
        @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
        def enumerate_window(handle,_):
            pid=w.DWORD();u.GetWindowThreadProcessId(handle,c.byref(pid))
            text=c.create_unicode_buffer(256);u.GetWindowTextW(handle,text,256)
            if pid.value==process.pid and text.value==title:matches.append(handle)
            return True
        u.EnumWindows(enumerate_window,0)
        h=matches[0] if matches else None
        owner = w.DWORD()
        u.GetWindowThreadProcessId(h, c.byref(owner))
        if h and owner.value == process.pid and u.IsWindowVisible(h) and (title == 'Luma' or u.GetDlgItem(h, 201)):
            time.sleep(.08)
            return h
        if process.poll() is not None:
            raise RuntimeError('Luma exited before the requested window opened')
        time.sleep(.05)
    raise TimeoutError(title)

def send(h, msg, wp=0, lp=0):
    u.SendMessageW(h, msg, wp, lp)

def hover():
    send(hwnd, 0x200, 0, 320 | (15 << 16))
    time.sleep(.46)

def click(x, y):
    send(hwnd, 0x201, 1, x | (y << 16))
    send(hwnd, 0x202, 0, x | (y << 16))

def page(steps):
    hover()
    for _ in range(abs(steps)):
        send(hwnd, 0x100, 0x27 if steps > 0 else 0x25)
        time.sleep(.37)

def state():
    return json.loads((root / 'state.json').read_text(encoding='utf-8'))

def set_text(dialog, field, value):
    child = u.GetDlgItem(dialog, field)
    text = c.create_unicode_buffer(value)
    assert child and u.SendMessageW(child, 0xC, 0, c.cast(text, c.c_void_p).value), field

def type_inline(text):
    data = text.encode('utf-16-le')
    for i in range(0, len(data), 2):
        send(hwnd, 0x102, int.from_bytes(data[i:i+2], 'little'))

hwnd = None
try:
    hwnd = find('Luma')
    rect = w.RECT()
    u.GetWindowRect(hwnd, c.byref(rect))
    hover()
    click(343,155)
    time.sleep(.4)
    click(185, 107)
    assert not u.FindWindowW(None, 'Add task — Luma')
    results.append('PASS page dots select the inline task page')
    type_inline('Inline controls 🎧')
    send(hwnd,0x100,0x9)
    type_inline('23:59')
    send(hwnd,0x2A3)
    time.sleep(.2)
    click(440,112)
    assert state()['Todos'][-1]['Title'] == 'Inline controls 🎧' and state()['Todos'][-1]['Due'] is not None
    results.append('PASS inline task title, Unicode, Tab, reminder and Save without a popup')
    hover()
    click(400,47)
    send(hwnd,0x100,0x23)
    send(hwnd,0x100,0x8)
    type_inline('verified')
    click(440,112)
    assert len(state()['Todos'])==1 and state()['Todos'][0]['Title']=='Inline controls verified'
    results.append('PASS edit existing task inside the notch')
    hover()
    click(185,107)
    type_inline('Discard this draft')
    click(350,112)
    assert len(state()['Todos'])==1
    results.append('PASS inline Cancel discards the draft')
    hover()
    click(330, 52)
    assert state()['Todos'][-1]['DoneAt'] is not None
    results.append('PASS complete task through native notch hit testing')
    click(315,155)
    time.sleep(.4)
    click(264, 111)
    dialog = find('Water settings — Luma')
    for field, value in [(110, '450'), (111, '2500'), (112, '8'), (113, '18')]:
        set_text(dialog, field, value)
    send(dialog, 0x111, 201)
    assert state()['BottleMl'] == 450 and state()['GoalMl'] == 2500
    results.append('PASS native water settings controls and persistence')
    hover()
    click(185, 111)
    assert state()['Water'][-1]['Ml'] == 450
    results.append('PASS Drink button records configured bottle size')
    (root / 'native-controls-results.txt').write_text('\n'.join(results), encoding='utf-8')
    print('\n'.join(results))
finally:
    if hwnd:
        u.PostMessageW(hwnd, 0x10, 0, 0)
    try:
        process.wait(5)
    except subprocess.TimeoutExpired:
        process.terminate()
        process.wait(5)
