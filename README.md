# Petualangan Si Jenius

Kuis berbahasa Indonesia untuk anak kelas 4–6 SD. Cari kota di peta, hitung kembalian di kios, atau tantang teman dalam duel yang dimulai dengan dua menit per pemain. Setiap pemain mendapat soal berbeda dan bisa langsung lanjut setelah menjawab.

**[Unduh EXE Windows 4.5](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.5/Petualangan-Si-Jenius-4.5.exe) · [Unduh APK Android 4.1](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.apk) · [Unduh HTML luring 4.5](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.5/Petualangan-Si-Jenius-4.5.html)**

[Semua rilis dan SHA-256](https://github.com/jatikur13-dev/petualangan-si-jenius/releases) · [Panduan keluarga dan guru](docs/Cara-Main.txt)

![Beranda dengan pilihan mode stik untuk tiap pemain](docs/09-Pilih-Stik.png)

## Mulai bermain

| Perangkat | Cara membuka |
| --- | --- |
| Android 8 atau lebih baru | Minta bantuan orang dewasa untuk memasang APK. Pakai versi 4.1 di kedua HP untuk bermain bersama. |
| Windows 64-bit | Jalankan EXE di PC dengan Microsoft Edge WebView2 Runtime. Menu langsung siap dikendalikan dengan stik. |
| Browser | Unduh satu berkas HTML, lalu buka di Chrome atau Edge. Semua gambar, soal, dan musik sudah ada di dalamnya. |

Pilih Geografi, Matematika, IPA, Bahasa Indonesia, Bahasa Inggris, Sejarah Indonesia, atau Pengetahuan Umum. Coba juga Campuran, Peta Interaktif, dan Misi Sehari-hari.

| Mode | Aturan |
| --- | --- |
| Belajar | Jawab sebanyak mungkin dalam 5 menit. |
| Tantangan | Mudah 3 menit, Sedang 2 menit, Sulit 1 menit. Benar menambah 1 detik, salah mengurangi 3 detik. |
| Survival | Mulai dengan 3 nyawa. Setiap jawaban salah mengurangi satu nyawa. |
| Duel | Di PC, masing-masing mulai dengan 2 menit. Benar +1 detik, salah −3 detik. Skor tertinggi menang. |

Jawaban benar bernilai **100 poin**. Setiap lima jawaban benar beruntun memberi bonus **250 poin**. Setelah sepuluh jawaban benar, kamu mendapat soal Boss bernilai **500 poin**. Buka rapor di akhir ronde untuk melihat soal yang salah dan cara menjawabnya. Saat bermain lagi, soal diacak dan hasil lama tidak disimpan.

## Duel dengan dua HP

1. Sambungkan dua HP ke Wi-Fi pribadi yang sama, atau nyalakan hotspot di satu HP lalu sambungkan HP kedua.
2. Di HP pertama, pilih **Duel 2 Pemain → Buat ruang** dan pilih pelajaran.
3. Di HP kedua, pilih **Duel 2 Pemain → Gabung ruang**. Pindai QR di dalam game atau ketik alamat dan PIN enam angka.
4. Di HP kedua, pilih **Aku Siap**. Di HP pertama, tekan **Mulai Duel**.

HP pertama menjadi tuan rumah sementara. Kedua HP bertukar pengaturan ronde dan skor melalui jaringan lokal. Izin kamera hanya diperlukan untuk pemindaian QR. Jika ada beberapa alamat jaringan, coba **Ganti alamat** dan pindai QR baru. Jika Wi-Fi membatasi hubungan antarperangkat, coba hotspot pribadi. Bluetooth langsung belum didukung.

## Duel dua stik di Windows dan HTML 4.5

1. Gunakan **mouse, keyboard atau stik** untuk memilih **Duel 2 Pemain** dan pelajaran. Klik **Mulai Duel** atau tekan Enter kapan saja. Stik tetap bisa didaftarkan setelah soal tampil.
2. P1 menekan **A / ✕** di stik yang diinginkan. Lepaskan, lalu P2 menekan **A / ✕** di stik lain. Dua tombol pendaftaran ini tidak dihitung sebagai jawaban. Stik lain boleh tetap aktif.
3. Jika masih di lobi, tekan **Start** atau klik **Mulai Duel**. Tekan **R2 / RT** untuk mengubah mode tiap pemain sebelum bermain.
4. Waktu, soal dan bantuan tiap pemain terpisah. Rapor P1 dan P2 tersedia setelah kedua jam habis.

![Contoh uji simulasi dengan stik kedua dan ketiga terdaftar](docs/13-Stik-Windows.png)

Dalam contoh simulasi ini, perangkat diberi nama Bawaan, Dongle dan Bluetooth. Nama asli di PC mengikuti pembaca yang aktif.

### Jika stik terdaftar tapi tombolnya tidak bereaksi

Tekan **F2** di EXE atau klik **Cek stik**. Tekan tombol di masing-masing stik. Perhatikan nama tombol terakhir yang muncul, termasuk jika dua stik punya nama yang sama. Jika tidak ada reaksi, klik **Ganti pembaca** untuk mencoba Windows, SDL3 atau XInput. Pilih pembaca yang menerima kedua stik. Setelah ganti pembaca, pasangkan lagi.

### Kontrol guru

Guru selalu bisa menjeda dengan **Esc** atau tombol jeda, mengecek stik, memasangkan ulang, atau mengakhiri ronde. Saat bermain dengan stik, klik pada jawaban atau tombol jawaban di keyboard memberi tanda untuk membimbing siswa. Siswa mengirim jawaban dengan stik masing-masing. Pointer otomatis menghilang setelah 3 detik diam dan muncul lagi saat mouse bergerak atau diklik.

Bila ingin mengganti pasangan sebelum mulai, pilih **Pasangkan ulang stik**. Jika stik pemain terputus, game menjeda ronde. Sambungkan lagi, lepaskan tombol, lalu ikuti petunjuk di layar. Gunakan **Start** untuk melanjutkan.

**Normal** memakai arah atau analog kiri lalu A / ✕ untuk menjawab. **Alternatif** langsung menjawab dengan tombol berikut. Coba keduanya di **Latihan Stik** tanpa waktu atau poin.

![Latihan tombol tanpa waktu dan poin](docs/12-Latihan.png)

| Jawaban | Xbox | PlayStation | Posisi |
| --- | --- | --- | --- |
| A | A | ✕ | Bawah |
| B | B | ○ | Kanan |
| C | X | □ | Kiri |
| D | Y | △ | Atas |

### Menggeser pilihan saat duel

Dorong analog kiri sekali, lalu kembalikan ke tengah sebelum menggeser lagi. Bisa juga tekan dan lepas tombol arah. Bawah atau kanan maju satu baris. Atas atau kiri mundur satu baris. Pilihan berhenti di A dan D. Saat memakai 50:50, pilihan yang dicoret dilewati.

Di mode Alternatif, tombol di tabel langsung menjawab. Kalau kamu menggeser pilihan dahulu, tekan **A / ✕** untuk mengirim pilihan yang disorot. Pada soal baru, tombol kembali mengikuti tabel. Perhatikan nama stik dan kilatan tombol di panelmu.

![Duel simulasi dengan P1 menyorot B dan P2 menyorot C](docs/14-Duel-P2.png)

Di menu, gunakan A / ✕ untuk memilih dan B / ○ untuk kembali. Start menjeda atau melanjutkan. View / Select mengubah layar penuh di EXE. Tekan B di beranda untuk membuka konfirmasi keluar.

Saat bermain, R2 / RT membuka petunjuk. LB / L1 menyisakan dua pilihan. RB / R1 membekukan waktu sendiri selama lima detik. Di kios, tekan analog kanan untuk menambah dan L2 / LT untuk mengurangi barang.

Jika belum ada stik yang didaftarkan, kamu juga bisa menjawab dengan keyboard atau sentuhan. P1 memakai **A–D**, P2 memakai **1–4**. Tata letak menyesuaikan jendela, termasuk layar 16:9, 21:9 dan 32:9.

Pada ROG Ally, gunakan [Gamepad Mode di Command Center](https://rog.asus.com/uk/articles/how-to-remap-buttons-and-create-custom-game-profiles-on-the-rog-ally/) agar tombol terbaca sebagai stik. Cek jumlah perangkat di lobi dan konfirmasikan dua stik yang ingin dipakai.

## Pengembangan dan pengujian

- [Membuat HTML, EXE, dan APK serta menjalankan pengujian](docs/BUILD.md)
- [Sumber materi, kredit foto, musik, dan lisensi komponen](docs/KREDIT.md)

**Pengujian PC 4.5** — Pembaca C# mendeteksi dua stik fisik saat diam. Uji gerakan dan jawaban menggunakan tiga stik virtual SDL, termasuk satu stik dengan 16 tombol dan tombol arah terpisah. Pengujian mencakup P2 menjawab lebih dulu, kedua pemain menjawab bersamaan, tukar stik, serta putus dan sambung kembali. Respons tombol fisik di ROG Ally masih perlu diuji.

Game Windows menggunakan WebView2 untuk tampilan dan C# untuk membaca stik. HTML mandiri menggunakan Gamepad API browser. APK 4.1 diuji pada emulator Android 15 sebagai tamu dengan lawan simulasi di PC. Duel dua HP fisik belum diuji.
