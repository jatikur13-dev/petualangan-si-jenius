# Mengelola bank soal PC

Tutup game sebelum mengubah data. Cadangkan berkas asli di luar folder bank. Gunakan penyunting teks UTF-8 seperti VS Code. Setiap baris berisi satu objek JSON yang utuh. Tidak ada koma pemisah antarbaris. Baris kosong dilewati.

| Materi | Folder |
|---|---|
| Geografi dan peta buta | `geo`, `map` |
| Matematika dan soal sehari-hari | `math`, `daily` |
| IPA, sejarah, pengetahuan umum | `ipa`, `sejarah`, `umum` |
| Bahasa Indonesia, Inggris, Jawa | `id`, `en`, `jawa` |
| Listening lintas kelas | `listening/kata.jsonl` |

Setiap folder pelajaran memiliki `kelas-4.jsonl`, `kelas-5.jsonl`, dan `kelas-6.jsonl`. Campuran mengambil soal dari sepuluh pelajaran. Listening memakai daftar kata tersendiri.

## Menambah satu soal

Misalnya tambahkan baris ini ke `ipa/kelas-4.jsonl`.

```json
{"id":"ipa/daun/001","topik":"Tumbuhan","soal":"Bagian mana yang paling banyak membuat makanan pada tanaman mangga?","pilihan":["Daun","Akar","Batang","Bunga"],"jawaban":"Daun","petunjuk":["Cari bagian yang lebar dan hijau."],"bahasan":"Daun menangkap cahaya matahari untuk membuat makanan bagi tanaman.","visual":{},"bab":0}
```

- Pertahankan ID saat menyunting. Untuk menambah soal, gunakan ID baru yang unik dalam berkas itu. Untuk menghapus soal, hapus satu baris utuh.
- Tulis empat pilihan berbeda. Isi jawaban harus sama persis dengan salah satunya. Urutan diacak saat dimainkan.
- Petunjuk berbentuk daftar teks. Tulis bahasan singkat yang menjelaskan mengapa jawabannya benar.
- Gunakan `visual.prompt` untuk bacaan atau tabel, `visual.photo` untuk nama foto tanpa ekstensi di assets/foto, atau `visual.diagram` untuk kunci gambar di assets/math4.json dan berkas sejenis. Untuk peta, ikuti contoh data wilayah, pin, koordinat, dan pilihan nama kota dalam bank map.
- Khusus Jawa, bab 1 sampai 5 berturut-turut berarti aksara, unggah-ungguh, pewayangan, kawruh basa, dan kasusastran.
- Khusus Listening, `visual.audio` berisi nama berkas tanpa ekstensi, misalnya `listen`. Sediakan audio/listen.wav dari ElevenLabs dengan artikulasi jelas, PCM 16-bit mono 22.050 Hz. Gunakan huruf Latin, angka, garis bawah atau tanda hubung pada nama berkas.
- Sisakan variasi soal yang cukup untuk kedua pemain. Saat persediaan habis, permainan mengocok lagi. Jumlah baris bisa berubah tanpa kompilasi ulang.

## Periksa hasil

Buka PowerShell di folder game. Hasil pemeriksaan akan ditulis ke `hasil-uji.txt` di direktori kerja.

```powershell
Start-Process -FilePath .\Petualangan-Si-Jenius-5.0.exe -WindowStyle Hidden -Wait -ArgumentList '--cek-bank'
Get-Content .\hasil-uji.txt
```

Bila ada masalah, periksa nama berkas, nomor baris atau kunci media dalam laporan. Validasi struktur tidak memeriksa kebenaran materi. Minta guru meninjau isi soal baru.
