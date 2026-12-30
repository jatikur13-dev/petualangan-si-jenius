// Each line describes one relation. All alternatives within a set answer the same question.
const themes={ipa:[],en:[],id:[],sejarah:[],umum:[],jawa:[]};
function theme(k,title,label,hint,data){
 const rows=data.trim().split('\n').map(line=>line.trim().split('|'));
 const terms=rows.map(row=>row[0]),examples=[];
 for(const [term,...clues] of rows)for(const cue of clues)examples.push({term,cue});
 if(new Set(terms).size!==terms.length||terms.length<3||new Set(examples.map(r=>r.cue)).size!==examples.length)throw Error(title);
 themes[k].push({k,title,label,hint,terms,examples})
}
theme('ipa','Jenis makanan hewan','kelompok hewan berdasarkan makanannya','Tumbuhan saja, hewan saja, atau keduanya? Cocokkan satu per satu.',`
Herbivor|Kelinci makan rumput dan daun|Sapi makan jerami dan rumput|Kambing makan daun dan rumput|Koala memakan daun eukaliptus|Kuda makan jerami dan rumput|Rusa makan pucuk daun|Gajah makan daun dan kulit kayu
Karnivor|Harimau memangsa rusa|Elang memangsa tikus|Buaya memangsa ikan|Katak memakan serangga|Ular sanca menelan tikus|Singa memburu zebra|Laba-laba menangkap lalat
Omnivor|Ayam makan biji dan cacing|Tikus makan padi dan serangga|Bebek makan biji dan keong|Beruang makan beri dan ikan|Monyet makan buah dan serangga|Burung gagak makan buah dan ulat|Babi makan umbi dan cacing`)
theme('ipa','Perubahan wujud','perubahan wujud','Bayangkan wujud sebelum dan sesudahnya. Uap air adalah gas.',`
Mencair|Es batu jadi air|Lilin padat jadi cair|Mentega meleleh|Cokelat padat meleleh
Membeku|Air jadi es batu|Lilin cair mengeras|Cokelat cair memadat|Air kolam jadi es
Menguap|Baju basah mengering|Genangan air mengering|Air mendidih jadi uap|Keringat di kulit mengering
Mengembun|Uap jadi titik air di kaca|Embun pagi di daun|Tetes air di luar gelas es|Uap jadi air di tutup panci
Menyublim|Kapur barus lama-lama habis|Es kering langsung jadi gas|Es langsung jadi uap
Mengkristal|Uap air langsung jadi es|Gas langsung menjadi padat|Uap air jadi bunga es`)
theme('ipa','Alat tubuh','organ atau bagian tubuh','Telusuri ke mana udara, makanan, atau darah bergerak.',`
Jantung|Memompa darah|Berdetak di dada
Paru-paru|Menukar oksigen dan karbon dioksida|Berisi kantong udara alveolus
Lambung|Mengaduk makanan dengan asam|Kantung setelah kerongkongan
Usus halus|Menyerap sebagian besar sari makanan|Memiliki jonjot penyerap nutrisi
Ginjal|Menyaring darah dan membentuk urine|Membuat urine dari sisa metabolisme
Otak|Pusat berpikir|Pusat pengatur gerakan sadar
Kerongkongan|Menyalurkan makanan ke lambung|Mendorong makanan setelah ditelan
Usus besar|Memadatkan sisa makanan jadi feses|Bagian usus setelah usus halus
Hati|Menghasilkan empedu|Tempat pembentukan cairan empedu`)
theme('ipa','Bagian tumbuhan','bagian tumbuhan','Pikirkan tugas bagian itu, dari dalam tanah sampai ujung pohon.',`
Akar|Menyerap air dari tanah|Menambatkan pohon di tanah|Bagian yang membesar pada wortel
Batang|Menopang ranting dan daun|Bagian tebu yang diperas|Bagian pohon penghasil kayu utama
Daun|Tempat utama fotosintesis|Bagian hijau bayam yang lebar|Helaian dengan tulang menyirip
Bunga|Tempat benang sari dan putik|Bagian mawar yang bermahkota|Tempat penyerbukan mangga
Buah|Melindungi biji mangga|Berasal dari bakal buah|Bagian berdaging pada pepaya
Biji|Asal kecambah kacang hijau|Mengandung embrio tanaman|Bagian kedelai bahan baku tempe`)
theme('ipa','Jenis gaya','gaya utama','Cari apa yang menarik, mendorong, atau menahan benda.',`
Gravitasi|Buah jatuh ke tanah|Hujan jatuh ke bumi|Bola yang dilempar naik kembali turun
Gesek|Rem menahan roda|Ban mencengkeram jalan|Amplas mengikis kayu|Telapak sepatu menahan selip
Magnet|Kompas menunjuk utara|Besi tertarik magnet|Dua kutub utara saling menolak
Pegas|Ketapel melontarkan batu|Per mengembalikan tombol|Busur melontarkan anak panah|Trampolin memantulkan tubuh
Otot|Tangan mengangkat tas|Kaki mengayuh sepeda|Lengan menarik tali|Anak mendorong meja
Listrik statis|Penggaris digosok menarik kertas|Balon digosok menarik rambut|Sisir digosok menarik tisu`)
theme('ipa','Energi keluaran','hasil perubahan energi utama','Perhatikan manfaat yang dicari dari alatnya.',`
Cahaya|Senter menerangi jalan|Lampu menerangi kamar|Proyektor menyorot layar|Lampu lalu lintas menyala
Panas|Setrika menghangatkan kain|Pemanggang memanaskan roti|Ketel listrik memanaskan air|Penanak nasi memasak beras
Gerak|Kipas memutar baling-baling|Blender memutar pisau|Motor menggerakkan roda|Mesin memutar tabung cuci
Bunyi|Bel memberi tanda masuk|Radio memutar lagu|Pengeras suara berbunyi|Sirene memberi peringatan
Listrik|Panel surya mengisi baterai|Dinamo sepeda memasok arus|Generator memasok arus ke rumah`)
theme('ipa','Habitat dan adaptasi','habitat yang paling cocok','Cocokkan suhu, kadar garam, dan ketersediaan air dengan kebutuhan makhluk hidup.',`
Gurun|Kaktus menyimpan air di batang|Unta di hamparan pasir kering|Rubah fennec bertelinga lebar
Kutub utara|Beruang kutub berburu di es|Rubah Arktik berganti bulu putih|Narwal berenang di laut Arktik
Air tawar|Ikan lele hidup di kolam|Teratai tumbuh di danau|Gurami di kolam tanpa garam
Laut|Ikan badut bersama anemon|Paus menyelam di samudra|Bintang laut di terumbu karang
Hutan bakau|Pohon bakau di air payau|Akar tunjang di pantai berlumpur|Kepiting bakau di muara
Hutan hujan|Orangutan di tajuk pohon Borneo|Rafflesia di rimba Sumatra|Owa berayun di hutan tropis`)
theme('ipa','Pengelompokan hewan','kelompok hewan','Ingat ciri tubuh, cara bernapas, dan cara merawat anaknya.',`
Mamalia|Paus biru|Kelelawar|Duyung|Lumba-lumba|Platipus
Burung|Penguin|Kasuari|Burung unta|Rangkong|Cenderawasih
Reptil|Penyu|Komodo|Ular piton|Buaya|Iguana
Amfibi|Katak pohon|Salamander|Kodok sawah|Sesilia
Ikan|Hiu paus|Kuda laut|Pari manta|Belut sawah|Ikan buntal
Serangga|Kumbang|Capung|Lebah madu|Kupu-kupu|Belalang`)
theme('ipa','Perpindahan panas','cara panas berpindah','Sentuhan langsung, aliran zat, atau pancaran tanpa sentuhan?',`
Konduksi|Gagang logam panci ikut panas|Ujung sendok dalam teh ikut panas|Setrika menyentuh kain|Mentega meleleh di wajan panas|Panas cangkir sampai ke tangan
Konveksi|Air panas bergerak naik di panci|Udara hangat naik di balon|Angin laut bergerak ke darat|Asap hangat naik di cerobong|Udara dingin turun dari AC
Radiasi|Matahari menghangatkan bumi|Panas api terasa dari jauh|Lampu inframerah menghangatkan|Sinar matahari menghangatkan kulit|Panas bara terasa dari samping`)
theme('ipa','Indra dan rangsangan','alat indra','Apa rangsangan yang diterima tubuh?',`
Mata|Membedakan warna|Melihat ukuran huruf|Mengenali kilat|Membaca rambu
Telinga|Membedakan nada|Mendengar guntur|Menyimak bisikan|Mengenali suara burung
Hidung|Mencium aroma jeruk|Membaui asap|Mengenali wangi melati|Mencium bau sampah
Lidah|Mengecap rasa asin|Merasakan pahit|Mengecap manisnya gula|Mengecap asamnya lemon
Kulit|Meraba kain halus|Merasakan dingin di tangan|Mengenali tekstur pasir|Meraba duri kasar`)
theme('ipa','Sumber listrik','pembangkit listrik','Cari sumber energi yang memutar turbin atau menghasilkan arus.',`
PLTA|Aliran sungai memutar turbin|Air bendungan memutar kincir|Air terjun menggerakkan turbin
PLTB|Angin memutar turbin|Hembusan udara di bukit|Baling-baling besar di ladang angin
PLTS|Cahaya matahari di panel|Sel surya di atap|Panel fotovoltaik di siang hari
PLTP|Uap dari panas bumi|Sumur panas bumi di pegunungan|Panas dari dalam bumi
PLTD|Mesin diesel berbahan solar|Motor diesel memutar generator|Bahan bakar minyak diesel`)
theme('ipa','Daur hidup kupu-kupu','tahap hidup','Telur menetas menjadi larva. Larva berubah jadi pupa lalu serangga dewasa.',`
Telur|Butir kecil di bawah daun|Tahap sebelum menetas|Butiran yang diletakkan induk
Larva|Ulat memakan daun|Tahap ulat berganti kulit|Ulat tumbuh makin besar
Pupa|Tahap kepompong|Perubahan di dalam kepompong|Fase setelah ulat sebelum dewasa
Imago|Kupu-kupu dewasa terbang|Kupu-kupu dewasa bertelur|Kupu-kupu mengisap nektar`)

theme('id','Kata tanya','kata tanya','Tentukan jenis informasi yang harus diisi.',`
Siapa|Nama pemenang|Nama penemu|Identitas pengirim|Nama ketua kelas
Apa|Nama barang yang hilang|Judul buku|Nama makanan|Jenis kendaraan
Kapan|Waktu keberangkatan|Tanggal lomba|Hari perayaan|Waktu panen
Di mana|Lokasi upacara|Letak perpustakaan|Tempat tinggal|Lokasi penemuan
Mengapa|Penyebab macet|Alasan terlambat|Sebab tanaman layu|Alasan pergi
Bagaimana|Cara merawat ikan|Proses membuat tempe|Cara memakai kompas|Langkah melipat kertas
Berapa|Jumlah penonton|Harga buku|Banyaknya peserta|Panjang jembatan`)
theme('id','Tujuan kalimat','jenis kalimat','Perhatikan kata pembuka, maksud penutur, dan tanda akhirnya.',`
Ajakan|Ayo, kita menanam pohon!|Mari kita bergotong royong!|Yuk, kita baca bersama!|Mari kita bernyanyi!
Larangan|Jangan masuk ke sini!|Dilarang menginjak rumput!|Jangan berlari di kelas!|Jangan sentuh kaca itu!
Pertanyaan|Pukul berapa sekarang?|Di mana tasmu?|Mengapa ia menangis?|Kapan kamu berangkat?
Berita|Kami belajar di kelas.|Kapal itu sudah tiba.|Ibu membaca buku.|Awan menutupi bulan.
Perintah|Tutup pintu itu!|Rapikan tempat tidurmu!|Susun buku ini!|Ambilkan sapu!
Seruan kagum|Wah, indah sekali!|Amboi, merdunya!|Wow, megah sekali!|Wah, hebat benar!`)
theme('id','Kelas kata','jenis kata','Coba pasangkan dengan kata sangat untuk sifat atau sedang untuk kegiatan.',`
Benda|lemari|sepeda|jendela|sekolah|piring|perahu
Kerja|menjahit|menulis|mendayung|melompat|berlari|menanam
Sifat|ramah|teliti|jujur|licin|cerdas|lembut
Bilangan|delapan|seribu|tujuh|sebelas|seratus|tiga
Ganti orang|mereka|kami|kita|saya|kamu|beliau`)
theme('id','Kata penghubung','hubungan antargagasan','Carilah kata penghubung dalam kalimat.',`
Sebab|Ia tidur karena lelah.|Kami berteduh sebab hujan.|Ia absen karena sakit.
Tujuan|Ia belajar agar lulus.|Makanlah supaya sehat.|Ia berlatih agar mahir.
Syarat|Jika hujan, aku pulang.|Bila lapar, makanlah.|Kalau sempat, mampirlah.
Pertentangan|Ia kecil tetapi kuat.|Aku suka apel, tetapi ia tidak.|Hari panas, tetapi ia menggigil.
Pilihan|Teh atau susu?|Jalan kaki atau naik bus?|Pensil atau pena?
Waktu|Ia datang ketika hujan.|Aku pulang setelah les.|Cuci tangan sebelum makan.
Penambahan|Ia membawa tas dan topi.|Ada air serta buah.|Kami membaca dan menulis.`)
theme('id','Unsur cerita','unsur cerita','Bedakan siapa, kapan, di mana, urutan kejadian, dan pesan cerita.',`
Tokoh|Kancil yang cerdik|Nenek penjual jamu|Raja yang bijak|Seekor semut pekerja
Latar waktu|Pada dini hari|Saat liburan sekolah|Ketika matahari terbenam|Menjelang malam
Latar tempat|Di tepi danau|Di istana raja|Di halaman sekolah|Di tengah hutan
Amanat|Hendaknya kita jujur.|Jangan cepat menyerah.|Kita harus menepati janji.|Hormatilah orang lain.
Sudut pandang|Penutur memakai kata aku|Cerita dituturkan orang ketiga|Narator menjadi tokoh utama`)
theme('id','Ungkapan','arti ungkapan','Bayangkan arti kiasannya, bukan arti tiap kata.',`
Oleh-oleh|buah tangan|cendera mata dari perjalanan
Sombong|besar kepala|tinggi hati
Kesayangan|buah hati|anak emas
Suka menolong|ringan tangan saat membantu|murah hati kepada sesama
Bangkrut|gulung tikar|usaha tutup karena rugi
Topik obrolan|buah bibir|bahan pembicaraan
Tidak bertanggung jawab|cuci tangan dari masalah|lepas tangan dari tugas
Tertangkap|masuk perangkap|terjerat jebakan`)
theme('id','Bentuk baku','ejaan baku','Cermati huruf yang berbeda. Bacalah perlahan.',`
Apotek|apotik
Izin|ijin
Risiko|resiko
Aktivitas|aktifitas
Nasihat|nasehat
Praktik|praktek
Antre|antri
Objek|obyek
Jadwal|jadual
Sistem|sistim
Kualitas|kwalitas
Atlet|atlit
Sekadar|sekedar
Kreativitas|kreatifitas
Zaman|jaman
Cokelat|coklat
Februari|Pebruari
November|Nopember`)
theme('id','Teks bacaan','jenis teks','Pilih menurut tujuan utama penulis.',`
Prosedur|Langkah menanak nasi|Cara merakit layang-layang|Petunjuk mencuci tangan|Cara membuat jus
Deskripsi|Gambaran rinci sebuah taman|Lukisan suasana pantai|Uraian ciri fisik hewan
Narasi|Kisah petualangan nelayan|Cerita tentang persahabatan|Dongeng dari negeri awan
Persuasi|Ajakan menghemat air|Imbauan agar rajin membaca|Bujukan untuk menabung
Eksplanasi|Proses terjadinya hujan|Mengapa gerhana terjadi|Proses terbentuknya pelangi`)
theme('id','Imbuhan','awalan','Pisahkan bagian yang melekat di depan kata dasarnya.',`
ber-|berlayar|berlari|bermain|berjalan|bertemu
ter-|terjatuh|terbawa|terlihat|terangkat|terbaca
di-|ditulis|dibeli|disiram|dijemur|dijahit
mem-|membaca|membawa|membeli|membuka|membantu
men-|mendayung|mendengar|menjaga|menjual|menjemur
meng-|mengangkat|menggambar|menggali|mengisi|mengukir`)
theme('id','Tanda baca','tanda baca','Periksa fungsi tanda itu di dalam tulisan.',`
Titik|Akhir kalimat berita|Sesudah singkatan hlm|Akhir pernyataan
Koma|Pemisah unsur perincian|Pemisah sapaan dari kalimat|Sesudah kata penghubung Namun di awal
Tanya|Akhir pertanyaan langsung|Akhir kalimat bertanya|Penutup kalimat Siapa namamu
Seru|Akhir perintah tegas|Akhir seruan kagum|Penutup larangan tegas
Petik|Pengapit ucapan langsung|Pengapit judul puisi dalam kalimat|Pengapit judul lagu dalam kalimat
Hubung|Antara dua bagian kata ulang|Penghubung ke dan angka 2|Penyambung bagian kata saat ganti baris`)
theme('en','School supplies','arti kata','Think of the things inside your classroom.',`
Pencil|pensil|alat tulis dari grafit
Eraser|penghapus|alat menghapus pensil
Ruler|penggaris|alat membuat garis lurus
Notebook|buku catatan|buku untuk mencatat
Scissors|gunting|alat memotong kertas dengan dua bilah
Glue|lem|perekat kertas
Backpack|ransel|tas yang dipakai di punggung
Sharpener|rautan|alat meruncingkan pensil
Crayon|krayon|pewarna berbahan lilin
Chalk|kapur tulis|batang kapur untuk papan tulis`)
theme('en','Animal clues','nama hewan dalam bahasa Inggris','Find a special feature of each animal.',`
Elephant|gajah|I have a long trunk.
Giraffe|jerapah|I have a very long neck.
Rabbit|kelinci|I hop and have long ears.
Turtle|kura-kura|I have a shell and four legs.
Butterfly|kupu-kupu|I was once a caterpillar.
Bee|lebah|I make honey.
Octopus|gurita|I have eight arms.
Zebra|zebra|I look like a striped horse.
Kangaroo|kanguru|I hop with a pouch.
Penguin|penguin|I am a bird that swims in icy seas.`)
theme('en','Word families','kelompok kata','Find what the English words have in common.',`
Fruit|apple|pear|mango|grape|watermelon
Clothes|shirt|skirt|trousers|jacket|dress
Animal|tiger|monkey|lizard|eagle|whale
Vehicle|bus|truck|bicycle|train|boat
Colour|purple|yellow|orange as a colour|brown|blue
Body part|elbow|knee|finger|shoulder|ankle
Job|farmer|nurse|pilot|baker|dentist`)
theme('en','Pronouns','kata ganti subjek','I untuk diri sendiri. We mencakup penutur. They untuk beberapa orang lain.',`
She|my mother|my aunt|my sister|my grandmother|the girl
He|my uncle|my brother|my father|the boy|my grandfather
It|a red ball|my pencil|the old car|a tree|one book
They|my friends|two children|the boys|my parents|three books
We|my sister and I|my friends and I|my father and I|you and I|the boys and I`)
theme('en','Places','tempat dalam bahasa Inggris','What happens at each place?',`
Library|perpustakaan|Borrow a book here.
Bakery|toko roti|Buy freshly baked bread here.
Hospital|rumah sakit|Doctors treat patients here.
Airport|bandara|Planes take off here.
Station|stasiun|Wait for a train here.
Museum|museum|See objects from history here.
Kitchen|dapur|Cook meals at home here.
Classroom|ruang kelas|Our teacher teaches us here.
Garden|kebun|Grow flowers here.
Playground|tempat bermain|We play on the swings here.`)
theme('en','Action words','kata kerja bahasa Inggris','Bayangkan kegiatan yang dilakukan.',`
Read|membaca|melihat dan memahami tulisan
Write|menulis|menuangkan kata di kertas
Run|berlari|bergerak cepat dengan kaki
Swim|berenang|bergerak seperti ikan di air
Drink|minum|meneguk air
Eat|makan|menyantap nasi
Draw|menggambar|membuat sketsa
Sing|bernyanyi|melantunkan lagu
Jump|melompat|meloncat
Sleep|tidur|terlelap
Clap|bertepuk tangan|menepukkan kedua telapak tangan`)
theme('en','English opposites','lawan kata bahasa Inggris','Carilah arti yang berlawanan.',`
Cold|hot
Small|big
Short|tall
Slow|fast
Easy|difficult
Clean|dirty
Full|empty
Happy|sad
Young|old (age)
Far|near
Dark|bright
Dry|wet
Heavy|light (weight)
Quiet|noisy
Late|early
Strong|weak
Thin|thick
Cheap|expensive`)
theme('en','Family tree','hubungan keluarga','My artinya milikku. Perhatikan siapa orang tuanya.',`
Mother|ibu|my father's wife
Father|ayah|my mother's husband
Uncle|paman|my father's brother|my mother's brother
Aunt|bibi|my father's sister|my mother's sister
Grandfather|kakek|my mother's father|my father's father
Grandmother|nenek|my father's mother|my mother's mother
Cousin|sepupu|my aunt's child|my uncle's child
Niece|keponakan perempuan|my sister's daughter
Nephew|keponakan laki-laki|my brother's son`)
theme('en','Time expressions','ungkapan waktu','Pikirkan hari ini sebagai titik awal.',`
Yesterday|kemarin|sehari sebelum hari ini
Tomorrow|besok|sehari setelah hari ini
Today|hari ini|hari yang sedang berlangsung
Last week|pekan lalu|minggu sebelum minggu ini
Next week|pekan depan|minggu setelah minggu ini
Last year|tahun lalu|tahun sebelum tahun ini
Next year|tahun depan|tahun setelah tahun ini
Tonight|malam ini|malam pada hari ini`)
theme('en','Question words','kata tanya bahasa Inggris','Perhatikan jawaban yang diminta dalam kalimat.',`
Who|siapa|a person's name
Where|di mana|a place
When|kapan|a time
Why|mengapa|a reason
How many|berapa banyak benda|the number of books
How much|berapa harganya|the price of a bag
How old|berapa usia|a child's age
How far|berapa jauh|a distance`)

theme('sejarah','Sekitar Proklamasi','tokoh yang dimaksud','Bedakan tugas perumus, pengetik, pembaca, dan penjahit bendera.',`
Soekarno|Membaca Proklamasi|Menulis konsep Proklamasi|Presiden pertama RI
Hatta|Wakil presiden pertama|Proklamator asal Bukittinggi|Bapak Koperasi Indonesia
Fatmawati|Menjahit Sang Saka|Ibu negara pertama|Penjahit bendera pusaka
Sayuti Melik|Mengetik teks Proklamasi|Pengetik naskah dari tulisan tangan
Ahmad Soebardjo|Menjemput ke Rengasdengklok|Menteri luar negeri pertama
Maeda|Laksamana tuan rumah perumusan|Pemilik rumah perumusan naskah
Sukarni|Mengusulkan tanda tangan dua proklamator|Pemuda pengusul Soekarno-Hatta sebagai penanda tangan`)
theme('sejarah','Pahlawan Nusantara','nama pahlawan','Perhatikan asal daerah dan peran tokohnya.',`
Pattimura|Thomas Matulessy|Perlawanan Saparua|Pejuang Maluku tahun 1817
Diponegoro|Pemimpin Perang Jawa|Perlawanan di Jawa tahun 1825|Pangeran yang diasingkan ke Makassar
Cut Nyak Dien|Istri Teuku Umar|Pejuang Aceh yang diasingkan ke Sumedang
Hasanuddin|Ayam Jantan dari Timur|Sultan Gowa penentang VOC
Tuanku Imam Bonjol|Pemimpin Perang Padri|Pejuang dari Bonjol
Sudirman|Panglima gerilya yang ditandu|Panglima Besar pertama TNI
Bung Tomo|Penyemangat Surabaya lewat radio|Pejuang Surabaya bernama Sutomo
Kartini|Penulis surat dari Jepara|Hari lahirnya 21 April|Tokoh dalam Habis Gelap Terbitlah Terang
Ki Hadjar|Pendiri Taman Siswa|Tokoh pendidikan lahir 2 Mei|Pencetus semboyan Tut Wuri Handayani`)
theme('sejarah','Jejak kerajaan','kerajaan','Raja, prasasti, dan pusat kerajaan dapat menjadi petunjuk.',`
Kutai Martadipura|Prasasti Yupa|Raja Mulawarman|Kerajaan Hindu di tepi Mahakam
Tarumanagara|Raja Purnawarman|Prasasti Ciaruteun|Prasasti Tugu
Sriwijaya|Prasasti Kedukan Bukit|Balaputradewa|Pusat belajar Buddha di Sumatra
Majapahit|Mahapatih Gajah Mada|Raja Hayam Wuruk|Pusatnya di Trowulan
Samudra Pasai|Sultan Malik al-Saleh|Kesultanan di sekitar Lhokseumawe
Gowa|Sultan Hasanuddin|Benteng Somba Opu
Demak|Raden Patah|Masjid Agung Demak|Sultan Trenggana
Singhasari|Ken Arok|Raja Kertanegara|Candi Singosari`)
theme('sejarah','Meneliti masa lalu','jenis bukti sejarah','Perhatikan bahan, bentuk, dan cara bukti itu dibuat.',`
Prasasti|Tulisan pada batu Yupa|Tulisan raja pada lempeng tembaga|Batu bertulis Ciaruteun
Relief|Pahatan cerita di dinding candi|Ukiran timbul kisah pelayaran|Gambar timbul pada batu candi
Arca|Patung Buddha di Borobudur|Patung Ganesha kuno|Patung dewa dari batu
Naskah|Tulisan tangan di daun lontar|Kisah lama ditulis di kertas|Teks Proklamasi tulisan tangan
Sumber lisan|Cerita saksi pertempuran|Wawancara dengan pejuang|Penuturan saksi mata
Foto|Potret pejuang oleh juru foto|Hasil jepretan upacara 1945|Potret hitam putih dari kamera`)
theme('sejarah','Peringatan nasional','tanggal peringatan','Hubungkan peristiwa dengan tanggal peringatannya setiap tahun.',`
21 April|Hari Kartini|Kelahiran R.A. Kartini
2 Mei|Hari Pendidikan Nasional|Kelahiran Ki Hadjar Dewantara
20 Mei|Hari Kebangkitan Nasional|Berdirinya Budi Utomo
1 Juni|Hari Lahir Pancasila|Pidato Pancasila Soekarno tahun 1945
17 Agustus|Hari Kemerdekaan RI|Pembacaan Proklamasi
28 Oktober|Hari Sumpah Pemuda|Ikrar pemuda tahun 1928
10 November|Hari Pahlawan|Peringatan pertempuran Surabaya
22 Desember|Hari Ibu di Indonesia|Pembukaan Kongres Perempuan I`)
theme('sejarah','Kota bersejarah','kota terkait peristiwa','Bayangkan lokasi peristiwa pada peta Indonesia.',`
Jakarta|Pembacaan Proklamasi|Kongres Pemuda II|Perumusan di rumah Maeda
Surabaya|Pertempuran 10 November|Perobekan bendera di Hotel Yamato|Kota perjuangan Bung Tomo
Bandung|Konferensi Asia Afrika|Peristiwa Lautan Api|Lokasi Gedung Merdeka
Yogyakarta|Serangan Umum 1 Maret 1949|Kota berdirinya Taman Siswa|Lokasi Kongres Perempuan I
Bukittinggi|Kota kelahiran Bung Hatta|Kota tempat Jam Gadang
Semarang|Pertempuran Lima Hari|Kota tempat Lawang Sewu
Makassar|Lokasi Benteng Rotterdam|Kota wafatnya Diponegoro
Ambarawa|Palagan yang dipimpin Sudirman pada Desember 1945|Lokasi Monumen Palagan Ambarawa`)
theme('sejarah','Peristiwa dan tahun','tahun kejadian','Bandingkan dengan tahun kemerdekaan Indonesia, 1945.',`
1908|Budi Utomo berdiri|Awal yang diperingati sebagai Kebangkitan Nasional
1928|Sumpah Pemuda|Kongres Pemuda II|Indonesia Raya diperdengarkan di Kongres Pemuda II
1945|Proklamasi RI|Pengesahan UUD 1945|Peristiwa Rengasdengklok
1946|Bandung Lautan Api|Ibu kota RI pindah ke Yogyakarta
1949|Konferensi Meja Bundar|Serangan Umum 1 Maret|Penyerahan kedaulatan kepada RIS
1955|Konferensi Asia Afrika|Pemilu pertama di Indonesia
1967|Deklarasi Bangkok|Berdirinya ASEAN
1998|Awal era Reformasi|B.J. Habibie menjadi presiden`)
theme('sejarah','Lembaga dan pertemuan','nama lembaga atau pertemuan','Perhatikan siapa yang hadir dan apa hasil pertemuannya.',`
BPUPKI|Sidang membahas dasar negara|Forum pidato 1 Juni 1945|Badan penyelidik persiapan kemerdekaan
PPKI|Mengesahkan UUD 1945|Memilih presiden dan wakil pertama|Panitia sidang 18 Agustus
Panitia Sembilan|Perumus Piagam Jakarta|Kelompok perumus beranggotakan 9 tokoh
Kongres Pemuda II|Melahirkan Sumpah Pemuda|Pertemuan pemuda Oktober 1928
KAA|Pertemuan di Bandung tahun 1955|Melahirkan Dasasila Bandung
KMB|Perundingan di Den Haag tahun 1949|Konferensi penyerahan kedaulatan ke RIS`)
theme('sejarah','Daerah perjuangan','daerah perjuangan utama','Hubungkan tokoh atau perlawanan dengan daerahnya.',`
Aceh|Cut Nyak Dien|Teuku Umar|Cut Meutia|Panglima Polim
Maluku|Pattimura|Martha Christina Tiahahu|Perlawanan Saparua
Sumatera Barat|Tuanku Imam Bonjol|Perang Padri|Perlawanan di Bonjol
Sulawesi Selatan|Sultan Hasanuddin|Perlawanan Kerajaan Gowa|Perang Makassar
Kalimantan Selatan|Pangeran Antasari|Perang Banjar
Bali|I Gusti Ngurah Rai|Puputan Margarana
Jawa Tengah|Pertempuran Ambarawa|Perang Lima Hari di Semarang`)
theme('umum','Alat ukur','alat yang tepat','Tentukan dulu apa yang perlu diukur.',`
Termometer|Suhu tubuh|Suhu air|Suhu ruangan
Neraca|Massa tepung|Massa paket|Massa buah
Stopwatch|Waktu lomba lari|Durasi renang|Catatan waktu per putaran
Kompas|Arah mata angin|Arah utara saat mendaki|Arah timur di hutan
Meteran pita|Lingkar pinggang|Lingkar kepala|Panjang kain
Gelas ukur|Volume air di laboratorium|Volume minyak dalam mL
Anemometer|Kecepatan angin|Laju tiupan angin
Barometer|Tekanan udara|Tekanan atmosfer`)
theme('umum','Alat musik','cara memainkan alat musik','Bayangkan tindakan yang menghasilkan bunyi utamanya.',`
Dipetik|Gitar akustik dengan jari|Kecapi|Sasando|Harpa|Ukulele
Digesek|Biola dengan busur|Rebab|Selo dengan busur|Viola dengan busur
Ditiup|Seruling|Trompet|Saksofon|Klarinet|Harmonika
Dipukul|Gong|Kolintang|Kendang|Tifa|Bonang
Digoyang|Angklung|Marakas|Kerincing yang dikocok`)
theme('umum','Cabang olahraga','cabang olahraga','Cermati alat, lapangan, dan teknik khasnya.',`
Bulu tangkis|Kok dan raket|Servis memakai kok|Piala Thomas
Tenis meja|Bet dan bola kecil|Net di atas meja|Pukulan dengan bet
Panahan|Busur dan anak panah|Membidik papan dengan busur
Sepak bola|Tendangan sudut|Penjaga gawang di tim 11 orang|Tendangan dari titik 11 meter
Bola basket|Bola masuk ring|Lemparan bebas ke ring|Tembakan tiga angka
Bola voli|Enam pemain dan net tinggi|Libero dan smes di atas net|Rotasi enam pemain
Renang|Gaya dada di kolam|Gaya kupu-kupu|Gaya punggung di kolam
Atletik|Lompat jauh|Lari estafet|Tolak peluru`)
theme('umum','Tata surya','planet','Hitung posisi dari Matahari atau kenali ciri khusus planet.',`
Merkurius|Terdekat dari Matahari|Planet terkecil|Planet pertama
Venus|Bintang Kejora|Planet kedua|Planet terpanas
Bumi|Planet ketiga|Tempat manusia tinggal|Planet dengan satelit Bulan
Mars|Planet merah|Planet keempat|Memiliki Fobos dan Deimos
Jupiter|Planet terbesar|Planet kelima|Memiliki Bintik Merah Besar
Saturnus|Planet keenam|Planet bercincin paling mencolok|Memiliki satelit Titan
Uranus|Planet ketujuh|Sumbu rotasinya hampir rebah|Memiliki satelit Titania
Neptunus|Planet kedelapan|Terjauh dari delapan planet|Memiliki satelit Triton`)
theme('umum','Dunia kerja','profesi','Cari pekerjaan yang paling khusus menangani tugas itu.',`
Apoteker|Meracik obat di apotek|Melayani resep di apotek
Arsitek|Merancang gedung|Mendesain tata ruang rumah
Pustakawan|Mengatur koleksi perpustakaan|Melayani peminjaman buku
Kartografer|Membuat peta|Merancang simbol kartografis
Arkeolog|Meneliti artefak kuno|Menggali situs purbakala
Astronom|Meneliti bintang|Mempelajari gerak planet
Dokter hewan|Merawat kucing sakit|Memvaksin ternak
Meteorolog|Meneliti cuaca|Menganalisis data prakiraan cuaca
Ahli geologi|Meneliti lapisan batuan|Mengkaji pembentukan batuan`)
theme('umum','Pancasila','nomor sila','Perhatikan lambang dan nilai utamanya.',`
Sila pertama|Bintang emas|Ketuhanan Yang Maha Esa|Menghormati ibadah teman
Sila kedua|Rantai emas|Kemanusiaan yang adil dan beradab|Mengakui persamaan martabat manusia
Sila ketiga|Pohon beringin|Persatuan Indonesia|Menjaga persatuan bangsa
Sila keempat|Kepala banteng|Musyawarah untuk mufakat|Menghargai pendapat dalam rapat
Sila kelima|Padi dan kapas|Keadilan sosial bagi seluruh rakyat Indonesia|Pemerataan kesejahteraan`)
theme('umum','Karya dan penciptanya','jenis pekerjaan kreatif','Bedakan pembuat karya dengan orang yang memainkannya.',`
Komponis|Menggubah musik|Membuat komposisi lagu
Koreografer|Menyusun gerak tari|Merancang tarian
Sutradara|Mengarahkan adegan film|Memimpin pementasan drama
Dirigen|Memimpin orkestra|Memberi aba-aba paduan suara
Ilustrator|Menggambar isi buku cerita|Membuat gambar pendamping teks
Pematung|Memahat patung|Membuat arca dari batu
Dalang|Memainkan wayang|Mengisi suara tokoh wayang kulit
Penyair|Menulis puisi|Menciptakan sajak`)
theme('umum','Benua','benua letak negara','Ingat letak negara pada peta dunia.',`
Asia|Jepang|Thailand|India|Nepal|Mongolia
Afrika|Kenya|Nigeria|Maroko|Ghana|Tanzania
Eropa|Polandia|Jerman|Austria|Italia|Swedia
Amerika Utara|Kanada|Meksiko|Kuba|Panama|Jamaika
Amerika Selatan|Brasil|Cile|Peru|Argentina|Kolombia`)
theme('umum','Rumah dan budaya','provinsi asal','Ingat daerah asal budaya yang disebutkan.',`
Sumatera Barat|Rumah Gadang|Tari Piring|Randai
Bali|Tari Kecak|Tari Pendet|Pura Besakih
Aceh|Tari Saman|Rumoh Aceh|Tari Seudati
Jawa Barat|Tari Jaipong|Gedung Sate|Tangkuban Parahu
Sulawesi Selatan|Tongkonan Toraja|Tari Pakarena|Permainan sepak raga Makassar
Sumatera Selatan|Rumah Limas Palembang|Tari Gending Sriwijaya|Pempek Palembang
Nusa Tenggara Timur|Sasando Rote|Rumah adat Wae Rebo|Tari Caci Manggarai`)
theme('umum','Satuan besaran','besaran yang diukur','Pikirkan apa yang ditunjukkan oleh satuannya.',`
Panjang|kilometer|milimeter|sentimeter|meter
Massa|kilogram|gram|miligram|ton
Volume|liter|mililiter|sentimeter kubik|meter kubik
Luas|hektare|meter persegi|kilometer persegi
Waktu|menit|jam|detik|hari
Suhu|derajat Celsius|kelvin|derajat Fahrenheit`)
