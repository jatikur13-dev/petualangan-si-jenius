"""Build embedded PC data from a clean staging directory.

python pack.py STAGE Petualangan-Si-Jenius.exe game.pack --zip portable.zip
The game executable must be in the root of STAGE. No external files are added.
"""
from argparse import ArgumentParser
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import struct
import zlib

parser=ArgumentParser(description=__doc__)
parser.add_argument('stage',type=Path)
parser.add_argument('game',help='Nama EXE tanpa alamat folder')
parser.add_argument('output',type=Path)
parser.add_argument('--zip',type=Path,help='ZIP portabel dalam folder bernama sesuai versi')
args=parser.parse_args()
root=args.stage.resolve(strict=True)
exe=root/args.game
if not root.is_dir() or Path(args.game).name!=args.game or exe.suffix.lower()!='.exe' or not exe.is_file():
    parser.error('EXE utama harus ada langsung di folder paket.')
for output in (args.output,args.zip):
    if output and (output.exists() or output.resolve().is_relative_to(root)):
        parser.error('Pilih keluaran baru di luar folder paket.')
if args.zip and args.output.resolve()==args.zip.resolve():
    parser.error('Pilih dua nama keluaran berbeda.')
files=[]
names=set()
for p in root.rglob('*'):
    if p.is_symlink() or getattr(p,'is_junction',lambda:False)() or not p.resolve().is_relative_to(root):
        parser.error('Paket tidak menerima tautan atau berkas di luar folder.')
    if p.is_dir():continue
    rel=p.relative_to(root)
    if any(part.startswith('.') or part.rstrip('. ')!=part or ':' in part for part in rel.parts):
        parser.error('Nama berkas tersembunyi atau tidak valid di dalam paket.')
    name=rel.as_posix()
    if name.casefold() in names or len(name.encode('utf8'))>65535:
        parser.error('Nama berkas ganda atau terlalu panjang.')
    names.add(name.casefold())
    if not p.is_file() or p.stat().st_size>512*1024*1024:
        parser.error('Berkas tidak dapat dimasukkan ke paket.')
    files.append((p,name))
if len(files)>65535:parser.error('Terlalu banyak berkas.')
files.sort(key=lambda item:(item[0]!=exe,item[1]))
total=0
with args.output.open('xb') as out:
    out.write(struct.pack('<8sI',b'PSJ5PK01',len(files)))
    for p,name in files:
        raw=p.read_bytes()
        content=zlib.compress(raw)
        key=name.encode('utf8')
        out.write(struct.pack('<HII',len(key),len(raw),len(content)))
        out.write(key)
        out.write(content)
        total+=len(raw)
if args.zip:
    with ZipFile(args.zip,'x',compression=ZIP_DEFLATED) as archive:
        for p,name in files:
            member=ZipInfo('Petualangan Si Jenius 5.0/'+name)
            member.create_system=0
            member.external_attr=32
            archive.writestr(member,p.read_bytes(),compress_type=ZIP_DEFLATED)
print(f'{len(files)} berkas, {total} byte. EXE utama {files[0][1]}')
