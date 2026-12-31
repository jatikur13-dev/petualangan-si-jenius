# Petualangan Si Jenius untuk Windows

Game kuis kelas 4–6 SD. Mesin permainan, antarmuka, input, audio dan pemasang ditulis dalam Rust untuk Windows x64. Game berjalan luring. Unduh [pemasang atau ZIP portabel](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/latest).

- [Cara bermain dan tombol](Cara-Main.txt)
- [Menambah, mengubah dan menghapus soal](bank/README.md)
- [Sumber kode](src)

## Susunan proyek

| Berkas | Fungsi |
|---|---|
| src/main.rs | Jendela, fokus Windows, pengaturan layar penuh, keyboard, koordinasi audio |
| src/pads.rs | SDL3, XInput, perubahan tombol, ambang gerak analog, simulasi perangkat |
| src/app.rs | Lobi, kursi, waktu, poin, nyawa, giliran suara, hasil |
| src/bank.rs | Validasi JSONL, pengacakan, pemisahan dua kumpulan soal |
| src/menu.rs, src/play.rs, src/paint.rs | Tata letak, penggambaran, petunjuk dan ulasan |
| src/atlas.rs | Peta regional dan proyeksi model kompas Sculta |
| src/suara.rs | Empat lagu OGG, efek jawaban dan pemutaran kata melalui WinMM |
| src/bin/pasang.rs, pack.py | Pemasang per pengguna, pembuat muatan dan ZIP untuk distribusi |
| src/uji.rs | Tes sesi, kelas, input, waktu, dan pembacaan media |

## Membangun dari kode sumber

Gunakan Rust stabil x64 MSVC dengan Windows SDK. Jalankan perintah dari folder pc. Python hanya dipakai untuk pengemasan distribusi. Simpan berkas runtime bersama game dalam folder keluaran baru.

```powershell
cargo test --locked --release --bin petualangan-si-jenius -- --test-threads=1 --include-ignored
cargo build --locked --release --bin petualangan-si-jenius
New-Item -ItemType Directory stage
Copy-Item target/release/petualangan-si-jenius.exe stage/Petualangan-Si-Jenius.exe
Copy-Item assets/SDL3.dll,Cara-Main.txt,bank,audio,musik -Destination stage -Recurse
New-Item -ItemType Directory stage/assets
Copy-Item assets/foto,assets/*.json,assets/*.txt -Destination stage/assets -Recurse
python pack.py stage Petualangan-Si-Jenius.exe game.pack --zip portable.zip
$env:PSJ_PACK = (Resolve-Path -LiteralPath game.pack).Path
cargo build --locked --release --features pemasang --bin pasang
```

Folder musik tidak ada di repo. Ambil dari ZIP portabel rilis. Tanpa folder itu, hapus `musik` dari perintah di atas dan game memakai musik sintesis bawaan.

Hasil terakhir ada di target/release/pasang.exe. Jalankan dengan opsi `--uji-lokal` untuk mengekstrak ke folder uji di direktori kerja tanpa memasang pintasan. Pada EXE permainan, opsi yang sama menjalankan tiga perangkat virtual, skenario duel dan pemeriksaan bank. Baca hasil-uji.txt. Opsi `--pratinjau` membuat 25 gambar layar simulasi tanpa membunyikan speaker. Gunakan direktori kosong untuk pengujian.

## Materi dan lisensi

Setiap tingkat memuat 5.000 baris untuk masing-masing dari sepuluh bank. Sebagian materi berulang lintas kelas. Listening memuat 128 kata bersama. Pelafalan bahasa Inggris dibuat di ElevenLabs dengan suara Alice. Empat lagu dibuat dengan ElevenLabs Music (*Created in collaboration with ElevenLabs*). Efek dibuat dengan sintesis di mesin game. Foto dan kota mengacu pada [daftar sumber](../docs/KREDIT.md) dan [kredit foto](assets/credits.json). Peta menggunakan geometri Natural Earth yang disederhanakan. Titik bersifat perkiraan untuk latihan kelas. [Sumber kompas](assets/kompas.sculta) tersedia bersama modelnya.

SDL3 menggunakan [lisensi zlib](assets/SDL3-LICENSE.txt). Lisensi Lilita One, Nunito dan Noto Sans Javanese tersedia di folder assets. Dependensi Rust beserta versi terkunci dicatat di Cargo.lock.

