"""Cancel the real native Shelf picker in owned test processes; verify hover recovery."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
expect_stuck = '--expect-stuck' in sys.argv
u=c.windll.user32
u.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
u.GetWindowRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
u.IsWindowVisible.argtypes=[w.HWND]
u.GetDlgItem.argtypes=[w.HWND,c.c_int];u.GetDlgItem.restype=w.HWND
u.SendMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
u.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
results=[]

for mode in (['close'] if expect_stuck else ['close','cancel','escape']):
    data=root/mode
    (data/'clipboard').mkdir(parents=True,exist_ok=True)
    (data/'clipboard/history.json').write_text(json.dumps({'Enabled':False,'Entries':[]}),encoding='utf-8')
    env={**os.environ,'LUMA_DATA':str(data),'LUMA_SYNTHETIC_INPUT':'1','LUMA_TRACE_FRAMES':'1'}
    p=subprocess.Popen([str(app)],env=env)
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
    def wait(test):
        deadline=time.monotonic()+10
        while time.monotonic()<deadline:
            if test():return
            assert p.poll() is None,'Owned Luma exited unexpectedly'
            time.sleep(.04)
        raise TimeoutError('Shelf picker action did not settle')
    def send(msg,wp=0,lp=0):u.SendMessageW(h,msg,wp,lp)
    try:
        wait(lambda:windows('Luma'));h=windows('Luma')[0]
        rect=w.RECT();u.GetWindowRect(h,c.byref(rect));scale=(rect.right-rect.left)/640
        point=lambda x,y:round(x*scale)|(round(y*scale)<<16)
        send(0x200,0x40000000,point(320,15));time.sleep(.5)
        for _ in range(3):send(0x100,0x27);time.sleep(.37)
        u.PostMessageW(h,0x201,0x40000001,point(452,78))
        u.PostMessageW(h,0x202,0x40000000,point(452,78))
        wait(lambda:windows('Add to Luma shelf'));picker=windows('Add to Luma shelf')[0]
        # This leave arrives during the modal loop, which previously swallowed it.
        send(0x2a3,0x40000000);time.sleep(.08)
        if mode=='close':u.PostMessageW(picker,0x10,0,0)
        elif mode=='cancel':
            assert u.GetDlgItem(picker,2),'Missing native Cancel button'
            u.PostMessageW(picker,0x111,2,0)
        else:u.PostMessageW(picker,0x100,0x1b,0)
        wait(lambda:not windows('Add to Luma shelf'))
        time.sleep(.65)
        if not expect_stuck:
            # No artificial leave before this hover: recovery must reset the old hover latch.
            send(0x200,0x40000000,point(320,15));time.sleep(.5)
            send(0x2a3,0x40000000);time.sleep(.65)
        u.PostMessageW(h,0x10,0,0);assert p.wait(timeout=8)==0
        trace=json.loads((data/'frame-trace.json').read_text(encoding='utf-8'))
        closed=[e for e in trace if e['phase']=='closed' and abs(e['width']-150)<.1]
        if expect_stuck:
            assert not closed,'Old build unexpectedly recovered'
            results.append('REPRODUCED: closing Shelf picker leaves the notch expanded without an automatic close')
        else:
            returned=next(i for i,e in enumerate(trace) if e['phase']=='shelf-picker-return')
            entered=next(i for i,e in enumerate(trace) if i>returned and e['phase']=='enter')
            assert any(e['phase']=='closed' and abs(e['width']-150)<.1 for e in trace[returned:entered]),f'{mode}: no automatic close after picker'
            assert any(e['phase']=='closed' and abs(e['width']-150)<.1 for e in trace[entered:]),f'{mode}: next hover/leave failed'
            results.append(f'PASS Shelf picker {mode} restores automatic collapse and the next hover/leave cycle')
    finally:
        if p.poll() is None:
            for picker in windows('Add to Luma shelf'):u.PostMessageW(picker,0x10,0,0)
            time.sleep(.15)
            for h in windows('Luma'):u.PostMessageW(h,0x10,0,0)
            try:p.wait(timeout=8)
            except subprocess.TimeoutExpired:p.kill();p.wait();raise
(root/'shelf-test-results.txt').write_text('\n'.join(results),encoding='utf-8')
print('\n'.join(results))
