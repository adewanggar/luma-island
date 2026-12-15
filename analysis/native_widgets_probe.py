"""Owned synthetic-profile tests: marketplace clicks, real file picker and persistence. No external apps/URLs."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
(root/'clipboard').mkdir(exist_ok=True)
(root/'clipboard/history.json').write_text('{"Enabled":false,"Entries":[]}', encoding='utf-8')
manifest = {'schema':1,'id':'fixture.links','name':'Community fixture','version':'1.0.0',
            'author':'Test author','description':'Owned import fixture; links are never opened.',
            'kind':'links','links':[{'label':'Example','url':'https://example.com'}]}
package = root/'fixture.luma-widget.json'
package.write_text(json.dumps(manifest), encoding='utf-8')
env = {**os.environ,'LUMA_DATA':str(root),'LUMA_SYNTHETIC_INPUT':'1','LUMA_TRACE_FRAMES':'1','LUMA_TRACE_WIDGETS':'1','LUMA_TRACE_ACTIONS':'1'}
u = c.windll.user32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetClassNameW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.GetDlgCtrlID.argtypes=[w.HWND]
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.IsWindowVisible.argtypes=[w.HWND]
results=[]
p=subprocess.Popen([str(app),'--launcher'],env=env)

def windows(title):
    found=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(h,_):
        pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid))
        text=c.create_unicode_buffer(256);u.GetWindowTextW(h,text,256)
        if pid.value==p.pid and text.value==title and u.IsWindowVisible(h):found.append(h)
        return True
    u.EnumWindows(visit,0)
    return found

def wait(test, seconds=10):
    until=time.monotonic()+seconds
    while time.monotonic()<until:
        if test():return
        assert p.poll() is None,'Owned Luma exited during widget checks'
        time.sleep(.05)
    raise TimeoutError('Widget action did not settle')

def send(msg,wp=0,lp=0):u.SendMessageW(h,msg,wp,lp)
def ui():
    path=root/'ui-state.json'
    path.unlink(missing_ok=True)
    send(0x8014)
    return json.loads(path.read_text(encoding='utf-8')) if path.exists() else {}
def point(x,y):return round(x*scale)|(round(y*scale)<<16)
def click(x,y):
    send(0x200,0x40000000,point(x,y))
    wait(lambda:ui().get('expanded') and not ui().get('animating'))
    send(0x201,0x40000001,point(x,y));send(0x202,0x40000000,point(x,y));time.sleep(.15)
def library():return json.loads((root/'widgets.json').read_text(encoding='utf-8'))
def type_text(text):
    for ch in text:send(0x102,ord(ch))
def hover():send(0x200,0x40000000,point(320,15));time.sleep(.55)
def picker():
    # Use PostMessage: the modal native dialog owns a nested message loop.
    wait(lambda:ui().get('expanded') and not ui().get('animating'))
    u.PostMessageW(h,0x201,0x40000001,point(132,228))
    u.PostMessageW(h,0x202,0x40000000,point(132,228))
    wait(lambda:windows('Import a Luma widget'))
    return windows('Import a Luma widget')[0]
def choose_file(dialog):
    edits=[]
    controls=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def child(hwnd,_):
        cls=c.create_unicode_buffer(128);u.GetClassNameW(hwnd,cls,128)
        text=c.create_unicode_buffer(256);u.GetWindowTextW(hwnd,text,256)
        if u.IsWindowVisible(hwnd):controls.append((cls.value,u.GetDlgCtrlID(hwnd),text.value))
        if cls.value=='Edit' and u.GetDlgCtrlID(hwnd)==1148 and u.IsWindowVisible(hwnd):edits.append(hwnd)
        return True
    u.EnumChildWindows(dialog,child,0)
    assert len(edits)==1, f'Expected one owned file-name edit, found {len(edits)}: {controls}'
    value=c.create_unicode_buffer(str(package))
    u.SendMessageW(edits[0],0x0c,0,c.cast(value,c.c_void_p).value)
    u.PostMessageW(dialog,0x111,1,0)
    wait(lambda:not windows('Import a Luma widget'))
    wait(lambda:ui().get('review'))

try:
    wait(lambda:windows('Luma'));h=windows('Luma')[0]
    rect=w.RECT();u.GetWindowRect(h,c.byref(rect));scale=(rect.right-rect.left)/640
    wait(lambda:ui().get('launcher') is not None and not ui().get('animating'))
    type_text('>marketplace')
    wait(lambda:(ui().get('launcher') or {}).get('query')=='>marketplace' and (ui().get('launcher') or {}).get('target')=='marketplace')
    send(0x100,0x0d)
    wait(lambda:ui().get('page')==10 and not ui().get('animating'))
    # Marketplace page origin is x=40 in the 640 logical host.
    click(516,89);wait(lambda:ui().get('review'));send(0x100,0x1b);assert not (root/'widgets.json').exists()
    click(516,89);wait(lambda:ui().get('review'));send(0x100,0x0d)
    wait(lambda:(root/'widgets.json').exists())
    assert library()['installed'][0]['manifest']['id']=='luma.github'
    results.append('PASS >marketplace opens inline; Review cancel leaves no installation and Enter installs after review')
    time.sleep(.55);click(138,49);time.sleep(.55) # Manage widgets from its dedicated page.
    native_picker=picker();send(0x2a3,0x40000000);u.PostMessageW(native_picker,0x10,0,0)
    wait(lambda:not windows('Import a Luma widget'));time.sleep(.65);hover()
    results.append('PASS cancelling the real widget picker recovers hover and automatic notch closure')
    native_picker=picker();choose_file(native_picker)
    assert len(library()['installed'])==1
    send(0x2a3,0x40000000);time.sleep(.5);send(0x100,0x0d)
    wait(lambda:len(library()['installed'])==2)
    assert library()['installed'][1]['manifest']['id']=='fixture.links'
    results.append('PASS real file picker imports a community JSON package into inline review; installation requires Enter')
    time.sleep(.55);click(138,49);time.sleep(.55);click(405,124) # Move the second installed widget up.
    wait(lambda:library()['installed'][0]['manifest']['id']=='fixture.links')
    click(365,80) # Disable the first widget.
    assert not library()['installed'][0]['enabled']
    results.append('PASS native reorder and On/Off controls persist by widget identity')
    # Upgrade that disabled widget; its order and state must survive replacement.
    manifest['version']='1.1.0';package.write_text(json.dumps(manifest),encoding='utf-8')
    native_picker=picker();choose_file(native_picker);send(0x100,0x0d)
    wait(lambda:library()['installed'][0]['manifest']['version']=='1.1.0')
    assert len(library()['installed'])==2 and not library()['installed'][0]['enabled']
    results.append('PASS importing a newer version updates in place while preserving its order and disabled state')
    u.PostMessageW(h,0x10,0,0);assert p.wait(timeout=8)==0
    trace=json.loads((root/'frame-trace.json').read_text(encoding='utf-8'))
    returned=next(i for i,e in enumerate(trace) if e['phase']=='shelf-picker-return')
    entered=next(i for i,e in enumerate(trace) if i>returned and e['phase']=='enter')
    assert any(e['phase']=='closed' and abs(e['width']-150)<.1 for e in trace[returned:entered]),'No automatic collapse after widget picker cancellation'
    (root/'frame-trace-before-restart.json').write_text(json.dumps(trace),encoding='utf-8')
    p=subprocess.Popen([str(app)],env=env);wait(lambda:windows('Luma'));h=windows('Luma')[0];hover()
    assert library()['installed'][0]['manifest']['id']=='fixture.links' and not library()['installed'][0]['enabled']
    for _ in range(10):send(0x100,0x27);time.sleep(.4)
    click(110,49);click(505,80)
    wait(lambda:len(library()['installed'])==1)
    assert library()['installed'][0]['manifest']['id']=='luma.github'
    results.append('PASS installed order and disabled state survive process restart; native Remove persists')
    # Create a new layout entirely inside the notch.
    click(260,228)
    click(454,64);type_text('Native Board')
    click(295,225) # Add a divider; palette on the left.
    click(425,222) # Move selected divider before the last button.
    click(255,79) # Full-size layout preview.
    click(488,249) # Save from preview.
    wait(lambda:len(library()['installed'])==2)
    board=library()['installed'][1]['manifest']
    assert board['schema']==2 and board['kind']=='custom' and board['name']=='Native Board'
    assert len(board['layout']['elements'])==6
    def page_id(value):
        h=2166136261
        for b in value.encode():h=((h^b)*16777619)&0xffffffff
        return (h&0x3fffffff)|0x40000000
    board_page=page_id(board['id'])
    time.sleep(.6);click(447,267)
    assert f'Action Dot({board_page}); page={board_page}' in (root/'error.log').read_text(encoding='utf-8')
    results.append('PASS native layout builder adds/reorders components, previews and saves a real carousel page with its own dock icon')
    click(403,49);click(454,64);type_text('Renamed Board');click(500,253)
    wait(lambda:library()['installed'][1]['manifest']['name']=='Renamed Board')
    assert library()['installed'][1]['manifest']['version']=='1.0.1' and page_id(library()['installed'][1]['manifest']['id'])==board_page
    time.sleep(.6);click(447,267)
    results.append('PASS editing a widget page preserves its identity and increments the exported package version')
    u.PostMessageW(h,0x10,0,0);assert p.wait(timeout=8)==0
    p=subprocess.Popen([str(app)],env=env);wait(lambda:windows('Luma'));h=windows('Luma')[0];hover()
    for _ in range(12):send(0x100,0x27);time.sleep(.43)
    click(447,267)
    assert (root/'error.log').read_text(encoding='utf-8').count(f'Action Dot({board_page}); page={board_page}')>=3
    assert library()['installed'][1]['manifest']['layout']['elements'][4]['type']=='divider'
    results.append('PASS custom layout and its dedicated navigation page survive process restart')
finally:
    if p.poll() is None:
        for dialog in windows('Import a Luma widget'):u.PostMessageW(dialog,0x10,0,0)
        time.sleep(.1)
        for h in windows('Luma'):u.PostMessageW(h,0x10,0,0)
        try:p.wait(timeout=8)
        except subprocess.TimeoutExpired:p.kill();p.wait();raise
(root/'widgets-test-results.txt').write_text('\n'.join(results),encoding='utf-8')
print('\n'.join(results))
