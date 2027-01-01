# Mengelola bank soal PC

Tutup game sebelum mengubah data. Cadangkan berkas asli di luar folder bank. Gunakan penyunting teks UTF-8 seperti VS Code. Setiap baris berisi satu objek JSON yang utuh. Tidak ada koma pemisah antarbaris. Baris kosong dilewati.

| Materi | Folder |
|---|---|
| Geografi dan peta buta | `geo`, `map` |
| Matematika dan soal sehari-hari | `math`, `daily` |
| IPA, sejarah, pengetahuan umum | `ipa`, `sejarah`, `umum` |
| Bahasa Indonesia, Inggris, Jawa | `id`, `en`, `jawa` |
| Listening lintas kelas | `listening/kata.jsonl` |

Setiap folder pelajaran memiliki `kelas-4.jsonl`, `kelas-5.jsonl`, dan `kelas-6.jsonl`. Folder pelajaran baru adalah `pancasila`, `ipas`, `koding`, `pjok`, `musik`, dan `religiusitas`. Koding hanya punya kelas 5 dan 6, jadi kelas 4 memakai soal kelas 5. Campuran mengambil soal dari semua pelajaran selain Listening, yang memakai daftar kata tersendiri.

## Soal yang disimpan untuk SMP

Soal yang keluar dari bank SD tidak dibuang. Soal itu pindah ke `../bank-smp`, dengan susunan folder dan bentuk baris yang sama. Game tidak membaca folder itu, dan pemasang tidak membawanya. Isinya belum disaring: ada yang setingkat SMP, ada juga yang dulu keluar karena terlalu mirip atau bahasanya kaku.

Sesudah mengeluarkan soal dari `bank`, jalankan perintah ini dari folder `pc`. Isi dengan tag atau commit yang masih memuat soalnya.

```
python simpan_smp.py v5.4.0
```

## Menambah satu soal

Misalnya tambahkan baris ini ke `ipa/kelas-4.jsonl`.

```json
{"id":"ipa/daun/001","topik":"Tumbuhan","soal":"Bagian mana yang paling banyak membuat makanan pada tanaman mangga?","pilihan":["Daun","Akar","Batang","Bunga"],"jawaban":"Daun","petunjuk":["Cari bagian yang lebar dan hijau."],"bahasan":"Daun menangkap cahaya matahari untuk membuat makanan bagi tanaman.","visual":{},"bab":0}
```

- Pertahankan ID saat menyunting. Untuk menambah soal, gunakan ID baru yang unik dalam berkas itu. Untuk mengeluarkan soal, hapus satu baris utuh, lalu simpan soalnya untuk SMP (lihat bagian berikut).
- Tulis empat pilihan berbeda. Isi jawaban harus sama persis dengan salah satunya. Urutan diacak saat dimainkan.
- Petunjuk berbentuk daftar teks. Tulis bahasan singkat yang menjelaskan mengapa jawabannya benar.
- Gunakan `visual.prompt` untuk bacaan atau tabel, `visual.photo` untuk nama foto tanpa ekstensi di assets/foto, atau `visual.diagram` untuk kunci gambar di assets/math4.json dan berkas sejenis. Untuk peta, ikuti contoh data wilayah, pin, koordinat, dan pilihan nama kota dalam bank map.
- Gunakan `visual.peraga` untuk model 3D yang bergerak. Lihat bagian Peraga 3D di bawah.
- Khusus Jawa, bab 1 sampai 5 berturut-turut berarti aksara, unggah-ungguh, pewayangan, kawruh basa, dan kasusastran.
- Khusus Listening, `visual.audio` berisi nama berkas tanpa ekstensi, misalnya `listen`. Sediakan audio/listen.wav dari ElevenLabs dengan artikulasi jelas, PCM 16-bit mono 22.050 Hz. Gunakan huruf Latin, angka, garis bawah atau tanda hubung pada nama berkas.
- Sisakan variasi soal yang cukup untuk kedua pemain. Saat persediaan habis, permainan mengocok lagi. Jumlah baris bisa berubah tanpa kompilasi ulang.

## Bahasa dan tingkat soal

Pemainnya anak kelas 4 sampai 6. Mereka membaca soal sambil dikejar waktu, jadi soal yang panjang atau berbelit tidak dipakai.

- Tingkatnya mengikuti buku siswa SD. Bahan SMP tidak dipakai, dan bahan kelas 6 tidak dipakai di kelas 4.
- Satu soal berisi satu pertanyaan, berupa kalimat utuh. Usahakan paling banyak 10 kata untuk kelas 4 dan 14 kata untuk kelas 5 dan 6.
- Jangan membuat bentuk "pilih dua nomor", "urutan nomor", atau "sampel di atas".
- Petunjuk dan bahasan ditulis sebagai kalimat, bukan dengan tanda panah.

| Jangan | Pakai |
|---|---|
| seprovinsi | satu provinsi |
| fauna identitas, flora identitas | hewan khas, tanaman khas |
| massa | berat |
| besaran | yang diukur |
| berurutan | berturut-turut |
| memasok | mengirim |
| merupakan, terdapat, memperoleh, menggunakan | adalah, ada, mendapat, memakai |
| yang dimaksud, tersebut, terkait | sebut langsung benda atau orangnya |

`cek_materi.py` menolak bentuk, kata, dan istilah SMP yang paling sering muncul. Kata yang lolos dari daftar itu tetap perlu dibaca orang.

## Peraga 3D

Model digambar dan digerakkan langsung oleh mesin permainan, jadi tidak perlu berkas gambar. Sebelum dijawab, model menunjukkan teka-tekinya. Setelah dijawab, waktu berhenti 2,4 detik dan model memperagakan alasannya. Satu dari empat soal memakai peraga selama persediaannya masih ada.

```json
"visual":{"peraga":{"model":"roda","gigi":[20,10,14],"arah":"kanan","hasil":"searah"}}
```

`hasil` boleh kosong. Isinya tulisan pendek (paling banyak 26 huruf) yang muncul di akhir peragaan. Jangan menulis `prompt` pada soal yang memakai peraga, karena tidak akan tampil.

| `model` | Medan | Peragaan setelah dijawab |
|---|---|---|
| `tumpukan` | `tinggi`: baris dari belakang ke depan berisi tinggi tumpukan 0 sampai 5, paling besar 5 × 5. `depan` atau `atas`: `true` bila soalnya tentang tampak depan atau tampak atas | Lapisan terpisah dan dihitung, atau kamera berpindah ke depan atau ke atas |
| `bangun` | `bangun`: `kubus`, `balok`, `prisma-3`, `prisma-5`, `prisma-6`, `limas-3` sampai `limas-6`, `tabung`, `kerucut`, `bola`. `sorot`: `sisi`, `rusuk`, atau `sudut` (tidak untuk tabung, kerucut, bola) | Bagian yang disorot dihitung satu per satu |
| `jaring` | `petak`: enam [x, y]. `huruf`: enam teks. `sorot`: dua nomor petak yang berhadapan, mulai dari 0 | Jaring terlipat menjadi kubus |
| `roda` | `gigi`: banyak gigi tiap roda, 6 sampai 40, paling banyak 5 roda. `arah` roda A: `kanan` (searah jarum jam) atau `kiri` | Semua roda berputar |
| `timbangan` | `kiri`, `kanan`: daftar `["kubus", 3]`, `["bola", 2]`, `["tabung", 1]`, `["kerucut", 1]`, `["kg", 6]`. `miring`: −1 sampai 1, positif berarti sisi kanan turun. `tebak`: `true` agar baru miring setelah dijawab | |
| `tuas` | `kiri`, `kanan`: [berat 1 sampai 10, jarak 1 sampai 4]. `tanya`: `true` bila yang ditanyakan berat kanan, agar tertulis "? kg" sampai dijawab | Papan miring ke sisi yang lebih kuat |
| `dadu` | `dadu`: 1 sampai 3 dadu berisi titik [atas, depan, kanan]. `samping`: `true` bila soalnya tentang sisi belakang atau kiri | Dadu berguling dan sisi bawah terlihat, atau berputar ke samping |
| `pecahan` | `potong` 2 sampai 12, `ambil` | Potongan terangkat |
| `jam` | `jam`, `menit`, `tambah` menit (boleh negatif) | Jarum berputar sebanyak `tambah` |
| `robot` | `petak` [lebar, tinggi] paling besar 7 × 5, `awal` [x, y, arah], `halang`, `titik` {"A": [x, y]}, `program` berisi M (maju), K (kanan), L (kiri) | Robot menjalankan program |
| `rangkaian` | `cabang`: 1 sampai 3 jalur paralel berisi nama lampu, `buka`, atau `tutup`. `lepas`: nama lampu yang dilepas | Lampu yang jalurnya utuh menyala |
| `planet` | `sorot`: 0 Merkurius sampai 7 Neptunus | Nama planet muncul |
| `bulan` | `fase`: 0 baru, 1 sabit, 2 separuh, 3 cembung, 4 purnama, lalu 5 sampai 7 kebalikannya | |
| `zat` | `dari`, `ke`: `padat`, `cair`, `gas`. `ulang`: `true` agar perubahannya diputar terus sebelum dijawab | Partikel berubah wujud |
| `kartu` | `kartu`: 2 sampai 7 kata, `urut`: nomor kartu dalam urutan benar mulai dari 0 (kartu yang tidak disebut akan jatuh), `bawah`: keterangan tiap kartu (boleh kosong), baru tampil sesudah dijawab, jadi angkanya harus tertulis juga di soal. Jumlah lebar `0,56 + 0,16 × banyak huruf` paling besar 7,6 | Kartu menyusun diri |
| `batang` | `nilai`, `nama`: 2 sampai 6 batang, `skala`: nilai satu balok (paling banyak 8 balok), `sorot`: nomor batang yang angkanya muncul. Bila batangnya lima atau lebih, dua nama yang berdampingan paling banyak 16 huruf (enam batang: 13 huruf). Jangan dipakai di Bahasa Jawa, karena kartunya sempit | Angka batang muncul |
| `balap` | `mobil`: 2 sampai 4 × [nama, laju, jarak awal], `jarak`, `lama`, `satuan` | Mobil melaju selama `lama`, lalu jaraknya muncul |
| `gelas` | `isi`: paling banyak 3 gelas, `penuh`, `garis` (nilai garis kecil), `angka` (nilai antarangka), `gabung`: `true` agar semua dituang ke gelas kosong | Angka muncul atau air dituang |
| `apung` | `benda`: 1 sampai 4 × [nama, massa jenis dibanding air] | Benda jatuh ke air, lalu terapung, melayang, atau tenggelam |
| `pulau` | `pulau`: nomor bentuk di `assets/nusantara-atlas.json`, `kota`: [label sebelum, label sesudah, bujur, lintang] | Pulau terangkat dan label berganti |

`--cek-bank` menolak peraga yang tidak lengkap.

## Bank bersumber dan bentuk interaktif

Folder `pancasila`, `ipas`, `koding`, `pjok`, `musik`, dan `religiusitas` berisi soal yang setiap faktanya bersumber. Permainan memuat berkas `kelas-*.jsonl` di folder ini sejak versi 5.2.0. Berkas `interaktif-*.jsonl` belum dimuat.

- `kelas-4.jsonl` dan seterusnya selalu berisi empat pilihan, jadi bisa dipakai duel. Medan `bentuk` boleh `pilihan` (bawaan), `bukan-kelompok`, `lengkapi`, atau `gambar`.
- `interaktif-4.jsonl` dan seterusnya berisi bentuk lain di tabel bawah. Pelajaran lama juga boleh memiliki berkas ini.
- `koding` hanya untuk kelas 5 dan 6, sesuai kurikulum.
- `fakta` adalah nama pendek pengetahuan yang diuji. Dua soal dengan `fakta` sama tidak boleh muncul dalam satu ronde.
- `jenis` (boleh kosong) adalah nama pola pertanyaan. Mesin menjauhkan soal yang jenisnya sama.
- `sumber` berisi tautan halaman yang dibuka, `hitung` untuk soal yang jawabannya dihitung program, atau `bank-lama` untuk fakta dari bank yang sudah ada.

| `bentuk` | Medan khusus |
|---|---|
| `benar-salah` | `jawaban`: `true` atau `false` |
| `urutkan` | `urutan`: 3 sampai 5 teks dalam urutan yang benar |
| `pilah` | `keranjang`: dua nama keranjang beserta isinya |
| `jodohkan` | `pasangan`: 3 atau 4 pasang `["kiri","kanan"]` |
| `jarum` | `dari`, `sampai`, `jawaban`, `toleransi` berupa angka |
| `cerita` | `langkah`: 2 sampai 4 objek berisi `soal`, `pilihan`, `jawaban`, `bahasan` |
| `robot` | `petak` [lebar, tinggi], `awal` [x, y, arah], `tujuan` [x, y], `halang`, `maks` perintah. Petak 0, 0 ada di kiri atas |
| `dengar` | `naskah` yang dibacakan, `pilihan`, `jawaban`. Suaranya belum dibuat |

```json
{"id":"pancasila/lahir/001","topik":"Lahirnya Pancasila","bentuk":"benar-salah","soal":"Hari Lahir Pancasila diperingati setiap 1 Juni.","jawaban":true,"petunjuk":["Ingat bulan pidato Soekarno di sidang BPUPK."],"bahasan":"Pada 1 Juni 1945, Soekarno berpidato tentang dasar negara dan memakai nama Pancasila.","visual":{},"bab":0,"fakta":"hari-lahir-pancasila","sumber":"https://..."}
```

### Aturan isi Religiusitas

Pelajaran ini mengajarkan toleransi, kasih sayang, dan menghargai perbedaan. Ini bukan pelajaran agama.

- Isinya mengenalkan agama dan kepercayaan lain dari bagian luar dan tengah. Bagian luar adalah rumah ibadah, hari besar, kitab, dan tokoh. Bagian tengah adalah makna perayaan, inti pesan, kisah, dan alasan umatnya. Bagian tengah minimal separuh soal.
- Tidak menguji hafalan ibadah, tidak membandingkan mana yang lebih benar, dan tidak mengajak pindah keyakinan.
- Tulis "dalam ajaran" atau "umat ... meyakini". Jatah tiap agama dan kepercayaan dibuat seimbang.
- Pilihan salah tidak boleh mengejek agama, suku, atau tokoh mana pun.
- Tokoh suci tidak diberi gambar.

Periksa bentuk dan keragaman soal dengan `python pc/cek_materi.py`.

## Cara soal dipilih

Jumlah baris bukan jumlah pengetahuan. Mesin mencatat setiap soal dan setiap fakta yang pernah keluar di `%LOCALAPPDATA%\Petualangan Si Jenius\riwayat.txt`, jadi membuka ulang permainan tidak mengulang dari awal. Hapus berkas itu untuk memulai dari nol.

1. Fakta yang belum pernah keluar didahulukan. Setelah semuanya pernah keluar, giliran fakta yang paling lama tidak muncul.
2. Soal yang sama baru boleh keluar lagi setelah semua soal lain dalam pilihan itu terpakai.
3. Topik dan jenis soal yang baru muncul dijauhkan.

Fakta sebuah baris adalah isi medan `fakta`. Pada baris lama yang tidak punya medan itu, setiap baris bernomor di `visual.prompt` dihitung sebagai satu fakta, dan soal yang hanya mengganti angka atau nama dihitung satu.

## Soal singkat mode Tarung

Soal singkat menempel di akhir `kelas-4.jsonl` sampai `kelas-6.jsonl` pada sejarah, jawa (bab 2 sampai 5), ipa, id, en, dan umum. ID-nya memakai pola `<pelajaran>/tarung/<nomor>`. Mode biasa juga ikut memakainya.

- `soal` dan `visual.prompt` bersama paling banyak 60 huruf, tanpa ganti baris.
- Setiap pilihan paling banyak 15 huruf. Pilihan sampai 7 huruf tampil dalam satu baris.
- `bahasan` paling banyak 90 huruf karena hanya tampil tiga detik.
- Satu fakta boleh ditanya dari depan, dibalik, dan dibuat menjadi "mana yang bukan".
- Soal dengan kalimat dan `visual` yang sama selalu jatuh ke kursi yang sama. Karena itu variasikan kalimatnya.

`python pc/cek_materi.py` memeriksa semua batas ini.

## Periksa hasil

Buka PowerShell di folder game. Hasil pemeriksaan akan ditulis ke `hasil-uji.txt` di direktori kerja.

```powershell
Start-Process -FilePath .\Petualangan-Si-Jenius.exe -WindowStyle Hidden -Wait -ArgumentList '--cek-bank'
Get-Content .\hasil-uji.txt
```

Bila ada masalah, periksa nama berkas, nomor baris atau kunci media dalam laporan. Validasi struktur tidak memeriksa kebenaran materi. Minta guru meninjau isi soal baru.
