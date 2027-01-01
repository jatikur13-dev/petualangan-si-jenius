# Petualangan Si Jenius

Kuis untuk anak kelas 4–6 SD. Jelajahi peta Indonesia, hitung kembalian di kios, atau bedakan bunyi *listen* dan *lesson*. Main sendiri atau berdua di satu PC dengan dua stik: belajar, bertarung, cerdas cermat, atau balapan keliling Indonesia. Kedua pemain bisa memilih kelas berbeda.

## Versi terbaru: 5.4.0

**[Pasang di Windows x64 (5.4.0)](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v5.4.0/Petualangan-Si-Jenius-5.4.0-Setup.exe) · [ZIP portabel (5.4.0)](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v5.4.0/Petualangan-Si-Jenius-5.4.0-Portable.zip) · [APK Android 4.1](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.apk)**

Nomor versi tampil di pojok kiri atas menu game. Jika angkanya lebih kecil dari 5.4.0, unduh lagi dari sini.

## Windows 5.4.0 dalam Rust

![Duel dua pemain kelas 4 dan 6 dengan peta regional](docs/30-Duel-Rust.png)

Pilih **Main berdua**, pelajaran di peta, lalu permainannya. Di layar **Pilih sisi**, setiap stik punya barisnya sendiri. Geser stik ke kiri untuk menjadi P1 atau ke kanan untuk menjadi P2. Stik nomor berapa pun boleh memilih sisi mana pun. Atas dan bawah mengubah kelas, RT atau R2 memilih cara menjawab, lalu A menyatakan siap. Begitu kedua pemain siap, hitungan 5, 4, 3, 2, 1 dimulai. Tombol tidak menjawab apa pun selama hitungan.

| Pilih pelajaran di peta Indonesia | Pilih sisi dengan stik | Hitungan sebelum mulai |
|---|---|---|
| ![Peta Indonesia dengan delapan belas pelajaran](docs/33-Pulau.png) | ![Empat stik di layar pilih sisi](docs/34-Pilih-Sisi.png) | ![Hitungan mundur sebelum bermain](docs/35-Hitungan.png) |

Kursor pergi ke arah tuas, termasuk menyerong. Tuas boleh langsung diputar ke arah lain tanpa kembali ke tengah dulu.

Stik yang tidak memilih sisi tidak bisa ikut campur. START menjeda permainan, dan peta mengingat pelajaran terakhir. Saat main sendiri, hanya stik yang memulai permainan yang berfungsi. Setiap pemain memiliki soal, waktu dan skor sendiri. Petunjuk, 50:50 dan beku waktu masing-masing hanya bisa dipakai sekali per permainan.

Di Bahasa Jawa bab **Aksara Jawa**, contekan aksara, pasangan dan sandhangan selalu tampil di atas soal. Anak mencocokkan sambil belajar membaca.

![Contekan aksara, pasangan dan sandhangan di atas soal duel](docs/36-Contekan-Aksara.png)

### Balapan keliling Indonesia

Enam mobil, tiga putaran, sendiri atau berdua di layar terbagi. Tabrak bola tanya, jawab soalnya, dan dapatkan senjata: kelapa, roket kembang api, durian, layang-layang, cabai, petir, perisai, atau bintang. Kalau salah, mobilnya meledak. Mobil komputer juga menjawab soal, dan mereka juga bisa salah.

Ada sembilan belas lintasan: Tugu Muda, Malioboro, Asia Afrika, Bundaran HI, Jembatan Ampera, Pantai Losari, Kelok Sembilan, Jembatan Youtefa, sepuluh sirkuit dari Mandalika sampai Merauke, dan Taman Nusantara. Bentuk jalannya disusun dari data © [kontributor OpenStreetMap](https://www.openstreetmap.org/copyright), lalu dipendekkan dan dilebarkan supaya seru.

| Balapan di kota | Sembilan belas lintasan |
|---|---|
| ![Harimau membalap melewati bangunan kota](docs/41-Balapan.png) | ![Pilihan lintasan balap](docs/42-Lintasan.png) |

### Dua permainan khusus berdua

**Tarung.** Pilih satu dari sembilan hewan Indonesia dan satu dari lima belas tempat, misalnya Monas atau Candi Borobudur. Jawaban benar membuat hewanmu memukul, dan yang lebih cepat memukul dulu. Benar tiga kali berturut-turut, pukulannya super. Setiap ronde mulai dari nol dan dimainkan sampai K.O. Siapa yang lebih dulu menang dua ronde menjadi juara.

| Komodo melawan badak di Monas | Pilih arena |
|---|---|
| ![Duel Tarung, dua soal singkat di bawah arena](docs/37-Tarung.png) | ![Lima belas arena di Indonesia](docs/38-Arena.png) |

**Cerdas Cermat.** Satu soal diperebutkan berdua. Yang cepat dan benar mendapat 250 poin, yang salah kehilangan 100. Kalau yang pertama salah, jawabannya belum diperlihatkan sampai lawannya mendapat giliran. Jumlah soalnya acak dan dirahasiakan, jadi yang tertinggal tetap punya harapan.

| Berebut satu soal | Soal dengan peraga 3D |
|---|---|
| ![Dua pemain berebut satu soal Matematika](docs/39-Cerdas-Cermat.png) | ![Papan pengungkit miring setelah dijawab](docs/40-Peraga-3D.png) |

### Layar akhir dengan pilihan

Jawaban benar berturut-turut menyalakan api di sekitar poin. Setelah selesai, pilih **Main lagi**, **Ganti permainan**, **Ganti pelajaran**, atau **Selesai**. Tombol **Lihat yang salah** menunjukkan soal yang belum benar beserta penjelasannya.

![Layar akhir dengan gelar kemenangan dan empat pilihan](docs/43-Layar-Akhir.png)

Ada tujuh belas pelajaran dan satu pilihan Campuran. Banknya berisi sekitar 54.000 soal, sebagian berupa variasi dari soal yang sama. Di versi ini soalnya ditulis ulang dengan bahasa anak kelas 4 sampai 6. Soal lama yang terlalu sulit atau terlalu mirip tidak lagi muncul, jadi jumlahnya lebih sedikit daripada versi 5.3.0. Soal itu [disimpan terpisah](pc/bank-smp) sebagai bahan untuk SMP. Yang paling sedikit adalah Seni Musik, Religiusitas, PJOK, Sejarah, dan Pancasila. Soal yang berkaitan dengan benda, hewan, atau tempat ditemani gambarnya. Sebagian soal memakai peraga 3D yang bergerak. Tersedia juga 128 rekaman Listening ElevenLabs dan musik ElevenLabs Music yang berbeda di tiap pelajaran. Game bisa dimainkan luring. Untuk ZIP, ekstrak seluruh folder sebelum membuka EXE. Tidak perlu memasang Rust atau WebView2 untuk bermain. Pemasang mempertahankan instalasi lama.

[Panduan PC 5.4.0](pc/Cara-Main.txt) · [Cara menyunting bank](pc/bank/README.md) · [Kode Rust dan panduan build](pc) · [Semua rilis](https://github.com/jatikur13-dev/petualangan-si-jenius/releases)

## Lisensi

Gratis untuk semua orang: murid, orang tua, guru, dan sekolah.

| Boleh tanpa minta izin | Perlu izin tertulis |
|---|---|
| Dipakai untuk belajar dan mengajar | Memperjualbelikan gim ini atau hasil ubahannya |
| Disalin dan dibagikan gratis | Mengganti nama aplikasi |
| Di-*fork*, direvisi, dan diperbarui, lalu dibagikan gratis | |

Izin tertulis diberikan oleh Arstema atau pemilik repo. Ajukan lewat [Issues](https://github.com/jatikur13-dev/petualangan-si-jenius/issues). Teks lengkapnya ada di [LICENSE](LICENSE). Foto, huruf, musik, dan komponen pihak lain mengikuti [ketentuan masing-masing](docs/KREDIT.md).

<details>
<summary>Versi terdahulu, panduan Windows 4.9 dan Android 4.1</summary>

**[Unduh EXE Windows 4.9](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.9/Petualangan-Si-Jenius-4.9.exe) · [Unduh APK Android 4.1](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.1/Petualangan-Si-Jenius-4.1.apk) · [Unduh HTML luring 4.9](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.9/Petualangan-Si-Jenius-4.9.html)**

[Semua rilis dan SHA-256](https://github.com/jatikur13-dev/petualangan-si-jenius/releases) · [Panduan keluarga dan guru](docs/Cara-Main.txt)

![Beranda dengan pilihan mode stik untuk tiap pemain](docs/09-Pilih-Stik.png)

## Mulai bermain

| Perangkat | Cara membuka |
| --- | --- |
| Android 8 atau lebih baru | Minta bantuan orang dewasa untuk memasang APK. Pakai versi 4.1 di kedua HP untuk bermain bersama. |
| Windows 64-bit | Jalankan EXE di PC dengan Microsoft Edge WebView2 Runtime. Menu langsung siap dikendalikan dengan stik. |
| Browser | Unduh satu berkas HTML, lalu buka di Chrome atau Edge. Semua gambar, soal, dan musik sudah ada di dalamnya. |

Di Windows dan HTML 4.9, pilih **Main Sendiri → pelajaran → kelas 4, 5, atau 6 → mode**. Pilih Geografi, Matematika, IPA, Bahasa Indonesia, Bahasa Jawa, Bahasa Inggris, Sejarah Indonesia, atau Pengetahuan Umum. Coba juga Campuran, Peta Interaktif, dan Misi Sehari-hari.

![Pilihan kelas 4, 5 dan 6 untuk IPA](docs/18-Pilih-Kelas.png)

### Pepak Basa Jawa

Pilih **Main Sendiri → Bahasa Jawa → kelas → materi**. Buka **Ringkasan Pepak** sebelum bermain untuk melihat sembilan halaman contoh. Setelah itu pilih satu bab atau **Semua materi**. Pada **Duel 2 Pemain** di PC, pilih satu materi untuk dimainkan bersama, lalu atur kelas masing-masing.

| Bab | Contoh latihan | Variasi per kelas |
|---|---|---:|
| Aksara Jawa | Membaca bakti, membandingkan 20 pasangan dan memilih sandhangan yang tepat | 1.600 |
| Unggah-ungguh | Kula nedha, Simbah dhahar | 850 |
| Pewayangan | Pandhawa, silsilah keluarga, Ramayana, Punakawan dan pentas wayang | 900 |
| Kawruh basa | Anak kewan, kosok balen dan dasanama | 900 |
| Kasusastran | Macapat, paribasan dan cangkriman | 750 |

Semua bab bisa dimainkan di kelas 4, 5 dan 6. Kelas yang lebih tinggi mendapat lebih banyak latihan pasangan dan tugas mengurutkan beberapa petunjuk. Label **latihan bunyi** berarti anak cukup membaca gabungan huruf. Latihan ini tidak selalu membentuk kata. Aksara rekan seperti fa dan za tidak diujikan. Huruf Jawa sudah disertakan sehingga permainan dapat berjalan luring.

| Pilih materi | Pelajari pasangan |
|---|---|
| ![Menu Pepak](docs/26-Pepak.png) | ![Contoh bakti dan sampun](docs/27-Pasangan.png) |
| **Baca dua kata** | **Kenali keluarga wayang** |
| ![Latihan dua kata](docs/28-Maca.png) | ![Tentukan ibu tokoh wayang](docs/29-Wayang.png) |

Pembagian kelas adalah rancangan latihan dalam game. Guru bisa menyesuaikan dengan ragam bahasa dan materi di sekolahnya. Lihat [rujukan Pepak dan aksara](docs/KREDIT.md#bahasa-jawa). Paket Android 4.1 belum memuat Bahasa Jawa.

### Perjalanan dari pagi sampai malam

[Putar cuplikan empat aransemen, 36 detik](https://github.com/jatikur13-dev/petualangan-si-jenius/releases/download/v4.8/Empat-Langit-4.8.mp3). Musik dibuat di dalam game dan bisa diputar tanpa koneksi. Cuplikan memperdengarkan empat birama dari tiap suasana.

| 1 · Langit Pagi | 2 · Bukit Ungu |
|---|---|
| ![Kartu petunjuk bernomor di pulau saat pagi](docs/20-Langit-Pagi.png) | ![Tabel pengamatan di bukit saat senja](docs/21-Bukit-Ungu.png) |
| **3 · Puncak Bara** | **4 · Laut Bintang** |
| ![Soal Boss dengan bingkai emas](docs/22-Puncak-Bara.png) | ![Soal malam di bawah bulan sabit](docs/23-Laut-Bintang.png) |

Di **Pengaturan** atau **Jeda**, tekan tombol di bawah **Tempo musik** untuk beralih antara **Dinamis** dan **Tetap**. Tempo tetap memberi irama 100 ketuk per menit dan jam permainan tetap mengikuti aturan mode. Volume musik dan efek suara bisa diatur terpisah. Pilihan berlaku selama game terbuka.

- **Tantangan** mengikuti tabel di bawah. Musik beralih bertahap. Tinggi nada tidak berubah ketika tempo naik.
- **Survival** berganti suasana setiap lima jawaban benar sampai tahap keempat. Waktu menjawab tetap 20 detik.
- **Belajar** juga berganti suasana setiap lima jawaban benar, dengan tempo tetap 100 BPM.
- **Duel satu layar** berganti suasana setiap sepuluh jawaban benar gabungan. Kedua pemain mendengar satu irama dan masing-masing tetap punya jam sendiri.

### Bank latihan

Setiap pelajaran menyediakan **5.000 variasi soal per kelas**. Delapan pelajaran dan tiga kelas menghasilkan 120.000 variasi. Campuran mengambil soal dari kedelapan pelajaran. Peta Interaktif dan Misi Sehari-hari masing-masing punya 5.000 variasi tambahan per kelas.

Game menyusun soal dari contoh, pasangan konsep, tabel pengamatan, bacaan, lokasi, dan data hitung. Konsep dasar bisa sama di beberapa kelas. Kelas mengubah komposisi latihan, contoh yang dipilih atau cara mengolah informasi. Pengacakan letak A–D tidak menambah hitungan. Angka ini menyatakan variasi latihan yang diperiksa otomatis. Belum ada penelaahan manual oleh guru untuk setiap variasi.

Saat menjawab soal tentang makanan hewan, bandingkan makanan kedua hewan. Keempat jawaban sama-sama memakai istilah kelompok hewan. Untuk soal hitungan, perhatikan angkanya karena pilihan memakai satuan yang sama.

![Hitungan di papan tulis](docs/24-Hitung.png)

## Aturan Windows dan HTML 4.9

Tidak ada batas jumlah soal. Dalam Main Sendiri, setiap kelas dan pelajaran punya urutan acak sendiri. **Main Lagi** mengulang skor dari nol dan melanjutkan urutan soal yang tersisa. Soal yang salah masuk ke rapor. Setelah semua soal dalam pilihan itu habis atau saat aplikasi dibuka kembali, bank itu diacak dari awal. Menutup game atau memuat ulang halaman menghapus riwayat. Tiap 10 jawaban benar, soal berikutnya adalah **Boss** senilai 500 poin. Setelah itu ronde berlanjut.

| Mode | Aturan |
| --- | --- |
| Belajar | Jawab sebanyak mungkin dalam 5 menit. |
| Tantangan | Mudah 3 menit, Sedang 2 menit, Sulit 1 menit. Benar menambah 1 detik, salah mengurangi 3 detik. Kecepatan jam naik setiap 5 jawaban. |
| Survival | Selalu 20 detik per soal, termasuk Boss. Salah atau kehabisan waktu mengosongkan satu hati. Jika waktu habis, soal berikutnya langsung tampil selama masih ada hati. Ketika hati terakhir kosong, rapor muncul. |
| Duel | Di PC, masing-masing mulai dengan 2 menit. Benar +1 detik, salah −3 detik. Skor tertinggi menang. |

Jawaban benar bernilai **100 poin**. Setiap lima jawaban benar beruntun memberi bonus **250 poin**. Setelah sepuluh jawaban benar, kamu mendapat soal Boss bernilai **500 poin**. Buka rapor di akhir ronde untuk melihat soal yang salah dan cara menjawabnya. Saat bermain lagi, skor kembali ke nol dan urutan soal solo berlanjut.

![Survival dengan dua nyawa tersisa dan satu hati kosong](docs/16-Survival.png)

### Kecepatan jam dan tempo Tantangan

| Soal | Level | Waktu terpakai dalam 10 detik nyata | Warna langit | Tempo dinamis |
| --- | --- | --- | --- | --- |
| 1–5 | 1 | 10 detik | Biru pagi | 100 BPM |
| 6–10 | 2 | 11 detik | Ungu senja | 110 BPM |
| 11–15 | 3 | 12 detik | Merah bara | 120 BPM |
| 16 dan seterusnya | 4 | 13 detik | Biru kehitaman | 130 BPM |

Jam Tantangan berhenti sebentar saat game menampilkan hasil jawaban. Angka di atas berlaku untuk ketiga pilihan durasi. Memulai ronde baru mengembalikan kecepatan awal.

![Dua pemain pada tahap Laut Bintang](docs/25-Duel-Malam.png)

### Memeriksa versi

Judul jendela dan menu Pengaturan menampilkan versi 4.9. Game berjalan luring. Untuk memperbarui, unduh dan buka EXE atau HTML yang baru. Rilis ini tidak mengganti salinan lama di perangkat.

## Duel dengan dua HP

1. Sambungkan dua HP ke Wi-Fi pribadi yang sama, atau nyalakan hotspot di satu HP lalu sambungkan HP kedua.
2. Di HP pertama, pilih **Duel 2 Pemain → Buat ruang** dan pilih pelajaran.
3. Di HP kedua, pilih **Duel 2 Pemain → Gabung ruang**. Pindai QR di dalam game atau ketik alamat dan PIN enam angka.
4. Di HP kedua, pilih **Aku Siap**. Di HP pertama, tekan **Mulai Duel**.

HP pertama menjadi tuan rumah sementara. Kedua HP bertukar pengaturan ronde dan skor melalui jaringan lokal. Izin kamera hanya diperlukan untuk pemindaian QR. Jika ada beberapa alamat jaringan, coba **Ganti alamat** dan pindai QR baru. Jika Wi-Fi membatasi hubungan antarperangkat, coba hotspot pribadi. Bluetooth langsung belum didukung.

## Duel dua stik di Windows dan HTML 4.9

1. Gunakan **mouse, keyboard atau stik** untuk memilih **Duel 2 Pemain** dan pelajaran. Klik **Mulai Duel** atau tekan Enter kapan saja. Stik tetap bisa didaftarkan setelah soal tampil.
2. P1 menekan **A / ✕** di stik yang diinginkan. Lepaskan, lalu P2 menekan **A / ✕** di stik lain. Dua tombol pendaftaran ini tidak dihitung sebagai jawaban. Stik lain boleh tetap aktif.
3. Pilih kelas 4, 5 atau 6 untuk setiap pemain. Klik angkanya atau gunakan kiri dan kanan di stikmu setelah terdaftar. Kelas kalian bisa sama atau berbeda. Tiap pemain mengambil soal dari bank kelasnya sendiri. Permainan membagi soal agar satu soal tidak diterima kedua pemain, termasuk jika mereka memilih kelas berbeda.
4. Jika masih di lobi, tekan **Start** atau klik **Mulai Duel**. Tekan **R2 / RT** untuk mengubah mode tiap pemain sebelum bermain.
5. Waktu, soal dan bantuan tiap pemain terpisah. Rapor P1 dan P2 tersedia setelah kedua jam habis.

![Contoh simulasi kelas 4 melawan kelas 6 dengan stik kedua dan ketiga](docs/15-Lintas-Kelas.png)

### Duel cepat di PC

Pilih **Alternatif** dengan RT / R2 untuk menjawab langsung memakai A, B, X, Y atau ✕, ○, □, △. Dalam mode Normal, tekan lalu lepas tombol arah untuk setiap langkah. Menahan arah tidak mengulang gerakan.

EXE 4.9 memakai urutan gerakan analog, tekanan dan pelepasan tombol dari SDL3, termasuk ketika beberapa gerakan terjadi di antara dua pembacaan. Saat hasil jawaban terlihat, panel tersebut mengabaikan tombol jawaban sampai soal baru tampil. Tunggu sekitar 0,34 detik setelah benar atau 0,51 detik setelah salah. Pemain lain tetap bisa menjawab.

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

**Pengujian PC 4.9** meliputi 33 kombinasi pilihan solo dan kelas, sembilan pasangan kelas pada duel, serta simulasi tiga stik SDL di EXE. Pengujian langsung tombol fisik di ROG Ally masih diperlukan untuk memastikan perilaku perangkat tersebut.

Game Windows menggunakan WebView2 untuk tampilan dan C# untuk membaca stik. HTML mandiri menggunakan Gamepad API browser. APK 4.1 diuji pada emulator Android 15 sebagai tamu dengan lawan simulasi di PC. Duel dua HP fisik belum diuji.

</details>
