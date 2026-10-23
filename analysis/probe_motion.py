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
pointer = w.POINT(); u.GetCursorPos(c.byref(pointer))
p = subprocess.Popen([str(root / 'dist/Luma/Luma.exe')], env={**os.environ, 'LUMA_DATA': str(out), 'LUMA_TRACE_FRAMES': '1', 'LUMA_TEST_FOREGROUND': '0'}, cwd=root)
hwnd, last_pointer = None, None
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
    rect = w.RECT(); u.GetWindowRect(hwnd, c.byref(rect))
    x, y = (rect.left + rect.right) // 2, 15
    for _ in range(3):
        last_pointer = (x, y); u.SetCursorPos(*last_pointer)
        time.sleep(.56)
        u.SendMessageW(hwnd, 0x100, 0x27, 0); time.sleep(.46)
        u.SendMessageW(hwnd, 0x100, 0x25, 0); time.sleep(.46)
        last_pointer = (x, rect.bottom + 40); u.SetCursorPos(*last_pointer)
        time.sleep(.53)
    # Reverse a close in flight to ensure no snap back to the fully open size.
    last_pointer = (x, y); u.SetCursorPos(*last_pointer); time.sleep(.5)
    last_pointer = (x, rect.bottom + 40); u.SetCursorPos(*last_pointer); time.sleep(.19)
    last_pointer = (x, y); u.SetCursorPos(*last_pointer); time.sleep(.5)
finally:
    if hwnd: u.PostMessageW(hwnd, 0x10, 0, 0)
    try: p.wait(5)
    except subprocess.TimeoutExpired: p.terminate(); p.wait(5)
    now = w.POINT(); u.GetCursorPos(c.byref(now))
    if last_pointer == (now.x, now.y): u.SetCursorPos(pointer.x, pointer.y)

trace = json.loads((out / 'frame-trace.json').read_text())
frames = [f for f in trace if f['phase'] not in ('enter', 'leave')]
intervals = [b['at_ms'] - a['at_ms'] for a,b in zip(frames, frames[1:]) if a['segment'] == b['segment']]
def percentile(xs, p): return sorted(xs)[round((len(xs)-1)*p)]
delays = []
for i, row in enumerate(trace):
    if row['phase'] == 'leave':
        for later in trace[i+1:]:
            if later['phase'] == 'enter': break
            if later['phase'] == 'closing': delays.append(later['at_ms'] - row['at_ms']); break
open_widths = [f['width'] for f in frames if f['phase'] == 'opening']
close_widths = [f['width'] for f in frames if f['phase'] == 'closing']
report = {'frames': len(frames), 'interval_median_ms': round(statistics.median(intervals),3),
    'interval_p95_ms': round(percentile(intervals,.95),3), 'interval_max_ms': round(max(intervals),3),
    'cadence_fps': round(1000/statistics.median(intervals),2),
    'render_p95_ms': round(percentile([f['render_ms'] for f in frames],.95),3),
    'leave_to_close_ms': [round(x,2) for x in delays], 'open_peak_width': round(max(open_widths),2),
    'close_min_width': round(min(close_widths),2),
    'method': 'Actual pointer enters and leaves only the test Luma window; 3 open/left/right/close cycles and close reversal. Times measured after UpdateLayeredWindow on the UI thread. Cadence is render submission, not a count of monitor-presented frames.'}
(out / 'motion-summary.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
(root / 'analysis/luma-latest-motion.txt').write_text(str(out), encoding='utf-8')
print(json.dumps(report, indent=2))
assert 15 <= report['interval_median_ms'] <= 19
assert report['interval_p95_ms'] < 25
assert 421 < report['open_peak_width'] < 435
assert 135 < report['close_min_width'] < 148
assert len(delays) >= 3 and max(delays) < 145
