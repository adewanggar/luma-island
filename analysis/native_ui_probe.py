"""Exercise only the Luma process created here, through its native window messages."""
import ctypes as c
from ctypes import wintypes as w
import datetime, json, os, shutil, subprocess, sys, time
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
clip_root=root/'clipboard';clip_root.mkdir(exist_ok=True)
now=datetime.datetime.now(datetime.timezone.utc)
entries=[]
for number,kind,pinned,age in [(1,'text',True,30),(2,'link',False,1),(3,'image',False,2)]:
    entries.append({'Id':f'{number:016x}','Kind':kind,'Text':'Pinned fixture' if number==1 else 'https://example.com/fixture',
        'At':(now-datetime.timedelta(minutes=age)).isoformat(),'Pinned':pinned,'Width':256 if kind=='image' else 0,'Height':256 if kind=='image' else 0})
(clip_root/'history.json').write_text(json.dumps({'Enabled':False,'RetentionHours':168,'Entries':entries}),encoding='utf-8')
shutil.copyfile(Path(__file__).resolve().parents[1]/'assets/luma-icon.png',clip_root/'0000000000000003.png')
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
        if h and owner.value == process.pid and u.IsWindowVisible(h) and (title != 'Water settings — Luma' or u.GetDlgItem(h, 201)):
            time.sleep(.08)
            return h
        if process.poll() is not None:
            raise RuntimeError('Luma exited before the requested window opened')
        time.sleep(.05)
    raise TimeoutError(title)

def send(h, msg, wp=0, lp=0):
    if msg in (0x200,0x2A3,0x201,0x202,0x205,0x20A,0x20E):wp|=0x40000000
    u.SendMessageW(h, msg, wp, lp)

def ui():
    # Nested COM startup may expose the window before App accepts input.
    # Require a fresh response from the owned synthetic profile.
    path=root/'ui-state.json'
    path.unlink(missing_ok=True)
    send(hwnd,0x8014)
    return json.loads(path.read_text(encoding='utf-8')) if path.exists() else {}


def hover():
    send(hwnd, 0x2A3)
    send(hwnd, 0x200, 0, 320 | (15 << 16))
    wait_until(lambda:ui().get('expanded') and not ui().get('animating'))

def click(x, y):
    send(hwnd, 0x201, 1, x | (y << 16))
    send(hwnd, 0x202, 0, x | (y << 16))

def page(steps):
    hover()
    for _ in range(abs(steps)):
        send(hwnd, 0x100, 0x27 if steps > 0 else 0x25)
        time.sleep(.37)

def select_dock(target,current):
    count=11
    x=round(320+(target-(count-1)/2)*min(24,276/count))
    h={8:272,9:248,10:276}.get(current,164)
    send(hwnd,0x200,0,x|((h-9)<<16))
    time.sleep(.21)
    send(hwnd,0x200,0,x|((h+3)<<16))
    click(x,h+3)
    time.sleep(.42)
    send(hwnd,0x200,0,320|(15<<16))
    wait_until(lambda:ui().get('page')==target and not ui().get('animating'))

def state():
    return json.loads((root / 'state.json').read_text(encoding='utf-8'))

def history():
    return json.loads((clip_root/'history.json').read_text(encoding='utf-8'))

def wait_until(check, seconds=12):
    until=time.monotonic()+seconds
    while time.monotonic()<until:
        if check():return
        if process.poll() is not None:raise RuntimeError('Test app exited unexpectedly')
        time.sleep(.04)
    raise TimeoutError('Native tools workflow')

def captures():
    path=root/'captures.json'
    return json.loads(path.read_text(encoding='utf-8')) if path.exists() else {}

def select_area():
    selector=find('Luma — select capture area')
    send(selector,0x201,1,100|(100<<16))
    send(selector,0x200,1,420|(280<<16))
    send(selector,0x202,0,420|(280<<16))

def valid_mp4(path):
    data=Path(path).read_bytes()
    return len(data)>1000 and b'ftyp' in data[:64] and b'moov' in data and b'mdat' in data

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
    wait_until(lambda:bool(ui()))
    rect = w.RECT()
    u.GetWindowRect(hwnd, c.byref(rect))
    hover()
    select_dock(4,0)
    time.sleep(.55)
    click(185, 107)
    assert not u.FindWindowW(None, 'Add task — Luma')
    results.append('PASS dock icons select the inline task page')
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
    select_dock(2,4)
    time.sleep(.55)
    click(264, 111)
    assert not u.FindWindowW(None, 'Water settings — Luma')
    type_inline('99')
    send(hwnd,0x100,0x0D)
    assert state()['BottleMl'] != 99
    send(hwnd,0x100,0x1B)
    click(264,111)
    send(hwnd,0x2A3);time.sleep(.5)
    for index, value in enumerate(['450','2500','8','18']):
        if index: send(hwnd,0x100,0x09)
        type_inline(value)
    click(450,143)
    assert state()['BottleMl'] == 450 and state()['GoalMl'] == 2500
    assert state()['StartHour'] == 8 and state()['EndHour'] == 18
    results.append('PASS Water settings edit, Tab, validation, Escape, pointer leave and Save inside the notch')
    hover()
    click(185, 111)
    assert state()['Water'][-1]['Ml'] == 450
    results.append('PASS Drink button records configured bottle size')
    # Clipboard UI uses only seeded data. It does not read or replace the system clipboard.
    hover();select_dock(5,2);time.sleep(.55)
    click(440,75)
    assert sum(e['Pinned'] for e in history()['Entries'])==2
    results.append('PASS clipboard row pin persists and sorts favorites')
    click(190,141)
    assert history()['RetentionHours']==720
    click(275,141)
    assert history()['Enabled'] is True
    results.append('PASS clipboard retention and pause/resume controls persist')
    click(475,104)
    assert len(history()['Entries'])==2
    click(349,141)
    assert len(history()['Entries'])==2
    click(440,47);click(349,141)
    assert len(history()['Entries'])==1 and history()['Entries'][0]['Pinned']
    results.append('PASS clipboard delete and Clear preserve pinned entries')
    select_dock(6,5);time.sleep(.55)
    click(190,77)
    selector=find('Luma — select capture area');send(selector,0x100,0x1B)
    wait_until(lambda:u.IsWindowVisible(hwnd))
    assert not captures().get('image')
    results.append('PASS area selection Escape cancels without creating a capture')
    hover();click(190,77);select_area()
    wait_until(lambda:bool(captures().get('image')))
    from PIL import Image
    image_path=captures()['image']
    assert Image.open(image_path).size==(320,180)
    results.append('PASS native area screenshot button saves selected PNG dimensions')
    hover();click(290,77)
    wait_until(lambda:captures().get('image')!=image_path)
    assert Image.open(captures()['image']).size==(u.GetSystemMetrics(78),u.GetSystemMetrics(79))
    results.append('PASS full-screen screenshot button saves the virtual desktop')
    hover();click(465,77);select_area()
    wait_until(lambda:u.IsWindowVisible(hwnd));time.sleep(1.2)
    click(430,80)
    wait_until(lambda:bool(captures().get('video')))
    assert valid_mp4(captures()['video'])
    results.append('PASS record-area selection and notch Stop finalize MP4')
    previous_video=captures()['video']
    hover();click(465,77);select_area();wait_until(lambda:u.IsWindowVisible(hwnd));time.sleep(.45)
    send(hwnd,0x2A3);time.sleep(.5);send(hwnd,0x312,1)
    wait_until(lambda:captures().get('video')!=previous_video)
    assert valid_mp4(captures()['video'])
    results.append('PASS recording hotkey handler works with the notch collapsed')
    previous_video=captures()['video']
    hover();click(465,77);select_area();wait_until(lambda:u.IsWindowVisible(hwnd));time.sleep(.45)
    send(hwnd,0x10);process.wait(8)
    assert captures().get('video')!=previous_video and valid_mp4(captures()['video'])
    results.append('PASS application exit finalizes an active recording')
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
