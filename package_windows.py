from pathlib import Path
import zipfile, hashlib, tempfile, subprocess,sys
root=Path(__file__).resolve().parent
dest=root/'dist'/'SFH-Bevy-Windows-x64.zip'
def package():
    dest.parent.mkdir(exist_ok=True)
    files=['sfh-arena.exe']+['assets/'+s for s in ('clouds.png','mist.png','roster.png','fallen.png','book.ttf','title.ttf','weapons.csv','weapon_speed.csv','movement.txt')]
    for pattern in ('world/**/*.png','ui/**/*.png','fx/**/*.png','maps/**/*.png','audio/*.mp3'):
        files.extend(p.relative_to(root).as_posix() for p in (root/'assets').glob(pattern))
    with zipfile.ZipFile(dest,'w',zipfile.ZIP_DEFLATED,compresslevel=5) as z:
        for name in sorted(files):
            z.write(root/name,name)
    with zipfile.ZipFile(dest) as z:
        assert sorted(z.namelist())==sorted(files) and z.testzip() is None
    print(len(files),dest.stat().st_size,hashlib.sha256(dest.read_bytes()).hexdigest())
def test():
    with tempfile.TemporaryDirectory(prefix='sfh-check-') as d:
        with zipfile.ZipFile(dest) as z:
            z.extractall(d)
        result=subprocess.run([str(Path(d)/'sfh-arena.exe'),'--preview','bench'],cwd=d,timeout=110,capture_output=True)
        print(result.returncode, (result.stdout+result.stderr).decode(errors='replace')[-1500:])
        result.check_returncode()
if __name__=='__main__':
    test() if '--test' in sys.argv else package()
