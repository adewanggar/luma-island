"""Targeted native hover/slide test with high-resolution frame timestamps."""
import ctypes as c
from ctypes import wintypes as w
import datetime, json, os, statistics, subprocess, sys, time
from pathlib import Path

root = Path(__file__).resolve().parents[1]
out = root / 'analysis' / ('luma-motion-' + datetime.datetime.now().strftime('%Y%m%d-%H%M%S'))
out.mkdir(parents=True)
u = c.windll.user32
u.SetProcessDPIAware()
u.FindWindowW.argtypes = [w.LPCWSTR, w.LPCWSTR]
u.FindWindowW.restype = w.HWND
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
u.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.IsWindowVisible.argtypes = [w.HWND]
u.GetWindowTextW.argtypes = [w.HWND,w.LPWSTR,c.c_int]

physical = '--physical' in sys.argv
usage = '--usage' in sys.argv
if usage:
    import psutil
    if physical:
        raise SystemExit('Use --usage with synthetic input only')

pointer = w.POINT()
u.GetCursorPos(c.byref(pointer))
last_pointer = None
u.GetDC.restype = w.HDC
u.ReleaseDC.argtypes = [w.HWND,w.HDC]
c.windll.gdi32.GetDeviceCaps.argtypes = [w.HDC,c.c_int]
dc = u.GetDC(None)
hz = c.windll.gdi32.GetDeviceCaps(dc, 116)
u.ReleaseDC(None, dc)
target = min(hz, 144) if 48 <= hz <= 500 else 60
env = {**os.environ, 'LUMA_DATA':str(out), 'LUMA_TRACE_FRAMES':'1', 'LUMA_TEST_FOREGROUND':'0'}
if physical:
    env.pop('LUMA_SYNTHETIC_INPUT', None)
else:
    env['LUMA_SYNTHETIC_INPUT'] = '1'
# Test automatic pacing without changing the user's power settings.
status = (c.c_ubyte * 12)()
if '--saver' in sys.argv and not physical:
    env['LUMA_TEST_BATTERY'] = 'saver'
    target /= -(-target // 60)
elif '--battery' in sys.argv and not physical:
    env['LUMA_TEST_BATTERY'] = '1'
    target /= -(-target // 90)
elif c.windll.kernel32.GetSystemPowerStatus(c.byref(status)):
    if status[3] == 1:
        target /= -(-target // 60)
    elif status[0] == 0:
        target /= -(-target // 90)
p = subprocess.Popen([str(root / 'dist/Luma/Luma.exe')], env=env, cwd=root)
hwnd = None
try:
    deadline = time.monotonic() + 6
    while time.monotonic() < deadline:
        handles=[]
        @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
        def enumerate_window(handle,_):
            pid=w.DWORD();u.GetWindowThreadProcessId(handle,c.byref(pid))
            text=c.create_unicode_buffer(128);u.GetWindowTextW(handle,text,128)
            if pid.value==p.pid and text.value=='Luma':handles.append(handle)
            return True
        u.EnumWindows(enumerate_window,0)
        h=handles[0] if handles else None
        pid = w.DWORD(); u.GetWindowThreadProcessId(h, c.byref(pid))
        if h and pid.value == p.pid and u.IsWindowVisible(h): hwnd = h; break
        time.sleep(.05)
    assert hwnd, 'Native window unavailable'
    rect = w.RECT()
    u.GetWindowRect(hwnd,c.byref(rect))
    x = (rect.left + rect.right) // 2
    # Default to isolated messages. Opt in to moving the pointer with --physical.
    def enter():
        global last_pointer
        if physical:
            last_pointer = (x,15)
            return u.SetCursorPos(*last_pointer)
        u.SendMessageW(hwnd,0x200,0x40000000,320 | (15 << 16))
    def leave():
        global last_pointer
        if physical:
            last_pointer = (x,rect.bottom+40)
            return u.SetCursorPos(*last_pointer)
        u.SendMessageW(hwnd,0x2a3,0x40000000,0)
    if usage:
        proc=psutil.Process(p.pid)
        results={}
        def measure(label,run):
            proc.cpu_percent()
            start=time.perf_counter()
            run()
            duration=time.perf_counter()-start
            cpu=proc.cpu_percent()/psutil.cpu_count()
            mem=proc.memory_info()
            results[label]=dict(seconds=round(duration,2),cpu=round(cpu,3),rss=round(mem.rss/1048576,2),private=round(mem.private/1048576,2))
            print(label,results[label],flush=True)
        time.sleep(1.5)
        def cycles():
            for _ in range(8):
                enter()
                time.sleep(.47)
                leave()
                time.sleep(.46)
        measure('hover',cycles)
        enter()
        time.sleep(.55)
        def dock():
            scale=(rect.right-rect.left)/640
            def move(x,y):
                u.SendMessageW(hwnd,0x200,0x40000000,round(x*scale) | (round(y*scale)<<16))
            for direction in (1,-1):
                move(320,156)
                time.sleep(.22)
                for i in range(-5,6):
                    move(320+direction*24*i,167)
                    time.sleep(.19)
                move(320,15)
                time.sleep(.22)
        measure('dock',dock)
        def slides():
            for _ in range(10):
                for key in (0x27,0x25):
                    u.SendMessageW(hwnd,0x100,key,0)
                    time.sleep(.37)
        measure('slides',slides)
        u.SendMessageW(hwnd,0x100,0x27,0)
        time.sleep(.52)
        def click():
            for msg,button in [(0x201,1),(0x202,0)]:
                scale = (rect.right - rect.left) / 640
                u.SendMessageW(hwnd,msg,0x40000000 | button,round(465*scale) | (round(72*scale)<<16))
        click()
        leave()
        time.sleep(.6)
        measure('focus',lambda:time.sleep(10))
        assert results['hover']['seconds'] > 7 and results['slides']['seconds'] > 7
        (out / 'usage.json').write_text(json.dumps(results,indent=2))
    else:
        time.sleep(2.3 if physical else .55)
        for _ in range(3):
            enter()
            time.sleep(.48)
            for key in [0x27,0x25]:
                u.SendMessageW(hwnd,0x100,key,0)
                time.sleep(.41)
            leave()
            time.sleep(.5)
        enter()
        time.sleep(.48)
        leave()
        time.sleep(.19)
        enter()
        time.sleep(.48)
finally:
    if hwnd: u.PostMessageW(hwnd, 0x10, 0, 0)
    try: p.wait(5)
    except subprocess.TimeoutExpired: p.terminate(); p.wait(5)
    now=w.POINT()
    u.GetCursorPos(c.byref(now))
    if last_pointer == (now.x,now.y):
        u.SetCursorPos(pointer.x,pointer.y)
trace = json.loads((out / 'frame-trace.json').read_text())
frames = [f for f in trace if f['phase'] in ('opening','closing','slide')]
intervals = [b['at_ms'] - a['at_ms'] for a,b in zip(frames, frames[1:]) if a['segment'] == b['segment'] and a['phase']==b['phase']]
def percentile(xs, p): return sorted(xs)[round((len(xs)-1)*p)]
delays = []
for i, row in enumerate(trace):
    if row['phase'] == 'leave':
        for later in trace[i+1:]:
            if later['phase'] == 'enter': break
            if later['phase'] == 'closing': delays.append(later['at_ms'] - row['at_ms']); break
open_widths = [f['width'] for f in frames if f['phase'] == 'opening']
close_widths = [f['width'] for f in frames if f['phase'] == 'closing']
report = {'target_hz':target, 'frames': len(frames), 'interval_median_ms': round(statistics.median(intervals),3),
    'interval_p95_ms': round(percentile(intervals,.95),3), 'interval_max_ms': round(max(intervals),3),
    'cadence_fps': round(1000/statistics.median(intervals),2),
    'render_p95_ms': round(percentile([f['render_ms'] for f in frames],.95),3),
    'leave_to_close_ms': [round(x,2) for x in delays], 'open_peak_width': round(max(open_widths),2),
    'close_min_width': round(min(close_widths),2),
    'method': ('CPU and RAM sampled during repeated hover, dock, slides and Focus' if usage else 'Physical pointer' if physical else 'Synthetic input') + ' on a test Luma window. Times measured after UpdateLayeredWindow on the UI thread. Cadence is render submission, not a count of monitor-presented frames.'}
(out / 'motion-summary.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
(root / 'analysis/luma-latest-motion.txt').write_text(str(out), encoding='utf-8')
print(out)
print(json.dumps(report, indent=2))
if usage:
    assert any(f['phase']=='closed' and f['width']==150 for f in trace)

assert abs(report['interval_median_ms'] - 1000/target) < 1.8
assert report['interval_p95_ms'] < 25
assert 421 < report['open_peak_width'] < 435
assert 149.99 <= report['close_min_width'] < 152
assert len(delays) >= 3 and max(delays) < 145
