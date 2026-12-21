import json, os, statistics, subprocess, tempfile, time
from pathlib import Path
from Xlib import X, display

home = Path(tempfile.mkdtemp())
apps = home / 'share/applications'
apps.mkdir(parents=True)
env = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home / 'share'), XDG_DATA_DIRS='/usr/share', GSK_RENDERER='cairo', GTK_A11Y='none', LANG='C.UTF-8')
for i, (name, icon) in enumerate([
    ('Studio Calendar', 'x-office-calendar'), ('Studio Camera', 'camera-photo'),
    ('Studio Documents', 'folder-documents'), ('Studio Mail', 'mail-unread'),
    ('Studio Music', 'audio-x-generic'), ('Studio Photos', 'image-x-generic'),
    ('Studio Settings', 'emblem-system'), ('Studio Terminal', 'utilities-terminal')
]):
    (apps / f'studio-{i}.desktop').write_text(f'[Desktop Entry]\nType=Application\nName={name}\nIcon={icon}-symbolic\nExec=/usr/bin/true\n')
reports = home / 'Reports'
reports.mkdir()
for name in ['Annual report 2025.pdf','Expense report.numbers','Quarterly report.pdf','report-notes.md']:
    (reports / name).touch()
screen = display.Display()
root = screen.screen().root
root.change_attributes(event_mask=X.SubstructureNotifyMask)
screen.sync()
def capture(query, name=None):
    while screen.pending_events():
        screen.next_event()
    start = time.perf_counter_ns()
    process = subprocess.Popen(['./dupin-linux','open','--query',query], env=env)
    try:
        while time.perf_counter_ns() - start < 5_000_000_000:
            if process.poll() is not None:
                raise RuntimeError(process.returncode)
            if not screen.pending_events():
                time.sleep(.0005)
                continue
            event = screen.next_event()
            if event.type != X.MapNotify:
                continue
            elapsed = (time.perf_counter_ns() - start) / 1e6
            geometry = event.window.get_geometry()
            if geometry.width < 400 or geometry.height < 200:
                continue
            if name:
                time.sleep(.7)
                subprocess.run(['import','-window',str(event.window.id),'evidence/'+name+'.png'],check=True)
            return elapsed
        raise RuntimeError('No application window mapped')
    finally:
        if process.poll() is None:
            process.terminate()
        process.wait()

capture('studio', 'linux-apps')
capture('~/Reports/', 'linux-files')
for i in range(992):
    (apps / f'fixture-{i}.desktop').write_text(f'[Desktop Entry]\nType=Application\nName=Fixture {i:04}\nExec=/usr/bin/true\n')
for i in range(100):
    folder = home / 'LibraryTest' / str(i)
    folder.mkdir(parents=True)
    for j in range(100):
        (folder / f'document-{i:03}-{j:03}.txt').touch()

def search(query, expected):
    start = time.perf_counter_ns()
    out = subprocess.check_output(['./dupin-linux','--search',query],env=env,timeout=10)
    elapsed = (time.perf_counter_ns()-start)/1e6
    assert expected in out, out[:250]
    return elapsed

samples = {}
for key, run in [('window',lambda: capture('')), ('apps',lambda: search('Fixture 0042',b'Fixture 0042')), ('files',lambda: search('file document-042-017',b'document-042-017.txt'))]:
    for _ in range(5):
        run()
    times = [run() for _ in range(50)]
    samples[key] = dict(median=statistics.median(times),p95=sorted(times)[47],ms=times)
    print(key, samples[key]['median'],samples[key]['p95'],flush=True)
Path('evidence/timings.json').write_text(json.dumps(samples,indent=2))
