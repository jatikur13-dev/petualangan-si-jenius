"""Simpan soal yang keluar dari bank SD ke bank-smp/. Gim tidak membaca folder itu.

python simpan_smp.py v5.3.0    (versi lama tempat soal itu masih ada)
"""
import json
import subprocess
import sys
from pathlib import Path

AKAR = Path(__file__).parent


def baris(nama, teks):
    """Di bank lama satu ID bisa berisi soal lain di tiap kelas, jadi kuncinya pelajaran, kelas, lalu ID."""
    _, pelajaran, berkas = nama.split('/')
    kelas = berkas.removesuffix('.jsonl')[-1]
    return {(pelajaran, kelas, json.loads(b)['id']): b for b in teks.splitlines() if b.strip()}


def git(*perintah):
    return subprocess.run(['git', *perintah], cwd=AKAR, capture_output=True, check=True).stdout.decode('utf-8')


def kunci(folder):
    semua = (AKAR / folder).glob('*/*.jsonl')
    return {k for f in semua for k in baris(f.relative_to(AKAR).as_posix(), f.read_text('utf-8'))}


aman = kunci('bank') | kunci('bank-smp')
masuk = 0
lama = [n for n in git('ls-tree', '-r', '--name-only', sys.argv[1], 'bank').split() if n.endswith('.jsonl')]
# kelas-N lebih dulu daripada interaktif-N, karena sebagian soalnya sama.
for nama in sorted(lama, key=lambda n: 'kelas-' not in n):
    baru = {k: b for k, b in baris(nama, git('show', f'{sys.argv[1]}:./{nama}')).items() if k not in aman}
    if baru:
        tujuan = AKAR / nama.replace('bank/', 'bank-smp/', 1)
        tujuan.parent.mkdir(parents=True, exist_ok=True)
        with tujuan.open('a', encoding='utf-8', newline='\n') as f:
            f.writelines(b + '\n' for b in baru.values())
        aman |= baru.keys()
        masuk += len(baru)
assert not kunci('bank') & kunci('bank-smp'), 'ada soal di dua tempat'
print(masuk, 'soal masuk,', len(kunci('bank-smp')), 'tersimpan')
