"""Periksa bank bersumber: bentuk, panjang, sumber, dan keragaman soal.

python cek_materi.py            memeriksa semua folder bersumber
python cek_materi.py pjok ipas  memeriksa folder tertentu
Kebenaran fakta tidak diperiksa di sini. Buka tautan pada medan "sumber".
"""
from collections import Counter, deque
from pathlib import Path
import json
import re
import sys

BANK = Path(__file__).parent / 'bank'
BARU = ('pancasila', 'ipas', 'koding', 'pjok', 'musik', 'religiusitas')
PILIHAN = ('pilihan', 'bukan-kelompok', 'lengkapi', 'gambar')
AKSI = ('benar-salah', 'urutkan', 'pilah', 'jodohkan', 'jarum', 'cerita', 'robot', 'dengar')
HURUF = set('°²³·½×ÈÉèéê÷–‘’“”•…→−')
# Target 10.000 soal per pelajaran, dan paling banyak 1 dari 100 soal boleh sejenis.
SEJENIS = 34
ARAH = {'kanan': (1, 0), 'bawah': (0, 1), 'kiri': (-1, 0), 'atas': (0, -1)}


def beda(xs):
    return len({x.strip().lower() for x in xs}) == len(xs)


def langkah_robot(r):
    """Perintah paling sedikit (maju, belok kanan, belok kiri) atau None."""
    lebar, tinggi = r['petak']
    x, y, arah = r['awal']
    halang = {tuple(p) for p in r.get('halang', [])}
    mata = list(ARAH.values())
    awal = (x, y, mata.index(ARAH[arah]))
    antre, lihat = deque([(awal, 0)]), {awal}
    while antre:
        (x, y, d), n = antre.popleft()
        if [x, y] == r['tujuan']:
            return n
        a, b = x + mata[d][0], y + mata[d][1]
        maju = [(a, b, d)] if 0 <= a < lebar and 0 <= b < tinggi and (a, b) not in halang else []
        for s in maju + [(x, y, (d + 1) % 4), (x, y, (d - 1) % 4)]:
            if s not in lihat:
                lihat.add(s)
                antre.append((s, n + 1))
    return None


def cek_pilihan(r, salah):
    p = r['pilihan']
    if len(p) != 4 or not beda(p):
        salah('harus ada 4 pilihan berbeda')
    if r['jawaban'] not in p:
        salah('jawaban tidak ada di pilihan')
    if max(map(len, p)) > 38:
        salah('pilihan lebih dari 38 huruf')


def cek_bentuk(r, b, salah):
    if b in PILIHAN or b == 'dengar':
        cek_pilihan(r, salah)
        if b == 'dengar' and not 10 <= len(r['naskah']) <= 220:
            salah('naskah 10 sampai 220 huruf')
        if b == 'gambar' and not r['visual'].get('photo'):
            salah('gambar tanpa visual.photo')
    elif b == 'benar-salah':
        if not isinstance(r['jawaban'], bool):
            salah('jawaban harus true atau false')
    elif b == 'urutkan':
        u = r['urutan']
        if not 3 <= len(u) <= 5 or not beda(u) or max(map(len, u)) > 38:
            salah('urutan berisi 3 sampai 5 teks berbeda, paling panjang 38 huruf')
    elif b == 'pilah':
        k = r['keranjang']
        isi = [x for v in k.values() for x in v]
        if len(k) != 2 or min(map(len, k.values())) < 2 or not 4 <= len(isi) <= 8:
            salah('dua keranjang, masing-masing paling sedikit 2 isi, total 4 sampai 8')
        if not beda(isi) or max(map(len, isi)) > 28 or max(map(len, k)) > 24:
            salah('isi keranjang ganda atau terlalu panjang')
    elif b == 'jodohkan':
        p = r['pasangan']
        if not 3 <= len(p) <= 4 or not beda([a for a, _ in p]) or not beda([c for _, c in p]):
            salah('3 atau 4 pasangan, kedua sisi tidak boleh ganda')
        if max(len(x) for a in p for x in a) > 34:
            salah('teks pasangan lebih dari 34 huruf')
    elif b == 'jarum':
        rentang = r['sampai'] - r['dari']
        if not r['dari'] <= r['jawaban'] <= r['sampai']:
            salah('jawaban di luar garis')
        if not 0 < r['toleransi'] <= rentang / 8:
            salah('toleransi harus lebih dari 0 dan paling besar 1/8 garis')
    elif b == 'cerita':
        if not 2 <= len(r['langkah']) <= 4:
            salah('cerita berisi 2 sampai 4 langkah')
        for s in r['langkah']:
            cek_pilihan(s, salah)
            if len(s['soal']) > 100 or len(s['bahasan']) > 170:
                salah('teks langkah terlalu panjang')
    elif b == 'robot':
        n = langkah_robot(r)
        if not n or n > r['maks']:
            salah(f'robot tidak sampai dalam {r["maks"]} perintah (tercepat {n})')


def kunci_soal(r, b):
    return json.dumps([r['soal'].lower(), r['visual'], r.get('naskah'), r.get('jawaban') if b == 'jarum' else 0,
                       r.get('petak'), r.get('awal'), r.get('tujuan'), r.get('halang'),
                       sorted(r.get('urutan', [])), r.get('keranjang'), r.get('pasangan'),
                       sorted(r['pilihan']) if b == 'bukan-kelompok' else 0])


# Petunjuk yang menunjuk jawaban lewat ejaannya, bukan lewat pengetahuan.
EJAAN = re.compile(r'[Hh]uruf (pertama|awal|depan)nya (adalah )?[A-Z]\b|[Nn]amanya (berawalan|diawali|dimulai)( dengan)?( huruf)? [A-Z]\b|'
                   r'(terdiri atas|hanya|punya|ada) (dua|tiga|empat|lima|enam|tujuh|delapan|sembilan|\d+) huruf')


def bocor(r):
    """Alasan petunjuk membocorkan jawaban, atau None. Berlaku juga untuk baris lama."""
    if 'peraga' not in r['visual'] and any(EJAAN.search(p) for p in r['petunjuk']):
        return 'petunjuk menyebut huruf jawaban'
    j = r.get('jawaban')
    if not isinstance(j, str) or j.isdigit() or 'pilihan' not in r:
        return None
    kata = lambda x, s: re.search(rf'(?<!\w){re.escape(x)}(?!\w)', s, re.I)
    if kata(j, r['soal'] + ' ' + str(r['visual'].get('prompt', ''))):
        return None
    for p in r['petunjuk']:
        if kata(j, p) and not any(kata(x, p) for x in r['pilihan'] if x != j):
            return 'petunjuk menyebut jawaban'
    return None


KATA_TUGAS = set('yang dari dan atau pada untuk dengan dalam lebih paling oleh adalah karena tidak bukan saat itu ini di ke satu dua tiga'.split())


def topik_bocor(r):
    """Topik tampil di layar sebelum soal dijawab, jadi kata khas jawaban tidak boleh ada di sana."""
    j = r.get('jawaban')
    if not isinstance(j, str) or 'pilihan' not in r:
        return False
    kata = lambda t: set(re.findall(r'\w{2,}', t.lower())) - KATA_TUGAS
    khas = kata(j) - kata(' '.join(x for x in r['pilihan'] if x != j))
    return bool(khas) and khas <= kata(r['topik'])


# Bentuk yang terlalu rumit untuk anak SD. Satu soal hanya menanyakan satu hal.
BENTUK_RUMIT = re.compile(r'[Pp]ilih dua nomor|[Uu]rutan nomor|nomor 1 (dan 2|sampai 3)|1 dan 2,? (secara )?ber(urutan|turut-turut)')
# Kata orang dewasa. Padanannya ada di pc/bank/README.md.
KATA_DEWASA = re.compile(r'\b(seprovinsi|sampel|terkait|berurutan|antargagasan|dasanama|memasok|merupakan|terdapat|memperoleh|menggunakan|'
                         r'adapun|tersebut|(?<!-)besaran|massa|[fF](auna|lora) identitas|yang dimaksud|mewakili \d)\b', re.I)
# Bahan SMP ke atas.
BAHAN_SMP = re.compile(r'\bAPB[DN]\b|\bultrasoni|\binfrasoni|\baksial|rangka poros|\bsinovial|mitokondria|kromosom|(satelit|bulan) (Triton|Titan)|'
                       r'Fahrenheit|phrasal verb|heksadesimal|\bbiner\b|(\d|berapa) (volt|watt|joule|ampere|newton|hertz|kelvin|piksel)\b|massa jenis|'
                       r'\bmedian\b|\b(hipo|epi)sent|\bkuorum\b|\bisotop|\bosmosis\b', re.I)


def terlalu_sulit(r):
    """Alasan soal tidak cocok untuk anak SD, atau None. Berlaku untuk semua baris."""
    # Pilihan yang salah tidak dihitung: "James Watt" boleh menjadi pengecoh.
    semua = ' | '.join([r['soal'], str(r['visual'].get('prompt') or ''), str(r.get('jawaban')), *r['petunjuk'], r['bahasan']])
    if BENTUK_RUMIT.search(semua):
        return 'bentuk soal terlalu rumit'
    if m := KATA_DEWASA.search(semua):
        return f'kata orang dewasa "{m[0]}"'
    if m := BAHAN_SMP.search(semua):
        return f'bahan SMP "{m[0]}"'
    if ' → ' in ' '.join(r['petunjuk'] + [r['bahasan']]):
        return 'petunjuk dan bahasan harus kalimat, bukan tanda panah'
    return None


# Angka, satuan, dan tanda hitung tidak dihitung sebagai kata.
BUKAN_KATA = re.compile(r'\W*([\d.,:/]*\W*(mm|cm|m|km|cm²|m²|mg|g|kg|mL|ml|L|°C|°)?|Rp[\d.]+)\W*')


def terlalu_panjang(r, kelas):
    """Kelas 4 paling panjang 10 kata, kelas 5 dan 6 paling panjang 14 kata. Soal peraga dan cerita memuat datanya sendiri, jadi dihitung tiap kalimat."""
    kalimat = re.split(r'(?<=[.?!])\s+', r['soal']) if 'peraga' in r['visual'] or r.get('bentuk') in AKSI else [r['soal']]
    batas = 10 if kelas == '4' else 14
    n = max(sum(not BUKAN_KATA.fullmatch(k) for k in x.split()) for x in kalimat)
    return f'soal {n} kata, batas {batas}' if n > batas else None


def periksa(folder):
    galat, ingat, ids, soal_semua = [], [], {}, {}
    fakta_folder, fakta_luas = {}, {}
    print(f'\n{folder}')
    for berkas in sorted((BANK / folder).glob('*.jsonl')):
        # Di pelajaran lama, kelas-N.jsonl juga memuat baris tanpa sumber. Cukup dicatat agar tidak disalin.
        campur = folder not in BARU and not berkas.name.startswith('interaktif')
        boleh = AKSI if berkas.name.startswith('interaktif') else PILIHAN
        hitung, topik, awalan, fakta, jenis = Counter(), Counter(), Counter(), Counter(), Counter()
        benar = panjang = 0
        for no, baris in enumerate(berkas.read_text(encoding='utf-8').splitlines(), 1):
            if not baris.strip():
                continue
            salah = lambda t: galat.append(f'{folder}/{berkas.name}:{no} {t}')
            try:
                r = json.loads(baris)
                b = r.get('bentuk', 'pilihan')
                if alasan := bocor(r):
                    salah(f'{alasan}: {r["id"]}')
                if sulit := terlalu_sulit(r):
                    salah(f'{sulit}: {r["id"]}')
                if kepanjangan := terlalu_panjang(r, berkas.stem[-1]):
                    salah(f'{kepanjangan}: {r["id"]}')
                if topik_bocor(r):
                    salah(f'topik "{r["topik"]}" menyebut jawaban {r["jawaban"]}: {r["id"]}')
                if re.search(r'\bNone\b|Pulau Pulau', r['soal'] + r['bahasan'] + ' '.join(r['petunjuk'])):
                    salah(f'isi pola kosong atau ganda: {r["id"]}')
                if campur and '/luas/' not in r['id']:
                    soal_semua.setdefault(kunci_soal(r, b), r['id'])
                    continue
                if b not in boleh:
                    salah(f'bentuk {b} tidak untuk berkas ini')
                for m in ('id', 'topik', 'soal', 'bahasan', 'fakta', 'sumber'):
                    if not isinstance(r[m], str) or not r[m].strip():
                        salah(f'{m} kosong')
                if not r['petunjuk'] or not all(isinstance(x, str) and x.strip() for x in r['petunjuk']):
                    salah('petunjuk kosong')
                if not isinstance(r['visual'], dict) or r['bab'] not in ((1, 2, 3, 4, 5) if folder == 'jawa' and campur else (0,)):
                    salah('visual harus objek dan bab harus 0 (jawa 1 sampai 5)')
                if not r['id'].startswith(folder + '/') or r['id'] in ids:
                    salah(f'ID ganda atau salah awalan: {r["id"]}')
                ids[r['id']] = no
                if not re.match(r'https://\S+$|hitung$|bank-lama$', r['sumber']):
                    salah('sumber harus tautan https, "hitung", atau "bank-lama"')
                for m, batas in (('soal', 160 if b == 'cerita' else 100), ('bahasan', 170)):
                    if len(r[m]) > batas:
                        salah(f'{m} {len(r[m])} huruf, batas {batas}')
                if max(map(len, r['petunjuk'])) > 110 or len(r['visual'].get('prompt', '')) > 160:
                    salah('petunjuk lebih dari 110 atau prompt lebih dari 160 huruf')
                peraga = r['visual'].get('peraga')
                if peraga and (r['visual'].get('prompt') or len(peraga.get('hasil', '')) > 26):
                    salah('soal peraga tidak boleh memakai prompt, dan hasil paling panjang 26 huruf')
                if peraga and peraga['model'] == 'batang':
                    nama = peraga['nama']
                    if folder == 'jawa':
                        salah('peraga batang tidak terbaca di kartu Bahasa Jawa yang sempit; tulis datanya di prompt')
                    if len(nama) > 4 and max(len(x + y) for x, y in zip(nama, nama[1:])) > 80 // len(nama):
                        salah(f'nama batang yang berdampingan bersentuhan; paling banyak {80 // len(nama)} huruf bila batangnya {len(nama)}')
                if peraga and peraga['model'] == 'kartu':
                    # Teks "bawah" baru tampil sesudah dijawab, jadi angkanya harus ada di kartu atau tepat sesudah namanya di soal.
                    for nama, teks in zip(peraga['kartu'], peraga.get('bawah', [])):
                        if re.search(r'\d', teks) and not re.search(r'\d', nama) and not re.search(re.escape(nama) + r' \d', r['soal']):
                            salah(f'angka "{teks}" milik kartu {nama} baru tampil sesudah dijawab; tulis di soal')
                if peraga and peraga['model'] == 'roda' and re.match(r'\d+ kali$', r['jawaban']):
                    # Puluhan gigi kecil terlalu lama dihitung di gambar.
                    if not all(re.search(rf'\b{g}\b', r['soal']) for g in (peraga['gigi'][0], peraga['gigi'][-1])):
                        salah('soal hitungan roda gigi harus menuliskan jumlah gigi roda pertama dan terakhir')
                if peraga and peraga['model'] == 'tuas':
                    # Berat dan jarak tertulis di papan sejak awal. Hanya berat kanan yang bisa ditutup, dengan "tanya": true.
                    (bk, jk), (bn, jn) = peraga['kiri'], peraga['kanan']
                    label = [x for x in (f'{bk} kg', f'{jk} m') if x not in r['soal']] + [f'{jn} m'] + [f'{bn} kg'] * (not peraga.get('tanya'))
                    if r['jawaban'].removeprefix('Jarak ') in label:
                        salah('jawaban sudah tertulis di papan tuas; untuk berat kanan pakai "tanya": true')
                aneh = {c for c in baris if ord(c) > 126 and not (folder == 'jawa' and 'ꦀ' <= c <= '꧟')} - HURUF
                if aneh:
                    salah(f'huruf tidak didukung {sorted(aneh)}')
                cek_bentuk(r, b, salah)
                kunci = kunci_soal(r, b)
                if kunci in soal_semua:
                    salah(f'soal sama dengan {soal_semua[kunci]}')
                soal_semua[kunci] = r['id']
                hitung[b] += 1
                topik[r['topik']] += 1
                fakta[r['fakta']] += 1
                if '/luas/' in r['id']:
                    jenis[r['jenis']] += 1
                    luas = fakta_luas.setdefault(r['fakta'], r)
                    if luas is not r and r['sumber'] != 'hitung':
                        salah(f'fakta {r["fakta"]} sudah dipakai {luas["id"]}')
                awalan[' '.join(re.sub(r'\d[\d.,]*', '#', r['soal'].lower()).split()[:4])] += 1
                lama = fakta_folder.setdefault(r['fakta'], berkas.stem[-1])
                if folder in BARU and lama != berkas.stem[-1]:
                    ingat.append(f'fakta {r["fakta"]} dipakai di kelas {lama} dan {berkas.stem[-1]}')
                if b == 'benar-salah':
                    benar += r['jawaban'] is True
                if b in PILIHAN or b == 'dengar':
                    lain = [len(x) for x in r['pilihan'] if x != r['jawaban']]
                    panjang += len(r['jawaban']) > max(lain)
                    # Petunjuk yang menyebut jawaban membuat soal tidak ada gunanya.
                    if len(r['jawaban']) > 3 and any(r['jawaban'].lower() in p.lower() for p in r['petunjuk']):
                        salah('petunjuk membocorkan jawaban')
            except (KeyError, TypeError, ValueError, AttributeError) as e:
                salah(f'{type(e).__name__}: {e}')
        n = sum(hitung.values())
        if not n:
            continue
        print(f'  {berkas.name}: {n} soal, {len(fakta)} fakta, {len(topik)} topik, {dict(hitung)}')
        if jenis:
            print(f'    luas: {sum(jenis.values())} soal, {len(jenis)} jenis')
        for j, k in jenis.items():
            if k > SEJENIS:
                galat.append(f'{folder}/{berkas.name} jenis {j} dipakai {k} kali, batas {SEJENIS}')
        if hitung['benar-salah'] > 5 and not .35 <= benar / hitung['benar-salah'] <= .65:
            ingat.append(f'{berkas.name}: benar {benar} dari {hitung["benar-salah"]} soal benar-salah')
        abcd = sum(hitung[b] for b in PILIHAN)
        if abcd and panjang / abcd > .4:
            ingat.append(f'{berkas.name}: jawaban benar paling panjang pada {panjang} dari {abcd} soal')
        for a, k in awalan.items():
            if folder in BARU and k > max(4, n // 12):
                ingat.append(f'{berkas.name}: {k} soal diawali "{a}"')
        for f, k in fakta.items():
            if folder in BARU and k > 2:
                ingat.append(f'{berkas.name}: fakta {f} dipakai {k} kali')
    for x in galat:
        print('  SALAH', x)
    for x in sorted(set(ingat)):
        print('  INGAT', x)
    return len(galat)


def singkat(r):
    """Batas mode Tarung: soal terbaca sambil bertarung, bahasan tampil tiga detik."""
    soal = r['soal'] + r['visual'].get('prompt', '')
    return (len(soal) <= 60 and '\n' not in soal and len(r['bahasan']) <= 90
            and max(map(len, r['pilihan'])) <= 15)


def periksa_tarung(folder):
    """Soal singkat menempel di kelas-N.jsonl dengan ID <pelajaran>/tarung/..."""
    galat = 0
    for berkas in sorted((BANK / folder).glob('kelas-*.jsonl')):
        semua = [json.loads(x) for x in berkas.read_text(encoding='utf-8').splitlines() if x.strip()]
        baru = [r for r in semua if '/tarung/' in r['id']]
        ids, isi = Counter(r['id'] for r in semua), Counter()
        for r in baru:
            isi[json.dumps([r['soal'], r['visual'], r['jawaban'], sorted(r['pilihan'])])] += 1
            sebab = [t for t, ya in (
                ('terlalu panjang untuk Tarung', not singkat(r)),
                ('ID ganda', ids[r['id']] > 1),
                ('pilihan kembar', len({x.lower() for x in r['pilihan']}) != 4),
                ('jawaban tidak ada di pilihan', r['jawaban'] not in r['pilihan']),
                ('bab jawa harus 2 sampai 5', folder == 'jawa' and r['bab'] not in (2, 3, 4, 5)),
                ('fakta atau sumber kosong', not r['fakta'] or not re.match(r'https://\S+$|hitung$|bank-lama$', r['sumber'])),
                ('petunjuk membocorkan jawaban', len(r['jawaban']) > 3 and any(r['jawaban'].lower() in p.lower() for p in r['petunjuk'])),
            ) if ya]
            galat += len(sebab)
            for t in sebab:
                print(f'  SALAH {r["id"]} {t}')
        kembar = sum(k - 1 for k in isi.values())
        galat += kembar
        if baru:
            cukup = sum(singkat(r) for r in semua if len(r.get('pilihan') or []) == 4)
            print(f'  {berkas.name}: {len(baru)} soal Tarung, {len({r["fakta"] for r in baru})} fakta, '
                  f'{len({r["soal"] for r in baru})} kalimat, {kembar} kembar, {cukup} soal di kelas ini cukup singkat')
    return galat


if __name__ == '__main__':
    assert langkah_robot({'petak': [4, 4], 'awal': [0, 0, 'kanan'], 'tujuan': [2, 1]}) == 4
    contoh = lambda soal, bahasan='Ya.': {'soal': soal, 'visual': {}, 'petunjuk': ['Ingat lagi.'], 'bahasan': bahasan}
    assert terlalu_sulit(contoh('Mana urutan nomor yang benar?')) and terlalu_sulit(contoh('Kota mana yang seprovinsi?'))
    assert terlalu_sulit(contoh('Apa itu suhu 0 kelvin?')) and terlalu_sulit(contoh('Apa ini?', 'Air → es.'))
    assert not terlalu_sulit(contoh('Siapa panglima yang ditandu?', 'Ia tetap berjuang walau sakit.'))
    assert terlalu_panjang(contoh('satu ' * 11), '4') and not terlalu_panjang(contoh('satu ' * 11), '5')
    assert not terlalu_panjang(contoh('Keliling persegi panjang 13 cm × 6 cm adalah 19 cm.'), '4')
    assert topik_bocor({'topik': 'Serbuk sari', 'jawaban': 'Serbuk sari', 'pilihan': ['Serbuk sari', 'Angin']})
    assert not topik_bocor({'topik': 'Hutan dan laut', 'jawaban': 'Di laut', 'pilihan': ['Di laut', 'Laut dan hutan']})
    assert langkah_robot({'petak': [2, 1], 'awal': [0, 0, 'kanan'], 'tujuan': [1, 0], 'halang': [[1, 0]]}) is None
    sys.stdout.reconfigure(encoding='utf-8')
    pilih = sys.argv[1:] or sorted(p.name for p in BANK.iterdir() if p.is_dir())
    n = sum(periksa(f) + periksa_tarung(f) for f in pilih)
    print(f'\n{n} kesalahan')
    sys.exit(n > 0)
