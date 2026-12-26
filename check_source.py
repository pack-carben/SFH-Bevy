from pathlib import Path
import tempfile, shutil, subprocess, re, os

root = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix='arena-check-') as temp:
    work = Path(temp)
    for name in ('Cargo.toml','Cargo.lock'):
        shutil.copy(root/name,work)
    src = work/'src'
    src.mkdir()
    for path in (root/'src').glob('*.rs'):
        shutil.copy(path,src)
    def stub(name, text):
        (src/(name+'.rs')).write_text(text,encoding='utf8')
    stub('catalog','pub const ARMS:[Arm;66]=[const {Arm{class:0,kind:"",range:0.,accuracy:0.,force:0.,split:0.,reduce:0.,reflect:0.,splash:0.,crit:0.,bonus:0.}};66];')
    stub('nodes','static NODES:[&[(u8,f32,f32)];9]=[&[];9];')
    stub('optics','pub const OPTICS:[Optics;66]=[Optics{vision:0.,kind:Kind::None,layers:[(0.,0,0.);2]};66];')
    stub('supply_data','const NODES:&[(usize,usize,f32,f32,f32,f32)]=&[];')
    stub('stages','pub static STAGES:[Stage;15]=[const {Stage{mode:0,goal:0,map:0,title:"",desc:"",pre:&[],post:&[],allies:0,enemies:0}};15];')
    stub('weapon_frames','pub const FRAMES:[(usize,usize,usize,usize,u16);66]=[(0,0,0,0,1);66]; pub const HEAD_BONUS:[f32;66]=[0.;66];')
    names=sorted(set(re.findall(r'\b[SV]_\w+', (src/'mix.rs').read_text(encoding='utf8'))))
    stub('sound_bank','#[allow(non_camel_case_types)] #[derive(Clone,Copy,Debug,PartialEq,Eq)] enum Clip {'+','.join(names)+'} use Clip::*; const FILES:&[&str]=&["";'+str(len(names))+']; const RADIO:[Clip;16]=[S_Click;16]; const GUNS:[(Clip,Clip,Clip);66]=[(S_Click,S_Click,S_Click);66];')
    for path in src.glob('*.rs'):
        for name in re.findall(r'include_(?:bytes|str)!\("\.\./assets/([^"]+)"\)',path.read_text(encoding='utf8')):
            data=(work/'assets'/name).resolve()
            assert work.resolve() in data.parents
            data.parent.mkdir(parents=True,exist_ok=True)
            data.write_bytes(bytes((408*9+607*8)*24) if name=='poses.bin' else b'')
    os.environ.setdefault('CARGO_TARGET_DIR',str(root/'target'))
    subprocess.run(['cargo','check','--tests','--locked'],cwd=work,check=True)
