// Quantities are derived from the data printed on the card. Numeric alternatives
// share a unit and are near the correct answer, including likely intermediate steps.
function mathSet(g,series){
 for(let t=0;t<10;t++)series('dasar'+t,'matematika'+t,100,i=>({...makeMath(g,t,i),course:'math'}));
 const ask=(...v)=>numeral('math',...v);
 series('hitung','Operasi bilangan',800,i=>{
  const a=17+i%40,b=3+Math.floor(i/40),c=5+i%11;
  const [s,v]=g===4?[a+' × '+b,a*b]:g===5?[a+' × '+b+' + '+c,a*b+c]:['('+a+' + '+c+') × '+b,a*b+c*b];
  return ask('Operasi bilangan',s,'Berapa hasilnya?',v,'','Kerjakan kurung dahulu. Perkalian didahulukan dari penjumlahan.',s+' = '+v+'.',1,num,[v-b,v+b])
 });
 series('kemasan','Bagi rata',800,i=>{
  const n=4+i%20,q=7+Math.floor(i/20),more=1+i%(n-1),m=2+i%4;
  const [s,a,v,why]=g===4?[n*q+' stiker dibagi rata ke '+n+' anak.','Berapa stiker tiap anak?',q,n*q+' ÷ '+n+' = '+q]:
  g===5?[n*q+more+' stiker, '+more+' rusak. Sisanya untuk '+n+' anak.','Jika dibagi rata, berapa untuk tiap anak?',q,'Sisa '+n*q+' stiker. Bagi '+n+' menjadi '+q]:
  [n+' kotak berisi '+q+' stiker per kotak. Tiap stiker dipotong menjadi '+m+' bagian.','Berapa jumlah potongannya?',n*q*m,n+' × '+q+' × '+m+' = '+n*q*m];
  return ask('Bagi rata',s,a,v,'','Cari dulu jumlah benda yang bisa dipakai.',why+'.')
 });
 series('ukuran','Bangun datar dan ruang',800,i=>{
  const a=5+i%20,b=6+Math.floor(i/20),c=2+i%8;
  const dims=g===4?'Persegi panjang '+a+' cm × '+b+' cm':g===5?'Segitiga beralas '+(2*a)+' cm, tinggi '+b+' cm':'Balok '+a+' cm × '+b+' cm × '+c+' cm';
  const [what,val,unit,why]=g===4?['keliling',2*(a+b),' cm','2 × ('+a+' + '+b+')']:g===5?['luas',a*b,' cm²','½ × '+(2*a)+' × '+b]:['volume',a*b*c,' cm³',a+' × '+b+' × '+c];
  return ask('Mengukur bangun',dims,'Berapa '+what+'nya?',val,unit,['Jumlahkan semua sisi.','Kalikan alas dengan tinggi lalu bagi dua.','Kalikan ketiga ukuran balok.'][g-4],why+' = '+val+unit+'.',g===4?2:a)
 });
 series('bagian','Pecahan dan perbandingan',800,i=>{
  const b=3+i%16,n=3+Math.floor(i/16),a=1+i%(b-1);
  const [s,v,why]=g===4?['Ada '+(b*n)+' kelereng. Sebanyak 1/'+b+' berwarna biru.',n,(b*n)+' ÷ '+b]:
    g===5?['Ada '+(b*n)+' kelereng. Sebanyak '+a+'/'+b+' berwarna biru.',n*a,(b*n)+' ÷ '+b+' × '+a]:
    ['Biru : merah = '+a+' : '+b+'. Ada '+(n*b)+' kelereng merah.',n*a,'Nilai 1 bagian = '+(n*b)+' ÷ '+b+' = '+n+'. Biru = '+n+' × '+a];
  return ask('Bagian dari jumlah',s,'Berapa kelereng biru?',v,'','Temukan nilai satu bagian dulu.',why+' = '+v+'.')
 });
 series('langkah','Pola bilangan',800,i=>{
  const a=3+i%40,d=2+Math.floor(i/40),steps=g===4?[d,d,d,d]:g===5?[d,2*d,d,2*d,d,2*d]:[d,d+1,d+2,d+3,d+4];
  const arr=[a];for(const n of steps)arr.push(arr.at(-1)+n);
  const target=arr.pop(),last=arr.at(-1),why=g===4?'Selalu tambah '+d:g===5?'Bergantian tambah '+d+' dan '+(d*2):'Bilangan yang ditambahkan naik satu setiap langkah';
  return ask('Pola bilangan',arr.join('  ·  ')+'  ·  ?','Bilangan berikutnya berapa?',target,'', 'Bandingkan selisih dua angka bersebelahan.',why+'. Jadi '+last+' + '+steps.at(-1)+' = '+target+'.')
 })
}
function dailySet(g,series){
 series('belanja','Belanja',1500,i=>{
  if(i<300){
    const qty=2+i%6,price=500+Math.floor(i/6)*100+5000*(g-4);
    const pay=Math.ceil((qty*price+1500)/5000)*5000,item=['pensil','spidol','krayon'][i%3];
    const q=numeral('math','Belanja','','Kamu membeli '+qty+' '+item+'. Berapa uang kembaliannya?',pay-qty*price,'',
       'Kalikan harga tiap barang dengan banyaknya barang.',qty+' × '+rupiah(price)+' = '+rupiah(qty*price)+'. Kurangi '+rupiah(pay)+' dengan total itu.',100,rupiah);
    return {...q,type:'daily',lifeKind:0,visual:{math:{kind:'money',price,qty,pay,item}}}
  }
  const qty=2+i%15,price=500+Math.floor(i/15)*100,cut=g===4?0:g===5?100+i%5*100:Math.floor(price*qty/10);
  const bill=price*qty-cut,pay=Math.ceil((bill+1000+100*(i%21))/5000)*5000;
  const prompt=qty+' pensil × '+rupiah(price)+(cut?' • Diskon '+(g===6?'10%':rupiah(cut)):'')+' • Bayar '+rupiah(pay);
  return numeral('math','Belanja',prompt,'Berapa uang kembaliannya?',pay-bill,'','Cari total belanja, lalu kurangi jika ada diskon.',
    'Total '+rupiah(price*qty)+(cut?' dikurangi '+rupiah(cut):'')+' jadi '+rupiah(bill)+'. Kembalian = '+rupiah(pay)+' − '+rupiah(bill)+'.',g===6?10:100,rupiah)
 });
 series('waktu','Jam perjalanan',1500,i=>{
  if(i<96)return mathLife(1,i,g-4);
  const m=360+(i%75)*8,d=10+Math.floor(i/75)*5,wait=g===4?0:g===5?15:20;
  const end=m+d+wait,v=g===6?m:end;
  const prompt=(g===6?'Tiba '+hourText(end):'Berangkat '+hourText(m))+' • Lama perjalanan '+d+' menit'+(wait?' ditambah istirahat '+wait+' menit':'');
  return numeral('math','Jam perjalanan',prompt,g===6?'Pukul berapa berangkat?':'Pukul berapa tiba?',v,'','Ingat, satu jam sama dengan 60 menit.',
    'Total '+(d+wait)+' menit. '+hourText(m)+' ditambah '+(d+wait)+' menit menjadi '+hourText(end)+'.',5,hourText)
 });
 series('ukur','Memotong pita',1000,i=>{
  if(i<(g===4?7:28))return mathLife(2,g===4?4*i:i,g-4);
  const a=2+i%20,b=5+Math.floor(i/20),n=g===4?1:g===5?2:3;
  const v=a*100-n*b;
  return numeral('math','Memotong pita','Pita '+a+' m. Dipakai '+n+' potong, tiap potong '+b+' cm.','Berapa panjang pita yang tersisa?',v,' cm','Ubah meter menjadi sentimeter, lalu kurangi panjang yang dipakai.',
   a+' m = '+(a*100)+' cm. Terpakai '+n+' × '+b+' = '+n*b+' cm. Sisa '+(a*100)+' − '+(n*b)+' = '+v+' cm.',1)
 });
 series('tabung','Menabung',1000,i=>{
  const days=2+i%20,r=500+Math.floor(i/20)*100,first=1000+(i%8)*500;
  const total=first+days*r;
  const message=g===4?'Menabung '+rupiah(r)+' sehari selama '+days+' hari.':g===5?'Awal '+rupiah(first)+'. Menabung '+rupiah(r)+' tiap hari selama '+days+' hari.':'Awal '+rupiah(first)+', akhir '+rupiah(total)+'. Menabung sama banyak selama '+days+' hari.';
  const v=g===4?days*r:g===5?total:r;
  return numeral('math','Menabung',message,g===6?'Berapa yang ditabung per hari?':'Berapa uang yang terkumpul?',v,'','Hitung perubahan tabungan selama semua hari.',
   (g===4?'':rupiah(first)+' + ')+days+' × '+rupiah(r)+' = '+rupiah(g===4?days*r:total)+'.',100,rupiah)
 })
}
// No overlapping pins. One puzzle per actual four-city set, not per shuffle of letters.
let mapGroups;
function mapSets(){
 if(mapGroups)return mapGroups;
 const groups=[];
 for(let a=0;a<cities.length;a++)for(let b=a+1;b<cities.length;b++){
   const x=cities[a],y=cities[b];if(dist(x,y)<=5.6)continue;
   for(let c=b+1;c<cities.length;c++){
     const z=cities[c];if(dist(x,z)<=5.6||dist(y,z)<=5.6)continue;
     for(let d=c+1;d<cities.length;d++){
       const w=cities[d];if([x,y,z].every(t=>dist(w,t)>5.6))groups.push([x,y,z,w])
     }
   }
 }
 if(groups.length<5000)throw Error('Pin peta '+groups.length);
 mapGroups=shuffle(groups,indexRandom(23177));return mapGroups
}
function mapQuiz(g,i){
 const places=mapSets()[i];
 let t=places[keyHash('target'+i)%4];
 let text,why,title='Peta interaktif';
 if(i%2===0){
   const east=i%4===0,axis=east?'timur':'barat';
   const list=places.slice().sort((a,b)=>east?b.x-a.x:a.x-b.x);
   if(Math.abs(list[0].x-list[1].x)>1.4){
     t=list[0];text='Pin mana yang paling '+axis+'?';
     why=t.name+' paling '+(east?'kanan':'kiri')+' di antara empat pin.'
   }
 }
 const target=g===4?t.name:g===5?t.prov:t.site;
 if(!text)text=g===4?'Cari pin untuk '+target+'.':g===5?'Pilih pin kota di provinsi '+target+'.':'Pin provinsi mana yang memiliki '+target+'?';
 const q=qa(title,[text],[t.name,...places.filter(p=>p!==t).map(p=>p.name)],why?['Utara ada di atas.','Barat di kiri, timur di kanan.']:['Cari wilayah '+t.island+'.',t.note],
   [why||t.site+' ada di '+t.prov+'.',t.name+' berada di '+t.prov+', wilayah '+t.island+'.'],{trio:places});
 return {...q,course:'geo',type:'mapgame',target:t,skill:'Mencari lokasi',explanation:q.explain}
}
function mapSet(g,series){mapSets();series('pin','Peta interaktif',5000,i=>mapQuiz(g,i))}
function geographySet(g,series){
 const old=bank.filter(b=>['prov','place','island','pin','photo','direction','nature'].includes(b.type));
 const base=old.filter(b=>!['photo','nature','direction'].includes(b.type));
 const photos=old.filter(b=>b.type==='photo');
 const route=old.filter(b=>b.type==='direction');
 for(const [tag,rows] of [['daerah',base],['foto',photos],['rute',route]]){
   series(tag,tag,rows.length,i=>{
    const r=rows[i],o=r.make();
    if(tag==='rute')o.opts=shuffle(compass.map(sentence));
    return {...o,course:'geo',type:r.type,subject:r.subject,skill:o.title}
   })
 }
 const pairs=chooseSet(cities,2);
 const zonesApart=cities.flatMap(a=>cities.filter(b=>b.z!==a.z).map(b=>[a,b]));
 series('wilayah','Pasangan wilayah',pairs.length,i=>{
   const [a,b]=pairs[i],x=g===4?'name':g===5?'other':'site',y=g===6?'name':'prov';
   const other=cities.filter(c=>c!==a&&c!==b),c=other[i%other.length],d=other[(i+5)%other.length];
   const why=t=>g===6?t.site+' dan '+t.name+' berada di '+t.prov+'.':t[x]+' berada di '+t.prov+'.';
   return prepared('geo','Pasangan wilayah',indexedLines([a[x],b[x]]),g===6?'Kota mana yang seprovinsi dengan tempat 1 dan 2, berurutan?':'Provinsi mana yang sesuai dengan nomor 1 dan 2?',
     [[a,b],[a,d],[c,b],[c,d]].map(v=>v.map(r=>r[y]).join(' • ')),
     'Tentukan dahulu wilayah untuk tempat pertama.',[why(a),why(b)])
 });
 series('zona','Zona waktu',1450,i=>{
   const [a,b]=zonesApart[i%zonesApart.length],h=7+Math.floor(i/zonesApart.length)*4+i%3,m=g===4?0:g===5?30:45;
   const add=g===6?45:0,v=(h+b.z-a.z)*60+m+add;
   const prompt=a.name+' • '+hourText(h*60+m)+(add?' • Acara mulai 45 menit lagi':'');
   return numeral('geo','Zona waktu',prompt,add?'Pukul berapa acara mulai menurut jam di '+b.name+'?':'Saat itu pukul berapa di '+b.name+'?',v,'',
    'Urutan waktu dari barat adalah WIB, WITA, WIT. Masing-masing berbeda satu jam.',
    a.name+' memakai '+zones[a.z]+', '+b.name+' memakai '+zones[b.z]+'. '+(b.z>a.z?'Tambah ':'Kurangi ')+Math.abs(b.z-a.z)+' jam'+(add?', lalu tambah 45 menit':'')+'.',g===4?60:30,hourText)
 });
 series('skala','Skala peta',900,i=>{
   const a=2+i%30,b=2+Math.floor(i/30),v=a*b;
   const prompt=g===4?'Jarak di peta '+a+' cm. Tiap 1 cm berarti '+b+' km.':g===5?'Jarak di peta '+a+' cm. Skala 1 : '+num(100000*b):'Jarak asli '+v+' km. Skala 1 : '+num(100000*b);
   return numeral('geo','Skala peta',prompt,g===6?'Berapa jarak pada peta?':'Berapa jarak sebenarnya?',g===6?a:v,g===6?' cm':' km',
    g===4?'Kalikan panjang di peta dan jarak tiap cm.':'100.000 cm sama dengan 1 km.',
    'Setiap cm mewakili '+b+' km. '+a+' × '+b+' = '+v+' km.',1)
 });
 const n=classSize-base.length-photos.length-route.length-pairs.length-2350;
 series('pin','Baca peta',n,i=>mapQuiz(g,i+5000))
}


// Students reason from a table of observations. Every option is a sample
// from the same trial, and the order of the correct sample varies.
function appliedSet(k,g,series){
 if(k==='ipa'){
   const trials=[
    ['Pertumbuhan','Tinggi kecambah (cm)','bertambah tinggi','Kenaikan terbesar menunjukkan pertumbuhan paling banyak.'],
    ['Penguapan','Air tersisa (mL)','kehilangan air','Air menguap ke udara. Bandingkan penurunan volumenya.'],
    ['Panas','Suhu air (°C)','naik suhunya','Cari selisih suhu akhir dan awal.'],
    ['Bayangan','Panjang bayangan (cm)','memendek','Saat sumber cahaya bergerak, panjang bayangan bisa berubah.'],
    ['Gerak','Jarak tempuh (cm)','bertambah jaraknya','Bandingkan tambahan jarak pada waktu yang sama.'],
    ['Es mencair','Massa es padat (g)','berkurang massa esnya','Es yang mencair menjadi air. Hitung es padat yang berkurang.']
   ];
   trials.forEach(([title,measure,verb,hint],t)=>series('uji'+t,title,220,i=>{
    const down=t%2,rand=indexRandom(keyHash('uji'+t+'-'+i)),sgn=down?-1:1;
    const gaps=shuffle(chooseSet([1,2,3,4,5,6,7,8,9],4)[Math.floor(i/20)*11+t],rand);
    const names=['P','Q','R','S'],start=down?23:t===0?2:15;
    const rows=names.map((name,j)=>{
      const a=g===4?start+i%20:j===0?start+i%20:start+Math.floor(rand()*14);
      const b=a+sgn*gaps[j];return {name,a,b,d:gaps[j]}
    });
    const sorted=rows.slice().sort((a,b)=>b.d-a.d),r=sorted[g===6?1:0];
    return prepared(k,title,measure+' • awal → akhir\n'+rows.map(v=>v.name+'   '+v.a+' → '+v.b).join('\n'),
      'Sampel mana yang '+verb+' '+(g===6?'terbanyak kedua':'paling banyak')+'?',
      [r.name,...names.filter(n=>n!==r.name)],hint,
      ['Selisih angka awal dan akhir untuk tiap sampel adalah '+rows.map(v=>v.name+' = '+v.d).join(', ')+'.','Dari yang terbesar, urutannya '+sorted.map(v=>v.name).join(', ')+'.'])
   }));
   series('getar','Bunyi dan getaran',240,i=>{
    const a=10+i%24,b=2+Math.floor(i/24),n=a*b;
    return numeral(k,'Bunyi dan getaran',g===6?n+' getaran dalam '+b+' detik.':a+' getaran tiap detik selama '+b+' detik.',
     g===4?'Berapa jumlah getarannya?':g===5?'Berapa getaran jika waktunya bertambah 1 detik?':'Berapa getaran tiap detik?',g===4?n:g===5?n+a:a,' getaran',
     'Bunyi berasal dari benda yang bergetar. Anggap kecepatannya tetap.',g===6?n+' ÷ '+b+' = '+a+'.':a+' × '+(g===4?b:b+1)+' = '+(g===4?n:n+a)+'.')
   })
 }
 if(k==='sejarah'){
   const events=themes.sejarah.find(t=>t.title==='Peristiwa dan tahun').examples;
   const sets=chooseSet(events,3).filter(v=>new Set(v.map(e=>e.term)).size===3);
   series('urut','Urutan peristiwa',sets.length,i=>{
     const timeline=sets[i].slice().sort((a,b)=>a.term-b.term);
     const rows=shuffle(timeline,indexRandom(keyHash('kronologi'+i)));
     const order=timeline.map(e=>rows.indexOf(e)+1);
     const opts=shuffle(['123','132','213','231','312','321'].filter(s=>s!==order.join('')));
     return prepared(k,'Urutan peristiwa',indexedLines(rows.map((e,j)=>e.cue+(g===4||g===5&&j===1?' ('+e.term+')':''))),
       'Bagaimana urutannya dari peristiwa paling awal?',[order.join(''),...opts.slice(0,3)].map(s=>s.split('').join(' – ')),
       'Cari tahun yang paling kecil dulu.',timeline.map(e=>e.term+' • '+e.cue+'.'))
   });
   const pairs=chooseSet(events,2).filter(([a,b])=>a.term!==b.term);
   series('selang','Jarak tahun',pairs.length,i=>{
    const [a,b]=pairs[i].slice().sort((a,b)=>a.term-b.term);
    return numeral(k,'Jarak tahun',indexedLines([a,b].map(e=>e.cue+(g===4||g===5&&e===a?' ('+e.term+')':''))),
      'Berapa selisih tahun kedua peristiwa ini?',b.term-a.term,' tahun','Kurangi tahun yang lebih besar dengan tahun yang lebih kecil.',
      b.cue+' terjadi pada '+b.term+', sedangkan '+a.cue+' pada '+a.term+'. '+b.term+' − '+a.term+' = '+(b.term-a.term)+'.')
   })
 }

 if(k==='umum'){
   const weekdays=['Senin','Selasa','Rabu','Kamis','Jumat','Sabtu','Minggu'];
   series('pekan','Kalender',350,i=>{
     const day=i%7,n=2+Math.floor(i/7),shift=g===4?n:g===5?-n:n+3;
     const v=(day+shift+56)%7;
     return prepared(k,'Kalender','Hari ini '+weekdays[day]+'. '+(g===6?'Lomba dimulai '+n+' hari lagi.':''),
       g===6?'Hari apa 3 hari setelah lomba dimulai?':'Hari apa '+n+' hari '+(g===4?'lagi':'yang lalu')+'?',
       [0,1,-1,2].map(d=>weekdays[(v+d+7)%7]),'Tiap tujuh hari, nama harinya kembali sama.',
       'Lewati pekan penuh. Dari '+weekdays[day]+', hitung '+(shift<0?'mundur ':'maju ')+Math.abs(shift)%7+' hari.')
   });
   series('basket','Skor bola basket',480,i=>{
     const a=1+i%12,b=1+Math.floor(i/12)%10,c=g===4?0:g===5?1:3;
     const f=1+Math.floor(i/120),total=a*2+b*3+f;
     const s=a+' tembakan dua angka, '+b+' tembakan tiga angka dan '+f+' lemparan bebas masuk.';
     return numeral(k,'Skor bola basket',s,g===4?'Berapa skor tim?':g===5?'Lalu masuk satu lemparan bebas lagi. Berapa skor akhirnya?':'Berapa skor tim sebelum tembakan tiga angka terakhir masuk?',
       total+(g===6?-c:c),' poin','Lemparan bebas bernilai satu angka.',
       a+' × 2 + '+b+' × 3 + '+f+' = '+total+'.'+(g===4?'':g===5?' Tambah satu poin.':' Kurangi tiga poin.'))
   })
 }
 if(k==='en'){
   const words=['books/buku','pens/pulpen','pencils/pensil','bags/tas','shirts/kemeja','shoes/sepatu','hats/topi','balls/bola','cars/mobil','bikes/sepeda'].map(s=>s.split('/'));
   const colors=['red/merah','blue/biru','green/hijau','black/hitam','white/putih','yellow/kuning','purple/ungu','brown/cokelat'].map(s=>s.split('/'));
   const numbers=['two/dua','three/tiga','four/empat','five/lima','six/enam','seven/tujuh','eight/delapan','nine/sembilan'].map(s=>s.split('/'));
   series('arti','Jumlah dan warna',640,i=>{
     const n=i%8,c=Math.floor(i/8)%8,w=words[Math.floor(i/64)],toEnglish=g===5;
     const phrase=(a,b,en)=>en?[numbers[a][0],colors[b][0],w[0]].join(' '):[numbers[a][1],w[1],colors[b][1]].join(' ');
     const other=(n+3)%8,otherC=(c+5)%8;
     const prompt=g===6?'I have '+phrase(n,c,true)+' and '+phrase(other,otherC,true)+'.':'Aku punya '+phrase(n,c,false)+'.';
     return prepared(k,'Jumlah dan warna',g===4?'I have '+phrase(n,c,true)+'.':prompt,
       g===6?'Kelompok benda apa yang disebut lebih dahulu?':g===4?'Apa yang aku punya? Perhatikan jumlah dan warnanya.':'Bagaimana menulis jumlah, warna, dan benda dalam bahasa Inggris?',
       [[n,c],[other,c],[n,otherC],[other,otherC]].map(([a,b])=>phrase(a,b,toEnglish)),
       'Dalam bahasa Inggris, warna disebut sebelum nama bendanya.',
       [numbers[n][0]+' = '+numbers[n][1]+', '+colors[c][0]+' = '+colors[c][1]+', '+w[0]+' = '+w[1]+'.',sentence(phrase(n,c,true))+' berarti '+phrase(n,c,false)+'.'])
   });
   const places=['on/di atas','under/di bawah','behind/di belakang','beside/di samping','in front of/di depan'].map(s=>s.split('/'));
   const objects=['table/meja','desk/meja belajar','chair/kursi','shelf/rak','bench/bangku','bed/tempat tidur','sofa/sofa','box/kotak'].map(s=>s.split('/'));
   series('posisi','Letak benda',400,i=>{
     const a=i%5,w=words[Math.floor(i/5)%10],obj=objects[Math.floor(i/50)],b=(a+2)%5;
     const input=g===5?1:0,output=1-input;
     const first=g===5?sentence(w[1])+' ada '+places[a][1]+' '+obj[1]+'.':'The '+w[0]+' are '+places[a][0]+' the '+obj[0]+'.';
     const prompt=first+(g===6?' The keys are '+places[b][0]+' the '+obj[0]+'.':'');
     const j=g===6?b:a;
     return prepared(k,'Letak benda',prompt,g===6?'Di mana letak kunci?':g===5?'Kata apa yang menyatakan posisi ini dalam bahasa Inggris?':'Di mana letak '+w[1]+'?',
       [0,1,2,3].map(d=>places[(j+d)%5][output]+(g===5?'':' '+obj[1])),
       g===6?'Keys berarti kunci. Cari kalimat tentang kunci.':'Lihat kata penunjuk letaknya.',
       sentence(places[j][input])+' berarti '+places[j][output]+'. '+sentence(obj[0])+' berarti '+obj[1]+'.')
   })
 }

 if(k==='id'){
   const names=['Tari','Bimo','Sari','Dika','Wati','Edo','Rina','Ali','Nisa','Joko','Dian','Gita'];
   const sets=chooseSet(names,4);
   const nouns=['buku','penggaris','topi','pensil','bola','bekal','kunci','tas'];
   const stories=[
     ['Menelusuri cerita',(a,b,c,d,o)=>a+' menitipkan '+o+' kepada '+b+'. '+b+' meminta '+c+' mengantarnya ke '+d+'.',
       ['Siapa yang menitipkan barang?','Siapa yang diminta mengantar barang?','Siapa yang dituju oleh pengantar?'],[0,2,3],
       ['Cari tokoh yang pertama menyerahkan barang.','Perhatikan siapa yang mendapat tugas dari tokoh kedua.','Kata “ke” menunjukkan tujuan.']],
     ['Memahami percakapan',(a,b,c,d,o)=>'“'+a+', kembalikan '+o+' milik '+b+' lewat '+c+', ya!” kata '+d+'.',
       ['Siapa yang berbicara?','Kepada siapa pesan itu diucapkan?','Siapa perantara untuk mengembalikan barang?'],[3,0,2],
       ['Nama pembicara ada sesudah kata “kata”.','Pembicara menyapa orang yang diberi tugas.','Kata “lewat” menunjukkan perantara.']],
     ['Memahami urutan',(a,b,c,d,o)=>a+' datang lebih dulu dari '+b+'. '+c+' datang setelah '+b+', tetapi sebelum '+d+'.',
       ['Siapa yang datang pertama?','Siapa yang datang kedua?','Siapa yang tiba tepat sebelum orang terakhir?'],[0,1,2],
       ['Urutkan dari orang yang datang paling awal.','Sesudah orang pertama ada orang kedua.','Orang yang dicari datang di urutan ketiga.']]
   ];
   stories.forEach(([title,story,asks,key,tips],j)=>series('baca'+j,title,sets.length,i=>{
     const who=shuffle(sets[i],indexRandom(keyHash(title+i))),answer=who[key[g-4]];
     return prepared(k,title,story(...who,nouns[i%8]),asks[g-4],[answer,...who.filter(v=>v!==answer)],
       'Perhatikan tugas atau urutan setiap tokoh.',[tips[g-4],j===2?'Urutannya '+who.join(', ')+'.':'Tokoh yang dimaksud adalah '+answer+'.'])
   }))
 }
}
