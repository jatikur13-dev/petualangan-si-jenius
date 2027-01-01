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
| src/ketik.rs | Asal tiap ketikan lewat Raw Input, agar tombol ROG Ally mode Desktop tetap dikenali sebagai stik |
| src/app.rs | Lobi, kursi, waktu, poin, nyawa, giliran suara, hasil |
| src/bank.rs | Validasi JSONL, pengacakan, pemisahan dua kumpulan soal |
| src/menu.rs, src/play.rs, src/paint.rs | Tata letak, penggambaran, petunjuk dan ulasan |
| src/atlas.rs | Peta regional dan proyeksi model kompas Sculta |
| src/tarung.rs, src/laga.rs | Aturan mode Tarung, lalu kamera, efek dan kartu soalnya |
| src/balap.rs, src/sirkuit.rs | Aturan mode Balapan dan kart komputer, lalu kamera, lintasan dan layarnya |
| src/cermat.rs | Angka dan layar mode Cerdas Cermat. Aturannya di Game::buzz |
| src/panen.rs | Panen Buah untuk kelas 1–3: aturan, kebun dan layarnya |
| src/bocah.rs | Uji berat: anak yang asal pencet, dijalankan dengan `--uji-bocah` |
| src/gerak.rs, src/tiga.rs | Gerak hewan dan pelukis 3D dengan bayangan. Jala dan arena di assets/laga |
| src/suara.rs | Lagu OGG tiap pelajaran, efek jawaban, efek pukulan dan pemutaran kata melalui WinMM |
| src/daftar.rs | Daftar aplikasi Windows: dicatat oleh pemasang, dihapus oleh game dengan `--hapus` |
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
Copy-Item ../LICENSE stage/LISENSI.txt
New-Item -ItemType Directory stage/assets
Copy-Item assets/foto,assets/laga,assets/*.json,assets/*.txt -Destination stage/assets -Recurse
python pack.py stage Petualangan-Si-Jenius.exe game.pack --zip portable.zip
$env:PSJ_PACK = (Resolve-Path -LiteralPath game.pack).Path
cargo build --locked --release --features pemasang --bin pasang
```

Folder musik tidak ada di repo. Ambil dari ZIP portabel rilis. Tanpa folder itu, hapus `musik` dari perintah di atas dan game memakai musik sintesis bawaan.

Hasil terakhir ada di target/release/pasang.exe. Jalankan dengan opsi `--uji-lokal` untuk mengekstrak ke folder uji di direktori kerja tanpa memasang pintasan. Pada EXE permainan, opsi yang sama menjalankan tiga perangkat virtual, skenario duel dan pemeriksaan bank. Baca hasil-uji.txt. Opsi `--pratinjau` membuat gambar tiap layar tanpa membunyikan speaker, dan `--pratinjau 36 48` hanya layar 36 sampai 47. Gunakan direktori kosong untuk pengujian.

## Materi dan lisensi

Kode dan soal game ini boleh dipakai, di-*fork*, dan dibagikan gratis. Menjualnya atau mengganti nama aplikasinya perlu izin tertulis. Lihat [LICENSE](../LICENSE).

Bank berisi sekitar 39.000 soal dalam tujuh belas pelajaran. Jumlah tiap pelajaran berbeda dan sebagian berupa variasi dari soal yang sama. Sumbernya ada di [SUMBER.md](bank/SUMBER.md). Listening memuat 128 kata bersama. Pelafalan bahasa Inggris dibuat di ElevenLabs dengan suara Alice. Musik menu, tiap pelajaran, Tarung, dan Balapan dibuat dengan ElevenLabs Music (*Created in collaboration with ElevenLabs*). Semuanya 92 BPM, kecuali Balapan yang 138 BPM. Lagunya mulai tepat di ketukan, dan panjangnya birama utuh, supaya pemutar bisa berpindah lagu tanpa putus. Efek dibuat dengan sintesis di mesin game. Foto dan kota mengacu pada [daftar sumber](../docs/KREDIT.md) dan [kredit foto](assets/credits.json). Peta menggunakan geometri Natural Earth yang disederhanakan. Titik bersifat perkiraan untuk latihan kelas. [Sumber kompas](assets/kompas.sculta) tersedia bersama modelnya.

SDL3 menggunakan [lisensi zlib](assets/SDL3-LICENSE.txt). Lisensi Lilita One, Nunito dan Noto Sans Javanese tersedia di folder assets. Dependensi Rust beserta versi terkunci dicatat di Cargo.lock.

