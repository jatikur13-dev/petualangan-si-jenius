// Kartu pembahasan hanya hidup selama ronde ini.
function explainMath(o){
 const [x,y,z,w,j]=o.values,answer=o.correct;
 const lines=(...s)=>s;
 switch(o.type){
  case 'place':{
    const d=Math.floor(x/y)%10;
    return lines('Lihat angka '+d+' yang oranye. Di kanannya ada '+Math.log10(y)+' angka.','Angka '+d+' itu berarti '+d+' kelompok berisi '+num(y)+'. Jadi nilainya '+answer+'.')
  }
  case 'add':case 'sub':{
    const plus=o.type==='add',u=Math.floor(y/10)*10,rest=y-u,op=plus?'tambah':'kurangi',temp=plus?x+u:x-u;
    return rest?lines('Pecah '+y+' jadi '+u+' dan '+rest+'.','Dari '+x+', '+op+' dulu '+u+'. Hasilnya '+temp+'.','Sekarang '+op+' lagi '+rest+'. Kita dapat '+answer+'.'):lines(plus?'Kamu mendapat stiker lagi. Jadi jumlahnya bertambah.':'Ada buku yang dipinjam. Jadi bukunya berkurang.',x+(plus?' + ':' − ')+y+' = '+answer+'.')
  }
  case 'array':return lines('Lihat satu baris. Ada '+y+' kelereng.','Ada '+x+' baris yang isinya sama. Hitung '+x+' × '+y+' = '+answer+'.');
  case 'split':return lines('Bayangkan tiap baris itu satu kantong.','Bagikan '+x*y+' kelereng ke '+x+' kantong sama rata. Tiap kantong dapat '+answer+'.');
  case 'pattern':return lines('Dari '+x+' ke '+y+', kita '+(x>y?'mundur ':'maju ')+Math.abs(y-x)+' langkah.','Lakukan lagi dari '+w+'. Kita sampai di '+answer+'.');
  case 'shaded':return lines('Hitung semua potongan pita. Ada '+y+'. Ini angka bawah.','Ada '+(z?x:y-x)+' potongan '+(z?'biru':'kuning')+'. Ini angka atas. Jadi kita tulis '+answer+'.');
  case 'length':case 'mass':{
    const m=o.type==='mass',u=m?'g':'cm',b=m?'kg':'m',k=m?1000:100;
    return lines('Satu '+(m?'kilogram':'meter')+' sama dengan '+num(k)+' '+u+'. Jadi '+x+' '+b+' itu '+num(k*x)+' '+u+'.','Masih ada '+y+' '+u+' lagi. Kalau digabung, semuanya '+answer+'.')
  }
  case 'grid':return lines('Coba hitung kotak di baris pertama. Ada '+x+'.','Ada '+y+' baris seperti itu. Jadi ada '+y+' × '+x+' = '+answer+' kotak.');
  case 'money':return lines('Satu '+o.visual.math.item+' harganya '+rupiah(y)+'. '+(x===1?'Kamu beli satu.':'Kalau beli '+x+', harganya '+rupiah(x*y)+'.'),'Kamu bayar '+rupiah(z)+'. Uang yang kembali adalah sisanya.','Jadi '+rupiah(z)+' − '+rupiah(x*y)+' = '+answer+'.');
  case 'graph':{
    if(x===4)return lines('Cari batang Senin dan Rabu. Senin ada '+y+' buku. Rabu ada '+w+' buku.','Gabungkan, ya. '+y+' + '+w+' = '+answer+'.');
    if(x===5)return lines('Senin dan Selasa ada '+y+' + '+z+' = '+(y+z)+' buku.','Rabu dan Kamis ada '+w+' + '+j+' = '+(w+j)+' buku.','Kurangi jumlah yang besar dengan yang kecil. Bedanya '+answer+'.');
    return lines('Kumpulkan semua buku selama 4 hari. Ada '+y+' + '+z+' + '+w+' + '+j+' = '+(y+z+w+j)+' buku.','Sekarang bagi rata untuk 4 hari. Tiap hari dapat '+answer+'.')
  }
  case 'multiply':{
    const d=x-x%10;
    return x===d?lines('Tiap dus punya '+x+' jeruk. Ada '+y+' dus.','Hitung '+(x/10)+' × '+y+' = '+x*y/10+'. Karena tadi kita menghitung puluhan, hasilnya '+answer+' jeruk.'):lines('Pisahkan isi satu dus jadi '+d+' dan '+x%10+' jeruk.','Untuk '+y+' dus, kita dapat '+num(d*y)+' jeruk dan '+num(x%10*y)+' jeruk lagi.','Gabungkan keduanya. Ada '+answer+' jeruk.')
  }
  case 'divide':return lines('Bayangkan ada '+y+' kebun. Semuanya harus dapat jumlah bibit yang sama.','Bagikan '+num(x*y)+' bibit. Tiap kebun dapat '+x+' bibit.','Yuk, cek! '+y+' × '+x+' = '+num(y*x)+'. Pas, tidak ada sisa.');
  case 'addFraction':{
   const m=x*w/y;
   return lines('Potongan biru lebih besar. Bagi tiap potongan biru jadi '+w/y+' bagian sama kecil.','Sekarang ada '+m+' bagian biru dan '+z+' bagian ungu. Jadi ada '+(m+z)+' dari '+w+' bagian.',(m+z)+'/'+w===answer?'Itu artinya '+answer+'.':(m+z)+'/'+w+' sama dengan '+answer+' jika disederhanakan.')
  }
  case 'perimeter':return lines('Bayangkan kamu jalan mengelilingi taman. Ada dua sisi '+x+' m dan dua sisi '+y+' m.','Jumlahkan semuanya. '+x+' + '+y+' + '+x+' + '+y+' = '+answer+'.');
  case 'lcm':{
    const a=x*y/gcdInt(x,y);
    return lines('Bel satu berbunyi tiap '+x+' menit. Bel dua tiap '+y+' menit.','Cari waktu pertama yang cocok untuk keduanya. '+x+' × '+a/x+' dan '+y+' × '+a/y+' sama-sama '+a+'.','Jadi, dua bel berbunyi bersama lagi setelah '+answer+'.')
  }
  case 'gcd':{
   const d=gcdInt(x,y);
   return lines('Setiap paket harus sama isinya. Semua buah harus habis dibagi.','Angka paling besar yang bisa membagi '+x+' dan '+y+' tanpa sisa adalah '+d+'.','Kita buat '+answer+'. Masing-masing berisi '+x/d+' apel dan '+y/d+' pir.')
  }
  case 'time':return lines('Kita mulai pukul '+hourText(x)+'. Satu langkah jarum panjang ke angka berikutnya berarti 5 menit.','Maju '+y/5+' langkah untuk '+y+' menit. Sekarang pukul '+answer+'.');
  case 'percent':return lines('Cari 5% dulu. Itu sama dengan satu dari 20 bagian.','Bagi '+x+' bibit menjadi 20 bagian. Tiap bagian berisi '+x/20+' bibit.','Kita perlu '+y/5+' bagian untuk '+y+'%. Jadi ada '+y/5+' × '+x/20+' = '+answer+'.');
  case 'ratio':return lines('Ada '+x+' kotak biru berisi '+x*z+' kelereng. Tiap kotak berisi '+x*z+' ÷ '+x+' = '+z+' kelereng.','Ada '+y+' kotak kuning. Isinya sama banyak per kotak. Jadi ada '+y+' × '+z+' = '+answer+' kelereng kuning.');
  case 'box':return lines('Bayangkan kita mengisi kotak dengan kubus kecil berukuran 1 cm di tiap sisi.','Di dasar kotak muat '+x+' × '+z+' = '+x*z+' kubus.','Tumpuk sampai '+y+' lapis. Jadi volumenya '+x*z+' × '+y+' = '+answer+'.');
  case 'triangle':return lines('Bayangkan dua bendera yang sama disatukan menjadi persegi panjang.','Luas keduanya '+x+' × '+y+' = '+x*y+' cm².','Kita hanya perlu satu bendera. Bagi dua, hasilnya '+answer+'.');
  case 'distance':return lines('Di peta, 1 cm berarti '+num(x*100000)+' cm di jalan. Itu sama dengan '+x+' km.','Ada '+y+' cm di peta. Jadi jaraknya '+y+' × '+x+' = '+answer+'.');
  case 'share':return lines('Bagi '+z+' roti jadi '+y+' kelompok sama banyak. Tiap kelompok berisi '+z/y+' roti.','Bagikan '+x+' kelompok. Jumlahnya '+x+' × '+z/y+' = '+answer+'.');
  case 'decimal':return lines('Bayangkan 1 liter bisa mengisi 10 gelas kecil.','Botol pertama mengisi '+x+' gelas. Botol kedua mengisi '+y+' gelas.','Semuanya '+(x+y)+' gelas. Bagi 10, jadi '+answer+'.');
  case 'unknown':return lines('Sisihkan '+y+' pensil yang di luar kotak. Tersisa '+z+' − '+y+' = '+(z-y)+' pensil.','Bagikan ke '+x+' kotak sama rata. Tiap kotak berisi '+answer+' pensil.');
  case 'discount':return lines('Diskon itu potongan harga. Kita cari dulu '+y+'% dari '+rupiah(x)+'.','Hitung '+rupiah(x)+' ÷ 100 × '+y+' = '+rupiah(x*y/100)+'.','Kurangi harga tas dengan potongan tadi. Kamu cukup bayar '+answer+'.');
 }
 throw new Error('Belum ada pembahasan untuk '+o.type)
}
const geographyWords={
 'Selat Sunda':'Lihat celah laut di antara Sumatra dan Jawa. Kapal dari Lampung ke Banten lewat sini. Namanya Selat Sunda.',
 'Selat Makassar':'Cari Kalimantan dan Sulawesi di peta. Laut yang ada di antara keduanya bernama Selat Makassar.',
 'Selat Bali':'Banyuwangi ada di Jawa. Gilimanuk ada di Bali. Kapal yang menghubungkan dua tempat ini melewati Selat Bali.',
 'Laut Jawa':'Cari Pulau Jawa. Geser jarimu ke atas sampai hampir menyentuh Kalimantan. Di tengahnya ada Laut Jawa.',
 'Samudra Hindia':'Cari Jawa di peta. Di bawah Jawa ada laut yang luas sekali. Namanya Samudra Hindia.',
 'Asia dan Australia':'Bayangkan Indonesia ada di tengah. Di utara ada Benua Asia. Di selatan ada Benua Australia.',
 'Hindia dan Pasifik':'Di sebelah kiri bawah Indonesia ada Samudra Hindia. Di sebelah kanan atas ada Samudra Pasifik.',
 'Papua Nugini':'Satu pulau bisa dimiliki dua negara. Di Pulau Papua, Indonesia ada di barat dan Papua Nugini di timur.',
 'Malaysia':'Di bagian utara Pulau Kalimantan ada wilayah Malaysia. Kalau lewat perbatasan darat, kita bisa sampai ke sana tanpa naik kapal.',
 'Timor Leste':'Kota Kupang ada di bagian Indonesia di Pulau Timor. Di pulau yang sama ada negara Timor Leste.',
 'Khatulistiwa':'Bayangkan ada sabuk melingkari tengah Bumi. Sabuk khayalan itu disebut khatulistiwa. Garis ini melewati Pontianak.',
 'Tropis':'Indonesia dekat dengan garis tengah Bumi. Kita mendapat banyak sinar matahari sepanjang tahun. Iklim seperti ini disebut tropis.',
 'Hujan dan kemarau':'Saat musim hujan, hujan sering turun. Saat kemarau, hujan lebih jarang turun. Itulah dua musim utama di Indonesia.',
 'Hulu':'Coba ikuti aliran sungai dari awal. Tempat air mulai mengalir disebut hulu.',
 'Muara':'Ikuti air sungai sampai bertemu laut. Tempat bertemunya disebut muara.',
 'Delta':'Air sungai membawa pasir dan lumpur. Saat air melambat di muara, pasir dan lumpur menumpuk. Daratan baru ini disebut delta.',
 'Tanjung':'Bayangkan ada jari dari daratan yang menjulur ke laut. Bagian darat yang menonjol itu disebut tanjung.',
 'Lembah':'Bayangkan dua bukit berdampingan. Tempat rendah di antara kedua bukit itu disebut lembah.',
 'Menahan abrasi':'Akar bakau yang rapat menahan ombak. Pasir pantai jadi tidak mudah terbawa air. Pantai yang terkikis ombak disebut mengalami abrasi.',
 'Dataran tinggi yang sejuk':'Tanaman teh suka udara sejuk. Itu sebabnya banyak kebun teh ada di daerah tinggi seperti Puncak.',
 'Petani garam':'Air laut dijemur di tempat dangkal. Airnya menguap, tetapi garamnya tertinggal. Petani garam mengumpulkannya.',
 'Tempat berlindung':'Bayangkan kamu ikan kecil. Saat ikan besar datang, kamu bisa bersembunyi di celah karang.',
 'Menjelaskan arti simbol':'Legenda itu seperti kamus kecil di peta. Misalnya, kita bisa tahu gambar pesawat kecil berarti ada bandara.',
 'Perbandingan jarak':'Peta itu kecil, tetapi dunia sangat luas. Skala memberi tahu kita berapa jauh jarak asli untuk tiap 1 cm di peta.',
 'Kiri':'Hadapkan badanmu ke utara. Tangan kirimu menunjuk barat dan tangan kananmu menunjuk timur.',
 'Timur':'Pagi hari, Matahari terlihat muncul dari arah timur. Sore hari, Matahari terlihat tenggelam di barat.',
 'Musi':'Di Palembang, Jembatan Ampera menghubungkan dua sisi sungai. Sungai yang mengalir di bawahnya bernama Musi.',
 'Madura':'Coba ucapkan Suramadu. Bagian awalnya dari Surabaya, bagian akhirnya dari Madura. Jembatan itu menghubungkan keduanya.',
 'Kalimantan':'Orangutan tinggal di hutan. Selain di Sumatra, mereka juga hidup di hutan Kalimantan.',
 'Terdiri atas banyak pulau':'Lihat peta. Ada Jawa, Sumatra, Sulawesi, dan banyak pulau kecil. Karena punya banyak pulau, Indonesia disebut negara kepulauan.'
};
const photoWords={
 'Kepulauan':'Lihat daratan kecil di foto. Tiap daratan dikelilingi air. Banyak pulau yang berdekatan disebut kepulauan.',
 'Teluk':'Lihat air laut yang masuk ke sela dua bukit. Bagian laut yang masuk ke daratan seperti ini disebut teluk.',
 'Kawah':'Lihat lubang besar di puncak gunung. Lubang tempat gas keluar ini disebut kawah.',
 'Gunung api':'Bromo punya kawah. Dari sana bisa keluar gas dan abu. Bromo adalah gunung api.',
 'Kenampakan buatan':'Orang menyusun batu satu per satu sampai menjadi candi. Karena dibuat oleh manusia, candi termasuk kenampakan buatan.',
 'Simbol':'Kita tidak bisa meletakkan tugu asli di atas peta. Kita pakai gambar kecil sebagai gantinya. Gambar itu disebut simbol.',
 'Airnya mengisi cekungan':'Bayangkan mangkuk besar di daratan. Air yang terkumpul di tempat seperti itu bisa membentuk danau. Air sungai mengalir di jalur yang panjang.',
 'Lebih sejuk':'Saat naik ke tempat tinggi, udara biasanya terasa lebih dingin. Bedugul lebih tinggi daripada pantai. Jadi udaranya terasa lebih sejuk.',
 'Melindungi habitatnya':'Komodo butuh tempat untuk makan, berlindung, dan punya anak. Tempat hidup itu disebut habitat. Taman nasional membantu menjaganya.',
 'Letusan gunung api':'Dulu, gunung api besar meletus. Tanahnya membentuk cekungan seperti mangkuk. Air mengisinya dan terbentuklah Danau Toba.',
 'Terasering':'Lihat sawah yang mirip anak tangga. Petani membuat petak datar di lereng agar lebih mudah ditanami. Cara ini disebut terasering.',
 'Mengurangi erosi':'Air hujan yang mengalir cepat bisa membawa tanah. Undakan membuat air mengalir lebih pelan. Tanah jadi tidak mudah terkikis.',
 'Subak':'Tanaman padi perlu air. Di Bali, para petani bekerja sama membagi air ke sawah. Kelompok petani ini disebut subak.',
 'Padi':'Dari tanaman padi, kita mendapat beras. Kalau dimasak, beras menjadi nasi yang kita makan.',
 'Jayapura':'Misool ada di Raja Ampat. Di sana jamnya sama dengan di Jayapura. Daerah ini memakai Waktu Indonesia Timur.',
 'Air laut':'Bagian biru di antara pulau-pulau itu adalah laut. Kalau mau pindah pulau, kita bisa menyeberang dengan perahu.'
};
const photoTips={
 raja:'Pulau-pulau kecil di foto itu ada di Piaynemo. Piaynemo bagian dari Raja Ampat, di Papua Barat Daya.',
 padar:'Pulau Padar dan Pulau Komodo bertetangga. Keduanya ada di Taman Nasional Komodo, di Nusa Tenggara Timur.',
 misool:'Misool adalah satu dari banyak pulau di Raja Ampat. Bayangkan Misool sebagai satu anggota keluarga besar Raja Ampat.',
 bromo:'Gunung di tengah hamparan pasir itu bernama Bromo. Kalau mau melihatnya, kita bisa pergi ke Jawa Timur.',
 boro:'Bangunan batu dengan banyak stupa ini bernama Borobudur. Letaknya di Magelang, Jawa Tengah, di Pulau Jawa.',
 monas:'Lihat ujung tugu yang mirip api emas. Itu Monumen Nasional atau Monas. Letaknya di Jakarta, di Pulau Jawa.',
 bali:'Pura ini bernama Ulun Danu Beratan. Di sampingnya ada Danau Beratan. Keduanya ada di Pulau Bali.',
 komodo:'Hewan besar ini bernama komodo. Komodo hidup liar di Pulau Rinca dan Pulau Komodo. Keduanya ada di Nusa Tenggara Timur.',
 toba:'Danau besar di Sumatera Utara ini bernama Toba. Di tengah airnya ada sebuah pulau bernama Samosir.'
};
function explainGeo(o){
 const v=o.visual,c=o.correct,split=s=>s.replace(/\. (?=[A-Z])/g,'.|').split('|');
 if(o.type==='nature')return split(geographyWords[c]||o.reason);
 if(o.type==='photo')return split(photoWords[c]||photoTips[v.photo]||o.reason);
 if(v.trio||v.route){
  const d=v.trio?o.subject:c.toLowerCase(),s=({utara:'atas',selatan:'bawah',barat:'kiri',timur:'kanan'})[d];
  return v.trio?['Lihat ujung keempat pin. Arah '+d+' ada di sebelah '+s+'.','Pin '+('ABCD'[o.opts.indexOf(c)])+' paling '+s+'. Pin itu menunjukkan '+c+'.']:['Mulai di pin biru, yaitu '+v.route[0].name+'. Ikuti garis ke pin merah.','Kita lebih banyak bergerak ke '+s+'. Di peta ini, itu arah '+d+'.']
 }
 if(v.hour){
   const diff=v.b.z-v.a.z;
   return ['Jam di '+v.b.name+' lebih '+(diff>0?'maju':'lambat')+' '+Math.abs(diff)+' jam dari '+v.a.name+'.','Mulai dari pukul '+clock(v.hour)+'. '+(diff>0?'Majukan':'Mundurkan')+' jarum pendek '+Math.abs(diff)+' langkah. Sekarang pukul '+c+'.']
 }
 if(v.cm)return ['Setiap kotak di gambar mewakili '+v.step+' km. Ada '+v.cm+' kotak.','Tambah '+v.step+' sebanyak '+v.cm+' kali. Jadi jaraknya '+c+'.'];
 const a=v.pin||cities[Number(o.subject.replace('prov',''))];
 if(!a)return [o.reason];
 if(o.type==='zones'){const b=cities.find(x=>x.name===c);return ['Bayangkan di '+a.name+' sekarang pukul 10.00.','Pada saat yang sama, jam di '+c+' menunjukkan pukul '+clock(10+b.z-a.z)+'. '+a.name+' memakai '+zones[a.z]+', dan '+c+' memakai '+zones[b.z]+'.']}
 if(o.type==='zone')return [a.name+' dan '+c+' memakai Waktu Indonesia '+['Barat','Tengah','Timur'][a.z]+' ('+zones[a.z]+').','Kalau di '+a.name+' pukul 09.00, jam di '+c+' juga menunjukkan pukul 09.00.'];
 if(o.type==='place')return [a.site+' ada di '+a.prov+'.','Kalau kamu ke '+a.other+', kamu masih di provinsi yang sama.'];
 if(o.type==='island'||o.type==='pin')return ['Cari ujung pin merah. Di situ letak '+a.name+'.','Tempat ini ada di Pulau '+a.island+', di wilayah '+a.prov+'.'];
 if(o.title==='Kenali daerah')return [a.other+' ada di '+a.prov+'.','Ingat pasangan ini, ya. '+a.other+' dan '+a.name+' ada di provinsi yang sama.'];
 return ['Ibu kota adalah tempat pemerintah provinsi bekerja.','Di '+a.prov+', tempat itu ada di '+a.name+'. Lihat letaknya di ujung pin merah.']
}
function reviewCard(o,i){
 const caption=o.hit?'Benar':o.timedOut?'Waktu habis':o.chosen<0?'Belum dijawab':'Salah';
 const choice=o.timedOut?'Waktu habis':o.chosen<0?'Belum dijawab':'ABCD'[o.chosen]+'. '+o.opts[o.chosen];
 const explain=o.explanation||(o.grade?explainMath(o):explainGeo(o));
 const extra='<details><summary>'+(o.course==='math'?'Cek hitungannya':'Baca lagi')+'</summary><p>'+o.reason+'</p></details>';
 const good='ABCD'[o.opts.indexOf(o.correct)]+'. '+o.correct;
 const picture=media(o).replaceAll('id="coast"','id="coast'+i+'"').replaceAll('href="#coast"','href="#coast'+i+'"').replaceAll('waterlines','waterlines'+i);
 return '<article class="review-card"><div class="review-head"><span>Soal '+(i+1)+' • '+o.title+(o.boss?' • Boss':o.retry?' • Ulang':'')+'</span><span class="'+(o.hit?'correct-tag':'wrong-tag')+'">'+icon(o.hit?'ok':o.chosen<0?'time':'close')+caption+'</span></div><h3>'+o.q+'</h3><div class="review-cols"><div class="media mini">'+picture+'</div><div class="detail">'+(o.hit?'':'<p class="mistake"><strong>Pilihanmu</strong> '+choice+'</p>')+'<p class="truth"><strong>Jawaban benar</strong> '+good+'</p><div class="why"><b>'+icon('hint')+(o.course==='math'?'Yuk, hitung pelan-pelan!':'Yuk, kita ingat!')+'</b>'+explain.map(t=>'<p>'+t+'</p>').join('')+extra+'</div></div></div></article>'
}
