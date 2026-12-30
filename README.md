# Petualangan Si Jenius

Kuis berbahasa Indonesia untuk anak kelas 4–6 SD. Cari kota di peta, hitung kembalian di kios, atau tantang teman dalam duel dua menit. Setiap pemain mendapat soal berbeda dan bisa langsung lanjut setelah menjawab.

**[Unduh EXE Windows 4.2](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.2/Petualangan-Si-Jenius-4.2.exe) · [Unduh APK Android 4.1](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.apk) · [Unduh HTML luring 4.2](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.2/Petualangan-Si-Jenius-4.2.html)**

[Semua rilis dan SHA-256](https://github.com/jatikur13-dev/petualangan-si-jenius/releases) · [Panduan keluarga dan guru](docs/Cara-Main.txt)

<p align="center">
  <img src="docs/01-Beranda.png" alt="Beranda Petualangan Si Jenius" width="30%">
  <img src="docs/06-Duel-HP.png" alt="Tebak lokasi Pulau Padar sambil melihat skor lawan" width="28%">
  <img src="docs/07-Jawaban.png" alt="Pilihan salah diberi tanda silang dan jawaban yang benar ditandai hijau" width="28%">
</p>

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
| Duel | Kumpulkan poin selama 2 menit. Skor tertinggi menang. |

Jawaban benar bernilai **100 poin**. Setiap lima jawaban benar beruntun memberi bonus **250 poin**. Setelah sepuluh jawaban benar, kamu mendapat soal Boss bernilai **500 poin**. Buka rapor di akhir ronde untuk melihat soal yang salah dan cara menjawabnya. Saat bermain lagi, soal diacak dan hasil lama tidak disimpan.

## Duel dengan dua HP

1. Sambungkan dua HP ke Wi-Fi pribadi yang sama, atau nyalakan hotspot di satu HP lalu sambungkan HP kedua.
2. Di HP pertama, pilih **Duel 2 Pemain → Buat ruang** dan pilih pelajaran.
3. Di HP kedua, pilih **Duel 2 Pemain → Gabung ruang**. Pindai QR di dalam game atau ketik alamat dan PIN enam angka.
4. Di HP kedua, pilih **Aku Siap**. Di HP pertama, tekan **Mulai Duel**.

HP pertama menjadi tuan rumah sementara. Kedua HP bertukar pengaturan ronde dan skor melalui jaringan lokal. Izin kamera hanya diperlukan untuk pemindaian QR. Jika ada beberapa alamat jaringan, coba **Ganti alamat** dan pindai QR baru. Jika Wi-Fi membatasi hubungan antarperangkat, coba hotspot pribadi. Bluetooth langsung belum didukung.

## Main dengan stik di Windows 4.2

Saat EXE terbuka, **Main Sendiri** langsung disorot. Tekan **A** untuk memilihnya, atau tekan **kanan → A** untuk duel. Stik boleh disambungkan sebelum atau sesudah game dibuka. Gunakan jendela game yang aktif.

![Beranda Windows dengan pilihan awal dan petunjuk tombol stik](docs/08-Stik-PC.png)

| Tombol | Fungsi |
| --- | --- |
| Arah / analog kiri | Bergerak di menu dan memilih jawaban |
| A / B | Pilih / kembali. Tekan B di beranda untuk membuka konfirmasi keluar. |
| Start | Mulai dari beranda atau lobi duel, jeda dan lanjutkan ronde |
| View / Select | Beralih antara layar penuh dan jendela |
| X / LB / RB | Petunjuk / 50:50 / bekukan waktu |
| Y / LT | Tambah / kurangi barang di kios |
| Atas / bawah di rapor | Gulir pembahasan. Gunakan kiri / kanan untuk berpindah tombol. |

Saat stik utama terlepas atau kamu pindah jendela, permainan dijeda. Kembali ke game dan tekan **Start** untuk melanjutkan. Aplikasi memakai XInput dan mencoba WinMM untuk stik USB lain. Tata letak tombol bergantung pada model stik.

## Duel di satu layar

![Dua pemain mencari lokasi berbeda di peta Indonesia](docs/04-Duel-Peta.png)

Gunakan dua stik di PC. Gerakkan analog kiri atau tombol arah, lalu tekan **A** untuk menjawab. **X** membuka petunjuk, **LB** menyisakan dua pilihan, dan **RB** membekukan waktu untuk kedua pemain selama lima detik. Dengan keyboard, pemain pertama memakai **A–E** dan pemain kedua memakai **1–5**. Di Android, pilih **Satu layar** untuk bermain di satu perangkat.

## Pengembangan dan pengujian

- [Membuat HTML, EXE, dan APK serta menjalankan pengujian](docs/BUILD.md)
- [Sumber materi, kredit foto, musik, dan lisensi komponen](docs/KREDIT.md)

**Pengujian** — EXE 4.2 diuji dengan masukan dua stik simulasi di dalam aplikasi. APK 4.1 diuji pada emulator Android 15 sebagai tamu dengan lawan simulasi di PC. Dua HP fisik dan dua stik fisik belum diuji.
