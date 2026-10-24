"""Test the real installer script with a private AppId and no user shortcuts/Run changes."""
import re, subprocess, sys, uuid, winreg
from pathlib import Path

workspace = Path(__file__).resolve().parents[1]
root = Path(sys.argv[1]).resolve()
assert root.is_relative_to(workspace / 'analysis')
root.mkdir(parents=True, exist_ok=True)
guid = str(uuid.uuid4()).upper()
key = 'Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{' + guid + '}_is1'
destination = root / 'installed'
source = (workspace / 'installer/Luma.iss').read_text(encoding='utf-8')
for section in ('Icons', 'Registry', 'Run'):
    source = re.sub(r'\[' + section + r'\][\s\S]*?(?=\[|\Z)', '', source)
source = source[:source.index('function InitializeUninstall')]
source += '\nfunction InitializeUninstall(): Boolean;\nbegin Result := True; end;\n'
source = source.replace('AppName=Luma', 'AppName=Luma Installer Verification')
source = source.replace('AppMutex=Luma.SingleInstance', 'AppMutex=Luma.Installer.Verification.' + guid)
source = source.replace('DefaultDirName={localappdata}\\Programs\\Luma', 'DefaultDirName=' + str(root / 'unused-default'))
# Resolve source files from the script's original location before relocating it.
source = source.replace('..\\', str(workspace) + '\\')
source = source.replace('procedure CurPageChanged(CurPageID: Integer);\nbegin',
    'procedure CurPageChanged(CurPageID: Integer);\nbegin\n' +
    "  Log('VERIFY welcome=' + WizardForm.WelcomeLabel1.Caption);\n" +
    "  Log('VERIFY finished=' + WizardForm.FinishedHeadingLabel.Caption);\n")
source = source.replace("WizardForm.NextButton.Caption := '&' + InstallAction;",
    "begin WizardForm.NextButton.Caption := '&' + InstallAction; Log('VERIFY button=' + InstallAction); end;")
script = root / 'fixture.iss'
script.write_text(source, encoding='utf-8-sig')
compiler = workspace / 'tools/innosetup/tools/ISCC.exe'
results = []
current_version = re.search(r'^version = "([^"]+)"', (workspace / "Cargo.toml").read_text(), re.M)[1]

def compile_version(version, name):
    subprocess.run([str(compiler), '/Q', '/O' + str(root), '/F' + name,
        '/DLumaVersion=' + version, '/DLumaGuid=' + guid, str(script)], check=True)
    return root / (name + '.exe')

def install(exe, name, first=False):
    log = root / (name + '.log')
    # SILENT still traverses the wizard pages; it shows only this test's progress window.
    arguments = [str(exe), '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/LOG=' + str(log)]
    if first: arguments += ['/DIR=' + str(destination), '/TASKS=startup']
    completed = subprocess.run(arguments, timeout=45)
    assert completed.returncode == 0, (name, completed.returncode)
    return log.read_text(encoding='utf-8-sig', errors='replace')

def registered_version():
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as handle:
        return winreg.QueryValueEx(handle, 'DisplayVersion')[0]

def previous_tasks():
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as handle:
        return winreg.QueryValueEx(handle, 'Inno Setup: Selected Tasks')[0]

try:
    old = compile_version('1.6.5', 'previous')
    new = compile_version(current_version, 'current')
    first = install(old, 'first-install', first=True)
    assert 'First Luma installation' in first and registered_version() == '1.6.5'
    results.append('PASS clean install uses the new Luma welcome text and registers its version')
    sentinel = destination / 'keep-fixture.txt'
    sentinel.write_text('Keep this unrelated file during updates.', encoding='utf-8')
    profile = root / 'profile'; profile.mkdir(exist_ok=True)
    preferences = profile / 'state.json'
    preferences.write_text('{"BottleMl":450,"GoalMl":2500,"Mascot":false}', encoding='utf-8')
    before = preferences.read_bytes()
    updated = install(new, 'upgrade')
    assert f'Existing Luma 1.6.5 detected; Update to {current_version}' in updated
    assert 'VERIFY welcome=Update Luma.' in updated and 'VERIFY button=Update' in updated
    assert 'VERIFY finished=Luma, brought up to date.' in updated
    assert registered_version() == current_version and sentinel.exists()
    assert not (root / 'unused-default').exists() and 'startup' in previous_tasks()
    assert preferences.read_bytes() == before
    assert (destination / 'Luma.exe').read_bytes() == (workspace / 'dist/Luma/Luma.exe').read_bytes()
    results.append('PASS Update shows both versions, reuses the previous folder/tasks and replaces the executable while preserving files/preferences')
    reinstalled = install(new, 'reinstall')
    assert f'Reinstall to {current_version}' in reinstalled and 'VERIFY button=Reinstall' in reinstalled
    assert sentinel.exists()
    results.append('PASS same-version install is identified as Reinstall and preserves existing files')
    older = install(old, 'older-version')
    assert 'Install older version to 1.6.5' in older and 'VERIFY button=Install older version' in older
    results.append('PASS an older installer explicitly identifies the older-version operation')
    (root / 'installer-test-results.txt').write_text('\n'.join(results), encoding='utf-8')
    print('\n'.join(results))
finally:
    uninstaller = destination / 'unins000.exe'
    if uninstaller.exists():
        subprocess.run([str(uninstaller), '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'], timeout=30, check=True)
