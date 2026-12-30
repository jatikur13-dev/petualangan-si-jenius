# Petualangan Si Jenius

Kuis berbahasa Indonesia untuk anak kelas 4–6 SD. Cari kota di peta, hitung kembalian di kios, atau tantang teman dalam duel dua menit. Setiap pemain mendapat soal berbeda dan bisa langsung lanjut setelah menjawab.

**[Unduh APK Android](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.apk) · [Unduh EXE Windows](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.exe) · [Unduh HTML luring](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.html)**

[Semua berkas versi 4.1 dan SHA-256](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/tag/v4.1) · [Panduan keluarga dan guru](docs/Cara-Main.txt)

<p align="center">
  <img src="docs/01-Beranda.png" alt="Beranda Petualangan Si Jenius" width="30%">
  <img src="docs/06-Duel-HP.png" alt="Tebak lokasi Pulau Padar sambil melihat skor lawan" width="28%">
  <img src="docs/07-Jawaban.png" alt="Pilihan salah diberi tanda silang dan jawaban yang benar ditandai hijau" width="28%">
</p>

## Mulai bermain

| Perangkat | Cara membuka |
| --- | --- |
| Android 8 atau lebih baru | Minta bantuan orang dewasa untuk memasang APK. Pakai versi 4.1 di kedua HP untuk bermain bersama. |
| Windows 64-bit | Jalankan EXE di PC dengan Microsoft Edge WebView2 Runtime. Sambungkan stik sebelum memulai duel. |
| Browser | Unduh satu berkas HTML, lalu buka di Chrome atau Edge. Semua gambar, soal, dan musik sudah ada di dalamnya. |

Pilih Geografi, Matematika, IPA, Bahasa Indonesia, Bahasa Inggris, Sejarah Indonesia, atau Pengetahuan Umum. Coba juga Campuran, Peta Interaktif, dan Misi Sehari-hari.

| Mode | Aturan |
| --- | --- |
| Belajar | Jawab sebanyak mungkin dalam 5 menit. |
| Tantangan | Mudah 3 menit, Sedang 2 menit, Sulit 1 menit. Benar menambah 1 detik, salah mengurangi 3 detik. |
| Survival | Mulai dengan 3 nyawa. Setiap jawaban salah mengurangi satu nyawa. |
| Duel | Kumpulkan poin selama 2 menit. Skor tertinggi menang. |

Jawaban benar bernilai **100 poin**. Setiap lima jawaban benar beruntun memberi bonus **250 poin**. Setelah sepuluh jawaban benar, kamu mendapat soal Boss bernilai **500 poin**. Buka rapor di akhir ronde untuk melihat soal yang salah dan cara menjawabnya. Saat bermain lagi, soal diacak dan hasil lama tidak disimpan.

## Duel dengan dua HP

1. Sambungkan dua HP ke Wi-Fi pribadi yang sama, atau nyalakan hotspot di satu HP lalu sambungkan HP kedua.
2. Di HP pertama, pilih **Duel 2 Pemain → Buat ruang** dan pilih pelajaran.
3. Di HP kedua, pilih **Duel 2 Pemain → Gabung ruang**. Pindai QR di dalam game atau ketik alamat dan PIN enam angka.
4. Di HP kedua, pilih **Aku Siap**. Di HP pertama, tekan **Mulai Duel**.

HP pertama menjadi tuan rumah sementara. Kedua HP bertukar pengaturan ronde dan skor melalui jaringan lokal. Izin kamera hanya diperlukan untuk pemindaian QR. Jika ada beberapa alamat jaringan, coba **Ganti alamat** dan pindai QR baru. Jika Wi-Fi membatasi hubungan antarperangkat, coba hotspot pribadi. Bluetooth langsung belum didukung.

## Duel di satu layar

![Dua pemain mencari lokasi berbeda di peta Indonesia](docs/04-Duel-Peta.png)

Gunakan dua stik di PC. Gerakkan analog kiri atau tombol arah, lalu tekan **A** untuk menjawab. **X** membuka petunjuk, **LB** menyisakan dua pilihan, dan **RB** membekukan waktu untuk kedua pemain selama lima detik. Dengan keyboard, pemain pertama memakai **A–E** dan pemain kedua memakai **1–5**. Di Android, pilih **Satu layar** untuk bermain di satu perangkat.

## Pengembangan dan pengujian

- [Membuat HTML, EXE, dan APK serta menjalankan pengujian](docs/BUILD.md)
- [Sumber materi, kredit foto, musik, dan lisensi komponen](docs/KREDIT.md)

**Batas pengujian versi 4.1** — EXE diuji dengan masukan stik simulasi. APK diuji pada emulator Android 15 sebagai tamu dengan lawan simulasi di PC. Uji penuh pada dua HP fisik atau dua stik fisik belum dilakukan.
