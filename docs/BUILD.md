# Membuat game dari kode sumber

Jalankan perintah dari direktori `game`. Gunakan Python 3.10 atau lebih baru. Jalur Windows di bawah memakai PowerShell. Gunakan nama keluaran baru setiap kali membuat paket.

## HTML

```powershell
cd game
python -X utf8 build.py Petualangan-Si-Jenius-4.9.html
```

Buka hasilnya langsung di browser. Tahap ini hanya menggunakan pustaka standar Python dan berkas lokal. `page.html` adalah templat. `build.py` menggabungkan kode, data, tampilan, foto, huruf, peta, dan musik menjadi satu berkas.

## Pengujian

Siapkan Node.js 20 atau lebih baru di PATH. Jalankan dari direktori `game`.

```powershell
node uji-irama.cjs
node uji-pepak.cjs
node test-data.cjs
node uji-bank-kelas.cjs
node cek-bahasan.cjs
python -X utf8 uji-soal.py
node acak41.cjs
node uji-lan-bank.cjs
```

Uji irama memakai jam simulasi dan penampung kejadian nada. Uji ini memeriksa 2.048 langkah not seperdelapan, instrumen, perpindahan tempo, jeda dan 24 pasangan warna teks dengan latarnya. Uji EXE bawaan memeriksa identitas suasana serta tempo sasaran pada setiap pergantian level. Musik dan efek suara dibisukan dalam uji EXE bawaan. Untuk memeriksa bunyi, gunakan permainan biasa. Mulai Tantangan, jawab 16 soal, periksa tempo di Jeda dan coba pilihan Tetap.

Uji Pepak membaca ulang aksara setiap soal dengan fungsi alih aksara terpisah, memeriksa 20 pasangan, memastikan tidak ada cecak telu, lalu memeriksa tiap bab hingga putaran kedua. Jalankan juga uji bank untuk menemukan soal yang tampak sama meski identitasnya berbeda.

Uji bank membentuk semua 150.000 variasi dari sepuluh kumpulan dan tiga kelas. Per kumpulan, uji menuntut 5.000 identitas unik serta 5.000 kombinasi teks dan data gambar berbeda tanpa posisi pilihan. Uji juga memeriksa bahwa soal yang muncul di dua kelas memiliki identitas konsisten untuk pembagian duel. Simulasi IPA mengganti ronde setiap tujuh soal sampai setiap bank habis dan memeriksa pengacakan berikutnya. Uji ini tidak menilai semua fakta atau kesesuaian kurikulum secara manual.

Pengujian mencakup opsi jawaban, pembahasan, perhitungan 3.000 soal matematika, serta pembagian soal antar pemain. Uji LAN di sini menjalankan dua salinan logika game tanpa membuka koneksi ke HP.

## Windows x64

Gunakan Windows 64-bit dengan kompilator .NET Framework di `C:\Windows\Microsoft.NET\Framework64\v4.0.30319` dan Edge WebView2 Runtime. Untuk kompilasi, gunakan Windows SDK 10 atau 11 dengan Windows.winmd di direktori UnionMetadata. Buat HTML terlebih dahulu.

```powershell
python -X utf8 deps.py windows
python -X utf8 deps.py sdl
.\compile.ps1 -Html .\Petualangan-Si-Jenius-4.9.html -Output .\Petualangan-Si-Jenius-4.9.exe
```

`deps.py` mengambil Microsoft.Web.WebView2 1.0.4402.50 dari NuGet dan memeriksa SHA-256 sebelum menyiapkan tiga DLL yang dibutuhkan. Jika paket sudah tersedia, gunakan `python deps.py windows --file lokasi-paket.nupkg`.

Perintah `deps.py sdl` memeriksa SHA-256 paket [SDL3 3.4.22 x64](https://github.com/libsdl-org/SDL/releases/tag/release-3.4.22) dan menyiapkan DLL serta lisensinya. Untuk paket lokal, gunakan `python deps.py sdl --file lokasi-paket.zip`. Keduanya tertanam dalam EXE. Saat dijalankan, game memeriksa salinannya di direktori data lokal aplikasi.

Untuk memeriksa navigasi stik di dalam EXE tanpa mengirim tombol ke aplikasi lain, jalankan pengujian lokal. Kode keluar 0 berarti pengujian lulus. Pengujian menghubungkan tiga stik virtual SDL langsung ke pembaca EXE. Pengujian memeriksa pendaftaran P1 dan P2 sebelum dan sesudah klik Mulai Duel, isolasi tombol stik ketiga, sambung ulang, dua jam, dan jawaban yang tercatat. Uji ini tidak membuktikan koneksi Bluetooth, dongle maupun respons perangkat Windows fisik.

```powershell
$uji = Start-Process -FilePath .\Petualangan-Si-Jenius-4.9.exe -ArgumentList '--uji-lokal' -WindowStyle Hidden -Wait -PassThru
$uji.ExitCode
```

Salah satu stik uji memakai 16 tombol, 6 sumbu dan satu hat untuk tombol arah. Uji menggerakkan analog P2 ke kanan, menahannya, lalu menguji bawah dan atas secara terpisah. Tombol arah tetap diuji saat analog sedikit keluar dari tengah. P2 harus bisa menjawab sendiri dan bersamaan dengan P1. Setelah bertukar peran, P2 harus tetap bisa menjawab.

Dalam mode otomatis, SDL3 diprioritaskan saat mendeteksi sedikitnya dua stik. Jika jumlahnya kurang, game membandingkan jumlah stik yang terbaca oleh Windows.Gaming.Input dan XInput. Tombol pertama tidak menentukan pembaca. C# menyamakan sumbu Y [SDL3](https://wiki.libsdl.org/SDL3/SDL_GetGamepadAxis) dengan konvensi [XInput](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_gamepad). Analog aktif mulai sekitar 68% dan perlu kembali ke 34% atau kurang sebelum bisa bergerak lagi.

Uji EXE juga mengirim tekanan singkat yang sudah dilepas sebelum pembacaan berikutnya, termasuk arah bawah lalu A di P2. Pembaca mengambil urutan [peristiwa tombol SDL3](https://wiki.libsdl.org/SDL3/SDL_GamepadButtonEvent) dengan [SDL_PeepEvents](https://wiki.libsdl.org/SDL3/SDL_PeepEvents) lalu menggabungkannya dengan status tombol saat ini tanpa menghitung ganda. Perangkat yang dipetakan SDL hanya memakai satu sumber peristiwa tombol.

Pengujian meliputi kelas 4 melawan kelas 6, tiga batas waktu Survival, dua Boss, waktu 20 detik tiap soal dan empat kecepatan Tantangan. Jam Tantangan menyimpan sisa waktu permainan ketika jawaban ditampilkan. Bonus dan penalti dihitung dalam detik permainan, sedangkan fitur beku berlangsung lima detik nyata.

Uji bawaan EXE 4.9 juga memeriksa dua gerakan yang dipisahkan oleh pelepasan sangat singkat. P1 menekan arah yang sama dua kali dan P2 membalik arah lalu menjawab. Pada soal berikutnya, P1 menggeser analog sebelum A dan P2 menggesernya sesudah A. Kedua urutan harus menghasilkan pilihan yang berbeda.

Pembaca SDL3 menyimpan perubahan tombol, posisi tombol arah dan sumbu analog kiri per perangkat hingga pembacaan berikutnya. Saat konfirmasi masuk, posisi analog memakai perubahan yang mendahuluinya. Status terakhir digunakan untuk menyelaraskan pembacaan dan menangani kontrol tanpa peristiwa SDL. Lihat [struktur peristiwa SDL3](https://github.com/libsdl-org/SDL/blob/release-3.4.22/include/SDL3/SDL_events.h). Jaminan urutan ini terbatas pada peristiwa yang benar-benar diterima SDL3. Windows.Gaming.Input, XInput dan HTML mandiri tetap membaca status saat itu.

## Android

Rilis Android tetap di versi 4.1. Pilihan kelas terpisah di ruang dua HP hanya tersedia dalam sumber terbaru dan sudah diuji dengan simulasi pengiriman pesan antara dua halaman. Untuk membuat ulang versi tersebut, gunakan sumber dari tag [v4.1](https://github.com/jatikur13-dev/petualangan-si-jenius/tree/v4.1) beserta petunjuk di sana. Untuk menguji kode antarmuka terbaru dengan kemasan Android 4.1, gunakan berkas HTML dari langkah pertama di atas.

Skrip pengemasan ditujukan untuk Windows dengan Android Studio dan Android SDK. Sesuaikan variabel `jdk` dan `sdk` di `android.py` jika lokasi instalasi berbeda. Siapkan Android SDK Platform 35 dan Build Tools 36.0.0. Buat HTML terlebih dahulu.

```powershell
python -X utf8 deps.py android
python -X utf8 android.py Petualangan-Si-Jenius-4.9.html pkg41
```

Dependensi QR memakai ZXing Core 3.5.3 dari Maven Central. Untuk paket lokal gunakan `python deps.py android --file core-3.5.3.jar`. APK hasil kompilasi ada di `pkg41`. Nama folder keluaran harus baru.

`LocalPackage.java` membuat identitas penandatanganan sementara untuk setiap build lokal. APK buatan sendiri memiliki tanda tangan berbeda dari APK rilis. Gunakan emulator atau perangkat uji terpisah jika ingin membandingkan kedua paket. Jangan masukkan materi penandatanganan pribadi ke repositori.

## Struktur proyek

- `game/tema.js` memuat contoh per konsep. `game/paket.js` menyusun indeks bank dan mengatur pengacakan. `game/terapan.js` membuat latihan dengan konteks, tabel, peta dan data hitung.
- `game/bank.js`, `game/matematika.js`, `game/materi.js` dan berkas teks memuat data serta aturan penyusunan soal.
- `game/main.js`, `game/menu.js`, `game/kontrol.js` dan `game/rapor.js` mengatur permainan, masukan, dan hasil.
- `game/duahp.js`, `game/Lokal.java` dan `game/Pindai.java` mengatur ruang duel lokal dan pemindaian QR.
- `game/Nusantara.cs` menjalankan tampilan kuis WebView2 dan panel pemeriksaan stik Windows. `game/EngineStik.cs` menangani perubahan tombol dan satu langkah per dorongan analog. `game/WindowsPads.cs` membaca XInput dan Windows.Gaming.Input. `game/Stik.cs` membaca SDL3. Hanya satu pembaca aktif mengirim perintah ke game. HTML mandiri memakai Gamepad API browser.
- `game/irama.js` membuat sampel instrumen dan menjadwalkan nada dengan jam Web Audio. `game/lagu.js` mengatur transisi, pengaturan, dan jeda. `game/langit.js` serta `game/langit.css` memuat pemandangan dan warna. `game/teman.js` menata kartu sesuai isi soal.
- `music/musik.py` berisi musik beranda. MP3 sudah tersedia di direktori game sehingga pembuatan ulang musik bersifat opsional.
