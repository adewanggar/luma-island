"""Verify a greeting on two cold launches using an isolated owned profile."""
import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, time
from pathlib import Path

app, root = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root.mkdir(parents=True, exist_ok=True)
profile = root / 'profile'
profile.mkdir(exist_ok=True)
# Exercise normal startup, while leaving user features and clipboard untouched.
(profile / 'state.json').write_text(json.dumps({
    'Pages': [False] * 11, 'ContextFeatures': [False] * 6,
    'ContextAware': True, 'Expressions': True, 'Mascot': False,
    'LauncherEnabled': False, 'WaterReminders': False,
    'NetworkNotifications': False, 'DeviceNotifications': False,
}), encoding='utf-8')
u = c.windll.user32
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
u.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
u.IsWindowVisible.argtypes = [w.HWND]
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
env = {**os.environ, 'LUMA_DATA': str(profile), 'LUMA_TRACE_FRAMES': '1'}
env.pop('LUMA_SYNTHETIC_INPUT', None)
results = []
for run in range(2):
    p = subprocess.Popen([str(app)], env=env)
    found = []
    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def visit(h, _):
        pid = w.DWORD()
        u.GetWindowThreadProcessId(h, c.byref(pid))
        title = c.create_unicode_buffer(256)
        u.GetWindowTextW(h, title, 256)
        if pid.value == p.pid and title.value == 'Luma' and u.IsWindowVisible(h):
            found.append(h)
        return True
    try:
        deadline = time.monotonic() + 15
        while not found:
            assert p.poll() is None, 'Owned startup process exited before showing its notch'
            u.EnumWindows(visit, 0)
            if time.monotonic() > deadline:
                raise TimeoutError('Owned startup window did not appear')
            time.sleep(.04)
        time.sleep(2.6)
        u.PostMessageW(found[0], 0x10, 0, 0)
        assert p.wait(timeout=10) == 0
        trace = json.loads((profile / 'frame-trace.json').read_text(encoding='utf-8'))
        assert sum(f['phase'] == 'welcome' for f in trace) == 1
        (root / f'startup-{run + 1}-trace.json').write_text(json.dumps(trace), encoding='utf-8')
        results.append('PASS normal cold launch shows Welcome once' if run == 0 else
                       'PASS reopening the same profile after Exit shows Welcome again')
    finally:
        if p.poll() is None:
            if found:
                u.PostMessageW(found[0], 0x10, 0, 0)
            try:
                p.wait(timeout=8)
            except subprocess.TimeoutExpired:
                p.terminate()
                p.wait(timeout=5)
(root / 'startup-results.txt').write_text('\n'.join(results), encoding='utf-8')
print('\n'.join(results))
