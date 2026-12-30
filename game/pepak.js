// Pepak for primary school. Each line has one answer followed by its cues.
// Use related alternatives, and keep the speaker separate from the person honoured.
const pepakChapters=[
 ['Kabeh','Semua materi','Campuran lima bab',5000],
 ['Aksara','Aksara Jawa','Pasangan lan sandhangan',1600],
 ['Unggah','Unggah-ungguh','Ngoko, krama, lan tata krama',850],
 ['Wayang','Pewayangan','Paraga lan silsilah',900],
 ['Kawruh','Kawruh basa','Tembung lan jeneng',900],
 ['Sastra','Kasusastran','Macapat, paribasan, cangkriman',750]
];
let pepakChoice=0;
const pepakTopic=new Map();
function pepak(chapter,title,label,hint,lines){
 theme('jawa',title,label,hint,lines);
 pepakTopic.set(title,chapter)
}
pepak(2,'Ngoko lan krama','padanan krama','Bayangkan kamu sedang berbicara dengan orang yang lebih tua.',`
Kula|Aku
Panjenengan|Kowe (untuk orang yang dihormati)
Menika|Iki
Menapa|Apa
Sinten|Sapa
Pundi|Endi
Kados pundi|Kepiye
Sampun|Wis
Dereng|Durung
Badhé|Arep
Saged|Bisa
Wonten|Ana
Boten|Ora
Saking|Saka
Dhateng|Menyang
Kathah|Akeh`)
pepak(2,'Krama kanggo awaké dhéwé','kata krama untuk diri sendiri','Kalau bercerita tentang dirimu, gunakan krama tanpa meninggikan dirimu sendiri.',`
Nedha|Aku mangan|Saya makan
Tilem|Aku turu|Saya tidur
Kesah|Aku lunga|Saya pergi
Wangsul|Aku mulih|Saya pulang
Ningali|Aku ndeleng|Saya melihat
Tumbas|Aku tuku|Saya membeli
Mbeta|Aku nggawa|Saya membawa
Gadhah|Aku duwe|Saya punya
Nami|Jenengku (kata dasar)|Nama saya (kata dasar)`)
pepak(2,'Krama inggil','kata halus untuk orang yang dihormati','Yang ditinggikan adalah orang yang diceritakan. Perhatikan kegiatannya.',`
Dhahar|Simbah makan|Bapak mangan
Saré|Ibu tidur|Eyang turu
Tindak|Pak Guru pergi|Bapak lunga
Kondur|Bu Guru pulang|Simbah mulih
Rawuh|Pak Lurah datang|Ibu teka
Ngendika|Eyang berbicara|Pak Guru kandha
Mirsani|Ibu melihat|Bapak ndeleng
Lenggah|Pak Guru duduk|Simbah lungguh
Paring|Ibu memberi|Bapak menehi
Mundhut|Bapak membeli|Ibu tuku
Kagungan|Simbah mempunyai|Eyang duwe
Ngasta|Ibu membawa|Pak Guru nggawa`)
pepak(2,'Pérangan awak','krama inggil bagian tubuh','Pilih kosakata untuk menyebut bagian tubuh orang yang dihormati.',`
Mustaka|Sirah|Kepala
Rikma|Rambut
Soca|Mripat|Mata
Grana|Irung|Hidung
Talingan|Kuping|Telinga
Waos|Untu|Gigi
Asta|Tangan
Samparan|Sikil|Kaki
Jangga|Gulu|Leher
Padharan|Weteng|Perut`)
pepak(2,'Tata krama','ucapan yang sesuai','Perhatikan apakah kamu ingin berterima kasih, menyapa, meminta izin, atau menjawab.',`
Matur nuwun|Diberi hadiah|Dibantu membawa buku|Diberi bekal
Nyuwun pangapunten|Tidak sengaja menyenggol|Meminta maaf karena terlambat|Merusak mainan teman
Nuwun sewu|Permisi hendak lewat|Permisi sebelum menyela
Sugeng enjing|Menyapa pada pagi hari|Bertemu guru pukul tujuh pagi
Sugeng sonten|Menyapa saat sore|Menyapa Pak Guru pukul empat sore
Sugeng ndalu|Menyapa saat malam|Bertemu tetangga pukul delapan malam
Mangga pinarak|Mengajak tamu mampir|Mempersilakan tamu singgah
Sami-sami|Menjawab ucapan terima kasih
Nyuwun tulung|Meminta bantuan|Memohon pertolongan`)
pepak(2,'Wektu','padanan krama','Cari bentuk krama dari keterangan waktu dalam petunjuk.',`
Enjing|Esuk
Siyang|Awan (waktu)
Sonten|Sore
Dalu|Bengi
Kala wingi|Wingi
Benjing|Sesuk
Mangké|Mengko
Sapunika|Saiki
Rumiyin|Biyen
Warsa|Taun`)
pepak(3,'Pandhawa Lima','nama Pandhawa','Dalam wayang Jawa, tiga kakak adalah putra Kunti. Dua adik kembar adalah putra Madrim.',`
Puntadewa|Pandhawa paling tuwa|Jeneng liyané Yudhistira|Raja ing Amarta|Pemilik Jamus Kalimasada
Bima|Pandhawa nomer loro|Jeneng liyané Werkudara|Bapaké Gatotkaca|Duwé kuku Pancanaka|Jeneng liyané Bratasena
Arjuna|Pandhawa nomer telu|Jeneng liyané Janaka|Bapaké Abimanyu|Ksatria ing Madukara|Jeneng liyané Permadi
Nakula|Pandhawa nomer papat|Jeneng liyané Pinten|Sedulur kembaré Sadewa
Sadewa|Pandhawa paling enom|Jeneng liyané Tangsen|Sedulur kembaré Nakula`)
pepak(3,'Silsilah wayang','nama ayah dalam cerita wayang Jawa','Bapaké berarti ayahnya. Ikuti garis keluarga satu generasi ke atas.',`
Pandu|Bapaké Puntadewa|Bapaké Werkudara|Bapaké Arjuna|Bapaké Nakula|Bapaké Sadewa
Bima|Bapaké Antareja|Bapaké Antasena|Ayah Gatotkaca
Arjuna|Bapaké Irawan|Bapaké Wisanggeni|Ayah Abimanyu
Abimanyu|Bapaké Parikesit
Salya|Bapaké Banowati|Bapaké Surtikanti
Drupada|Bapaké Srikandi|Bapaké Drupadi
Destarata|Bapaké Duryudana|Bapaké Dursasana
Basudewa|Bapaké Kresna|Bapaké Baladewa|Bapaké Sembadra
Dasarata|Bapaké Rama|Bapaké Laksmana|Bapaké Bharata
Janaka (raja Mithila)|Bapaké Sinta ing Ramayana`)

pepak(3,'Silsilah ibu','nama ibu tokoh','Ibuné berarti ibunya. Ingat keluarga para Pandhawa dan anak-anak mereka.',`
Kunti|Ibuné Puntadewa|Ibuné Bima|Ibuné Arjuna|Ibuné Karna
Madrim|Ibuné Nakula|Ibuné Sadewa
Arimbi|Ibuné Gatotkaca
Sembadra|Ibuné Abimanyu
Utari|Ibuné Parikesit
Gendari|Ibuné Duryudana|Ibuné Dursasana
Nagagini|Ibuné Antareja
Urangayu|Ibuné Antasena
Anjani|Ibuné Anoman
Drupadi|Ibuné Pancawala`)
pepak(3,'Ramayana','tokoh Ramayana','Bayangkan perjalanan Rama mencari Sinta dan bantuan dari para wanara.',`
Rama|Suaminé Sinta|Putra Dasarata sing dadi raja Ayodya|Kakangé Laksmana, garwané Sinta
Sinta|Garwané Rama|Putri saka Mantili|Diculik Rahwana menyang Alengka
Laksmana|Adik Rama yang ikut ke hutan|Menjaga Sinta saat Rama berburu
Rahwana|Raja ing Alengka sing nyulik Sinta|Jeneng liyané Dasamuka|Kakangé Kumbakarna
Anoman|Wanara putih|Putrané Anjani|Utusan Rama sing ngobong Alengka
Jatayu|Manuk sing nyoba nylametaké Sinta|Burung penolong yang melawan Rahwana
Kumbakarna|Raseksa gedhé sing seneng turu|Adik Rahwana yang membela Alengka
Wibisana|Adik Rahwana di pihak Rama|Seduluré Dasamuka sing mbantu Rama
Sugriwa|Raja wanara sekutu Rama|Adhiné Subali`)
pepak(3,'Punakawan','nama Punakawan','Perhatikan ciri khas tokoh punakawan dalam wayang kulit Jawa gaya Surakarta atau Yogyakarta.',`
Semar|Pengasuh Gareng, Petruk lan Bagong|Pamomong para satriya|Jeneng liyané Badranaya|Dikenal sebagai Ismaya
Gareng|Jeneng lengkapé Nala Gareng|Tangan ceko lan sikil pincang|Kakangé Petruk ing urutan punakawan
Petruk|Irung dawa lan awak dhuwur|Punakawan sing dhuwur kuru|Jeneng liyané Kanthong Bolong
Bagong|Punakawan mirip Semar bermata bulat|Adhik ragilé Gareng lan Petruk|Diceritakan berasal dari bayangan Semar`)
pepak(3,'Pentas wayang','istilah dalam pertunjukan','Bedakan orang yang bertugas, alat yang dipakai, dan bagian pertunjukan.',`
Dhalang|Sing nglakokaké wayang|Pencerita yang menyuarakan tokoh
Sindhèn|Penyanyi wanita pengiring gamelan
Niyaga|Sing nabuh gamelan|Para penabuh alat musik
Kelir|Layar putih kanggo wayang|Layar tempat terlihatnya bayangan
Blencong|Lampu tradisional ing pagelaran|Pelita yang menerangi kelir
Debog|Batang pisang untuk menancapkan wayang
Gunungan|Wayang wujudé kaya gunung|Kayon penanda pergantian adegan
Kothak|Peti tempat menyimpan wayang
Gamelan|Seperangkat alat musik pengiring
Cempala|Pemukul kotak yang digunakan dalang`)
pepak(3,'Negara wayang','kerajaan atau tempat tokoh','Kenali nama tempat dalam kisah wayang Jawa.',`
Amarta|Negarané Pandhawa|Kerajaan Puntadewa
Astina|Negara Kurawa|Kerajaan Duryudana
Dwarawati|Kerajaan Kresna
Mandura|Kerajaan Baladewa
Pringgandani|Kerajaan Gatotkaca
Alengka|Kerajaan Rahwana
Ayodya|Kerajaan Dasarata
Ngawangga|Kerajaan Karna
Mandraka|Kerajaan Salya
Pancala|Kerajaan Drupada
Wirata|Kerajaan Matswapati
Madukara|Kasatriyané Arjuna`)
pepak(4,'Anak kewan','nama anak hewan','Anaké berarti anaknya. Setiap hewan di sini punya sebutan khusus untuk anaknya.',`
Pedhèt|Anaké sapi
Gudèl|Anaké kebo
Bélo|Anaké jaran
Cempe|Anaké wedhus
Kuthuk|Anaké pitik
Meri|Anaké bebek
Kirik|Anaké asu
Cindhil|Anaké tikus
Genjik|Anaké celeng
Bledug|Anaké gajah
Cemeng|Anaké kucing`)
pepak(4,'Dasanama','nama lain yang searti','Satu hal dapat memiliki beberapa nama, terutama dalam cerita atau tembang.',`
Srengéngé|Surya|Bagaskara|Aditya
Rembulan|Candra|Sasangka
Banyu|Tirta|Warih
Geni|Agni|Dahana
Angin|Bayu|Maruta
Bumi|Bawana|Pertiwi
Gunung|Ardi|Wukir
Segara|Samodra|Jaladri
Langit|Akasa|Tawang
Kembang|Sekar|Puspa`)
pepak(4,'Kosok balen','lawan kata','Kosok balen artinya berlawanan makna. Ucapkan kedua kata sebagai pasangan.',`
Cilik|Gedhé
Cendhèk|Dhuwur
Cendhak|Dawa
Adoh|Cedhak
Abot|Entheng
Padhang|Peteng
Akeh|Sithik
Teles|Garing
Gampang|Angel
Panas|Adhem
Kandel|Tipis
Alon|Banter
Anyar|Lawas
Larang|Murah
Resik|Reged
Mlebu|Metu`)
pepak(4,'Silsilah kulawarga','nama hubungan keluarga','Paklik atau bulik lebih muda dari ayah atau ibu. Pakdhe dan budhe lebih tua.',`
Pakdhe|Kakangé bapak|Kakangé ibu
Budhe|Mbaké bapak|Mbaké ibu
Paklik|Adhiné bapak sing lanang|Adhiné ibu sing lanang
Bulik|Adhiné bapak sing wadon|Adhiné ibu sing wadon
Simbah kakung|Bapaké bapak|Bapaké ibu
Simbah putri|Ibuné bapak|Ibuné ibu
Putu|Anaké anakku
Buyut|Anaké putuku
Ponakan|Anaké kakangku|Anaké adhiku
Mantu|Bojo saka anakku`)

pepak(4,'Kahanan','arti kata sifat','Bayangkan rasa, suhu, warna, atau keadaan yang dilukiskan.',`
Merah|Abang
Hitam|Ireng
Hijau|Ijo
Ungu|Wungu (warna)
Manis|Legi
Pedas|Pedhes
Asam|Kecut
Pahit|Pait
Hambar|Anyep (rasa)
Harum|Arum
Dingin|Adhem
Gelap|Peteng
Terang|Padhang
Basah|Teles
Kering|Garing`)
pepak(4,'Papan lan arah','arah dalam bahasa Indonesia','Bayangkan peta. Lor di atas dan kidul di bawah.',`
Utara|Lor
Selatan|Kidul
Barat|Kulon
Timur|Wétan
Kiri|Kiwa
Kanan|Tengen
Depan|Ngarep
Belakang|Mburi
Atas|Ndhuwur
Bawah|Ngisor
Dalam|Njero
Luar|Njaba`)
pepak(4,'Tembung aran','nama benda dalam bahasa Jawa','Cari nama barang yang biasa dipakai di rumah, sekolah, atau kebun.',`
Lawang|Pintu
Jendhéla|Jendela
Piring|Alas makan berbentuk bundar
Sendhok|Sendok
Pacul|Cangkul
Payung|Pelindung dari hujan yang digenggam
Klambi|Baju
Kathok|Celana
Kluwung|Pelangi
Watu|Batu
Godhong|Daun
Oyot|Akar
Uwit|Pohon
Beras|Biji padi yang telah dikupas
Sega|Nasi
Pari|Padi`)
pepak(4,'Jinis tembung','jenis kata','Aran menamai benda, kriya menyatakan kegiatan, sifat menjelaskan keadaan, dan wilangan menyebut jumlah.',`
Tembung aran|Meja|Kursi|Buku|Sepatu
Tembung kriya|Mlaku|Nulis|Maca|Mlayu
Tembung sifat|Ayu|Pinter|Sregep|Lemes
Tembung wilangan|Telu|Pitu|Sanga|Rolas
Tembung sesulih|Aku|Kowe|Dheweke|Kula`)
pepak(5,'Paribasan','makna ungkapan','Cari pesan dalam ungkapan. Jangan hanya menerjemahkan tiap kata.',`
Baik atau buruk akan terlihat|Becik ketitik, ala ketara
Sukses perlu pengorbanan|Jer basuki mawa béya
Perbuatan kita ada akibatnya|Sapa nandur bakal ngundhuh
Berhasil karena tekun|Sing sapa temen bakal tinemu
Selama hidup ada rezeki|Ana dina ana upa
Terbiasa karena sering berlatih|Witing bisa jalaran saka kulina
Maju perlahan asal tercapai|Alon-alon waton kelakon
Rukun membuat kuat|Rukun agawe santosa
Pertengkaran melemahkan|Crah agawe bubrah
Jangan merasa paling hebat|Aja dumeh
Berbuat baik tanpa pamrih|Sepi ing pamrih, ramé ing gawé`)
pepak(5,'Tembung entar','makna kiasan','Tembung entar dipakai sebagai kiasan. Singkirkan arti harfiahnya.',`
Suka mencuri|Dawa tangané
Sombong|Gedhé endhasé
Sabar|Dawa ususé|Lobok atiné
Tidak percaya diri|Cilik atiné
Mudah memaafkan|Jembar segarané
Bekerja keras|Adus kringet
Hatinya mantap|Gilig atiné
Mencicipi beragam makanan lezat|Mogèl ilaté
Sedang susah|Peteng jagadé
Bersikap santun|Alus budiné
Senang menggunjing|Tipis lambéné`)
pepak(5,'Cangkriman','jawaban teka-teki','Bayangkan benda atau hewan yang digambarkan. Cocokkan semua cirinya.',`
Payung|Yen udan dibukak ing dhuwur sirah
Sapu|Sikilku akèh, gawéanku nyapu
Jam|Duwé jarum nanging ora bisa njahit
Sisir|Untuku akèh, kanggo ngrapèkaké rambut
Lilin|Yen murub awakku saya cendhak
Bantal|Empuk lan kanggo sanggan sirah nalika turu
Buku|Duwé kaca akèh lan isiné tulisan
Sepatu|Sepasang, ana taliné, dianggo ing sikil
Pitik|Kukuruyuk nalika ésuk
Kucing|Seneng mburu tikus lan muni méong
Bekicot|Mlaku alon nggawa omah ing geger
Kupu-kupu|Biyèn uler, saiki mabur ing kembang
Gajah|Awakku gedhé lan irungku dawa kanggo nyemprot banyu
Penyu|Urip ing segara lan ngendhog ing wedhi`)
pepak(5,'Paugeran tembang','istilah macapat','Satu pada terdiri dari beberapa gatra. Satu gatra terdiri dari beberapa wanda.',`
Guru gatra|Banyak baris dalam satu bait|Cacahing larik ing sapada|Paugeran yang menghitung baris
Guru wilangan|Jumlah suku kata setiap baris|Cacahing wanda saben gatra|Angka 12 dalam pola 12u
Guru lagu|Vokal terakhir pada setiap baris|Swara pungkasan saben gatra|Huruf u dalam pola 12u
Pada|Satu bait tembang|Kumpulan gatra dalam satu bait
Gatra|Sebaris tembang|Siji larik
Wanda|Suku kata|Bagian bunyi seperti bu dan ku dalam buku`)
pepak(5,'Tembang macapat','nama tembang','Angka menunjukkan banyak suku kata dan huruf menunjukkan vokal terakhir. Perhatikan juga banyak barisnya.',`
Pocung|4 gatra, wiwitané 12u|12u • 6a • 8i • 12a
Maskumambang|4 gatra, wiwitané 12i|12i • 6a • 8i • 8a
Gambuh|5 gatra, wiwitané 7u|7u • 10u • 12i • 8u • 8o
Kinanthi|6 gatra, wiwitané 8u|8u • 8i • 8a • 8i • 8a • 8i
Mijil|6 gatra, wiwitané 10i|10i • 6o • 10é • 10i • 6i • 6u
Pangkur|7 gatra, wiwitané 8a
Durma|7 gatra, wiwitané 12a
Sinom|9 gatra, wiwitané 8a
Dhandhanggula|10 gatra, wiwitané 10i
Asmaradana|7 gatra, wiwitané 8i
Megatruh|5 gatra, wiwitané 12u`)
pepak(5,'Ragam sastra Jawa','jenis karya atau permainan kata','Bedakan puisi, kisah, dialog, dan permainan tebak-tebakan.',`
Geguritan|Puisi Jawa modern|Puisi Jawa bebas tanpa aturan macapat
Cangkriman|Teka-teki basa Jawa|Untaian kata yang harus ditebak jawabannya
Parikan|Pantun Jawa nganggo purwaka lan isi|Ada sampiran dan isi yang berima
Macapat|Terikat guru gatra, guru wilangan, guru lagu|Pocung, Gambuh, lan Kinanthi
Pacelathon|Percakapan antartokoh|Rembugan wong loro utawa luwih
Cerkak|Cerita cekak|Cerpen dalam bahasa Jawa
Dongèng|Cerita khayal turun-temurun|Kisah rekaan yang diceritakan orang tua
Layang|Surat untuk dikirim ke orang lain|Tulisan berisi pesan dan alamat tujuan`)


// Two short speaking situations using the same activity with different subjects.
function tataBasa(){
 const actions=[
  ['makan','nedha','dhahar'],['tidur','tilem','saré'],['pulang','wangsul','kondur'],
  ['pergi','kesah','tindak'],['melihat','ningali','mirsani'],['membeli','tumbas','mundhut'],
  ['mempunyai','gadhah','kagungan'],['membawa','mbeta','ngasta']
 ];
 const items=[];
 for(const [a,b] of chooseSet(actions,2)){
   for(const order of [0,1]){
     const id='jawa/dialog/'+a[0]+'/'+b[0]+'/'+order;
     const who=['Kula','Simbah'],subjects=order?who.slice().reverse():who;
     const prompt=indexedLines([a,b].map((t,i)=>subjects[i]+' … ('+t[0]+')'));
     const correct=[a[1+order],b[2-order]],wrong=[a[2-order],b[1+order]];
     const opts=[correct,wrong,[correct[0],wrong[1]],[wrong[0],correct[1]]].map(p=>p.join(' • '));
     items.push({id,topic:'Aku lan Simbah',chapter:2,kind:'dialog',cues:subjects,make:()=>
       prepared('jawa','Aku lan Simbah',prompt,'Lengkapi dua kalimat krama. Kata apa yang sesuai untuk nomor 1 dan 2?',
       opts,'Kula berarti saya. Kita memakai krama inggil untuk menghormati Simbah.',
       [subjects[0]+' '+correct[0]+'.',subjects[1]+' '+correct[1]+'.','Gunakan kata penghormatan untuk Simbah, bukan untuk diri sendiri.'])})
   }
 }
 return items
}
function pepakPack(g){
 const result=aksaraPack(g).concat(tataBasa()),all=themedSets('jawa',g);
 const shortTopics=new Set(themes.jawa.filter(t=>t.terms.every(v=>v.length<=20)).map(t=>t.title));
 for(let chapter=2;chapter<pepakChapters.length;chapter++){
   const n=pepakChapters[chapter][3]-result.filter(a=>a.chapter===chapter).length;
   const quota=[[1,60,20,14,6],[1,41,20,21,18],[1,26,16,28,30]][g-4];
   const kinds=Object.keys(all);
   let room=n,base=n;
   // Keep every fact card at all grades, then draw distinct combinations by complexity.
   const bins=kinds.map(kind=>shuffle(all[kind].filter(a=>pepakTopic.get(a.topic)===chapter&&
     (!['sequence','pair'].includes(kind)||shortTopics.has(a.topic))),indexRandom(keyHash('jawa'+chapter+kind))));
   const take=(j,limit)=>{
     const pool=bins[j],count=Math.min(limit,pool.length,room);
     for(let i=0;i<count;i++)result.push({...pool.pop(),chapter});
     room-=count
   };
   for(const [j,pool] of bins.entries()){
     const start=Math.floor(pool.length*(g-4)/3);
     pool.push(...pool.splice(0,start));
     if(j===0){take(0,room);base=room}
     else take(j,Math.floor(base*quota[j]/100))
   }
   for(const j of [1,3,4,2])take(j,room);
   if(room)throw Error('Isi Pepak belum lengkap '+chapter+': '+room)
 }
 if(result.length!==classSize||new Set(result.map(a=>a.id)).size!==classSize)throw Error('Isi Pepak ganda');
 return result
}
