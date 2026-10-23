"""Reproducible sampled working-set comparison. Requires psutil on Windows."""
import ctypes as c
from ctypes import wintypes as w
import datetime, json, os, statistics, subprocess, time
from pathlib import Path
import psutil

root = Path(__file__).resolve().parents[1]
out = root / 'analysis' / ('luma-memory-' + datetime.datetime.now().strftime('%Y%m%d-%H%M%S'))
out.mkdir(parents=True)
native = root / 'dist/Luma/Luma.exe'
original = root / 'original/{app}/nusa.exe'
u = c.windll.user32
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
callback_type = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
def stop(p):
    @callback_type
    def callback(hwnd, _):
        pid = w.DWORD()
        u.GetWindowThreadProcessId(hwnd, c.byref(pid))
        if pid.value == p.pid:
            u.PostMessageW(hwnd, 0x10, 0, 0)
        return True
    if p.poll() is None:
        u.EnumWindows(callback, 0)
        try: p.wait(4)
        except subprocess.TimeoutExpired:
            p.terminate()
            p.wait(4)

def measure(name, exe, mode):
    data = out / (name + '-' + mode)
    data.mkdir()
    local, roaming = data / 'Local', data / 'Roaming'
    local.mkdir(); roaming.mkdir()
    env = {**os.environ, 'LUMA_DATA': str(data / 'Luma'), 'LOCALAPPDATA': str(local), 'APPDATA': str(roaming)}
    p = subprocess.Popen([str(exe)], cwd=data, env=env)
    try:
        time.sleep(8)
        proc = psutil.Process(p.pid)
        proc.cpu_percent(None)
        samples = []
        for _ in range(5):
            time.sleep(.5)
            m = proc.memory_info()
            samples.append({'working_set_bytes': m.rss, 'private_bytes': m.private, 'cpu_percent': proc.cpu_percent(None), 'threads': proc.num_threads()})
        row = {'app': name, 'mode': mode, 'exe_bytes': exe.stat().st_size, 'samples': samples,
               'working_set_mib_median': round(statistics.median(x['working_set_bytes'] for x in samples) / 1048576, 2),
               'private_mib_median': round(statistics.median(x['private_bytes'] for x in samples) / 1048576, 2)}
        print(json.dumps(row), flush=True)
        return row
    finally: stop(p)

rows, fixture = [], None
try:
    for name, exe in [('Luma Rust', native), ('Original Rust', original)]:
        rows.append(measure(name, exe, 'idle'))
    fixture_data = out / 'fixture'
    fixture = subprocess.Popen([str(native), '--media-fixture'], env={**os.environ, 'LUMA_DATA': str(fixture_data)}, cwd=out)
    deadline = time.monotonic() + 20
    while not (fixture_data / 'ready.txt').exists():
        if fixture.poll() is not None or time.monotonic() > deadline: raise RuntimeError('Fixture unavailable')
        time.sleep(.1)
    check_data = out / 'media-check'
    subprocess.run([str(native), '--media-check'], env={**os.environ, 'LUMA_DATA': str(check_data)}, check=True, timeout=30)
    for name, exe in [('Luma Rust', native), ('Original Rust', original)]:
        rows.append(measure(name, exe, 'music'))
finally:
    if fixture: stop(fixture)
report = {'date': datetime.datetime.now().isoformat(), 'method': 'Collapsed panel; 8 s warmup; 5 samples at 0.5 s. Working set includes shared pages. Private bytes are committed private memory, not private working set. Same separate silent 120 s SMTC player for both music runs; player memory excluded. No working-set trimming. Fresh isolated data folders. One process at a time.', 'rows': rows}
(out / 'memory.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
(root / 'analysis/luma-latest-memory.txt').write_text(str(out), encoding='utf-8')
print('REPORT ' + str(out), flush=True)
