'use strict';
const splitRows = s => s.trim().split(/\r?\n/).map(row=>row.split('|'));
const cities=splitRows(rawCities).map(([prov,name,island,z,x,y,other,site,note],i)=>({i,prov,name,island,z:+z,x:+x,y:+y,other,site,note}));
const zones=['WIB','WITA','WIT'],compass=['utara','timur','selatan','barat'],islands=[...new Set(cities.map(c=>c.island))];
// Pengecoh tambahan disesuaikan dengan pertanyaan agar tidak ada dua jawaban benar.
const tambahanFoto=[
 ['Kepulauan Aru','Kepulauan Bangka Belitung'],['Papua Tengah','Maluku Utara'],['Tanjung','Delta'],['Way Kambas','Baluran'],['Nusa Tenggara Barat','Maluku'],['Kawah','Lembah'],
 ['Kepulauan Aru','Kepulauan Seribu'],['Palembang','Mataram'],['Air sungai','Air danau'],['Gunung Semeru','Gunung Merapi'],['Jawa Tengah','Lampung'],['Selat','Delta'],['Dataran rendah','Lembah sungai'],
 ['Dieng','Muaro Jambi'],['Banten','Bali'],['Lombok','Kalimantan'],['Hasil endapan sungai','Bentuk alami gua'],
 ['Jam Gadang','Tugu Khatulistiwa'],['Medan','Denpasar'],['Flores','Kalimantan'],['Garis lintang','Judul peta'],
 ['Madura','Jawa'],['Danau Sentani','Danau Maninjau'],['Selalu lebih panas','Selalu sama panas'],['Ada di tengah laut','Airnya selalu beku'],
 ['Kadal terbang','Tokek'],['Jawa Barat','Sumatera Utara'],['Pulau Jawa','Pulau Bali'],['Membangun pabrik','Menebang hutan'],
 ['Danau Singkarak','Danau Ranau'],['Riau','Aceh'],['Buton','Bangka'],['Aliran air hujan','Gerak ombak laut'],
 ['Irigasi','Penambangan'],['Menghilangkan tanah','Membuat ombak'],['Teratai','Pinus'],['Karang taruna','Kelompok pendaki']
];
const tambahanAlam=[
 ['Selat Lombok','Selat Madura'],['Selat Madura','Selat Karimata'],['Selat Sunda','Selat Lombok'],
 ['Laut Sulawesi','Laut Flores'],['Samudra Pasifik','Samudra Selatan'],['Asia dan Afrika','Australia dan Eropa'],['Pasifik dan Arktik','Hindia dan Arktik'],
 ['Laos','Vietnam'],['Thailand','Kamboja'],['Filipina','Thailand'],['Garis bujur nol','Garis balik utara'],['Sedang','Gurun dingin'],['Dingin dan gugur','Salju dan semi'],
 ['Teluk','Selat'],['Tanjung','Kawah'],['Teluk','Bukit pasir'],['Gua','Laut lepas'],['Pulau','Punggung bukit'],
 ['Membentuk salju','Membuat ombak besar'],['Laut dalam','Gurun yang kering'],['Penambang batu','Petani kopi'],['Sumber air panas','Tempat tumbuh padi'],
 ['Menentukan cuaca','Mengatur lalu lintas'],['Suhu udara','Jumlah sungai'],['Atas','Tengah'],['Utara','Barat laut'],
 ['Citarum','Barito'],['Bangka','Sumba'],['Flores','Madura'],['Semua daerah datar','Semua pulau menyatu']
];
function citiesInZone(a,z){
 const yes=pick(cities.filter(c=>c!==a&&c.z===z));
 return choices(yes.name,cities.filter(c=>c!==a&&c.z!==z).map(c=>c.name))
}
function fourPins(set,axis,sign,gap){
 const target=set[0];
 const options=cities.filter(c=>sign*(target[axis]-c[axis])>gap&&set.every(t=>dist(c,t)>5.3));
 return options.length?[...set,options[0]]:null

}


const bank=[];
function put(type,subject,make){bank.push({id:bank.length,type,subject,make})}
function shuffle(a,r=Math.random){
  let b=[...a];
  for(let j=b.length-1;j>0;--j){const k=Math.floor(r()*(j+1));[b[k],b[j]]=[b[j],b[k]]}
  return b
}
const pick=a=>a[Math.floor(Math.random()*a.length)];
const choices=(key,pool)=>[key,...shuffle([...new Set(pool)].filter(x=>x!==key)).slice(0,4)];
const sentence=s=>s[0].toUpperCase()+s.slice(1);
function qa(title,questions,ans,hints,explain,visual={}){
  const correct=ans[0];
  return {title,q:pick(questions),correct,opts:shuffle([correct,...shuffle(ans.slice(1)).slice(0,3)]),hints,explain,visual}
}
const dist=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y);
const bandHours=(h,m)=>[h-2,h-1,h,h+1,h+2,m-1,m+1].map(clock);
const clock=h=>String(h).padStart(2,'0')+'.00';
function makeRegions(){
 for(const c of cities){
  let {name:n,prov:p,island:s,i,site,other,note,z}=c,zone=zones[z],iKey='prov'+i;
  const pos={pin:c},pale={};
  const cap=!([11,35,36,37].includes(i)),capital=cap?n+' adalah ibu kota '+p+'.':n+' berada di wilayah '+p+'.';
  const clues=(ans,opts,help)=>{
    const unique=opts.filter(t=>t.startsWith(ans[0])).length===1;
    const tip=unique?'Coba cari nama yang dimulai dengan huruf '+ans[0]+'.':'Nama yang dicari terdiri dari '+ans.replaceAll(' ','').length+' huruf, tanpa spasi.';
    return [help,tip]
  }
  const candidates=(f)=>choices(c[f],cities.map(row=>row[f]));
  const far=f=>choices(c[f],cities.filter(b=>dist(c,b)>7&&b.island!==s).map(b=>b[f]));
  if(cap){
   put('prov',iKey,()=>{const a=candidates('name');return qa('Ibu kota',['Apa ibu kota provinsi '+p+'?','Kita akan ke ibu kota '+p+'. Ke mana tujuan kita?'],a,clues(n,a,'Ibu kota ini ada di Pulau '+s+'.'),[capital+' '+note,'Pusat pemerintahan '+p+' terletak di '+n+', di Pulau '+s+'.'],pos)});
   put('prov',iKey,()=>{const a=candidates('prov');return qa('Provinsi',['Provinsi mana yang beribu kota di '+n+'?',n+' adalah ibu kota provinsi apa?'],a,clues(p,a,'Cari provinsi dengan ibu kota di Pulau '+s+'.'),[capital+' '+note,'Di '+p+', pusat pemerintahan provinsi berada di '+n+'. '+other+' juga ada di provinsi ini.'],pos)})
  }
  put('prov',iKey,()=>{const a=candidates('prov');return qa('Kenali daerah',[other+' terletak di provinsi mana?','Kalau berkunjung ke '+other+', kita berada di provinsi apa?'],a,clues(p,a,'Wilayah ini satu provinsi dengan '+n+'.'),[other+' ada di '+p+'. '+capital,other+' dan '+n+' sama-sama berada di '+p+'.'],pale)});
  put('island',iKey,()=>qa('Pulau Indonesia',[n+' terletak di pulau mana?','Jika kita berada di '+n+', kita sedang di pulau apa?'],choices(s,islands),['Perhatikan bentuk pulau di bawah penanda merah.','Nama pulaunya dimulai dengan huruf '+s[0]+'.'],[n+' terletak di Pulau '+s+'. '+note,n+' berada di Pulau '+s+', di wilayah '+p+'. Daerah ini menggunakan '+zone+'.'],pos));
  put('zone',iKey,()=>{
    const opts=citiesInZone(c,z),dest=opts[0];
    return qa('Zona waktu',['Kota atau daerah mana yang jamnya sama dengan '+n+'?',n+' memakai '+zone+'. Tempat mana yang memakai zona waktu yang sama?'],opts,['Pilih tempat lain yang juga memakai '+zone+'.','Nama tempatnya berawalan '+dest[0]+'.'],[n+' dan '+dest+' sama-sama memakai '+zone+'.','Kalau di '+n+' pukul 08.00, di '+dest+' juga pukul 08.00.'],pos)
  });
  for(const f of ['name','prov']){
    put('pin',iKey,()=>qa(f==='name'?'Tebak lokasi':'Tebak provinsi',f==='name'?['Tempat mana yang ditunjuk pin merah?', 'Perhatikan ujung pin. Di manakah letaknya?']:['Di provinsi mana ujung pin merah berada?','Provinsi mana yang ditandai di peta?'],far(f),['Titik itu berada di Pulau '+s+'.','Nama yang tepat diawali huruf '+c[f][0]+'.'],['Pin menandai '+n+' di '+p+'. '+note,'Ujung pin berada di '+n+', Pulau '+s+'. '+capital],pos))
  }
  put('place',iKey,()=>{const a=candidates('prov');return qa('Jelajah tempat',[site+' ada di provinsi mana?','Di provinsi mana kita bisa menemukan '+site+'?'],a,clues(p,a,'Satu provinsi dengan '+n+'.'),[site+' ada di '+p+'. '+capital,'Untuk mengunjungi '+site+', kita menuju '+p+'. '+other+' juga ada di wilayah ini.'],pale)});
  put('place',iKey,()=>qa('Jelajah tempat',['Tempat mana yang berada di '+p+'?','Kita berwisata di '+p+'. Mana yang bisa kita kunjungi di provinsi ini?'],candidates('site'),['Ingat daerah di sekitar '+n+' dan '+other+'.','Nama tempat ini berawalan '+site[0]+'.'],[site+' terletak di '+p+'. '+capital,site+' dan '+other+' berada di provinsi yang sama, yaitu '+p+'.'],pos))
 }
}
function makeStories(){
 let photo,label,fa,fb,h1,h2,pi=0,ni=0;
 for(const row of splitRows(rawPhotos)){
   if(row.length===6){[photo,label,fa,fb,h1,h2]=row;continue}
   const [q,key,b,c,x,y,e,f]=row,extra=tambahanFoto[pi++];
   if(key==='WIT'){
     put('photo',photo,()=>qa('Tebak foto',['Misool memakai WIT. Kota mana yang jamnya sama dengan Misool?'],['Jayapura','Jakarta','Denpasar',...extra],['Cari kota di Pulau Papua.','Nama kota ini berakhir dengan kata pura.'],['Misool dan Jayapura sama-sama memakai WIT.','Jika di Misool pukul 7 pagi, di Jayapura juga pukul 7 pagi.'],{photo,label}));continue
   }
   const related={
    'Air laut':['Air sungai','Air danau','Air rawa'],
    'Kawah':['Kaldera','Lereng','Kaki gunung'],
    'Gunung api':['Gunung lipatan','Bukit kapur','Bukit pasir'],
    'Kenampakan buatan':['Hasil pelapukan','Endapan vulkanik','Bentang alam karst'],
    'Lebih sejuk':['Lebih hangat','Sama panasnya','Lebih panas saat malam'],
    'Airnya mengisi cekungan':['Mengalir dari hulu ke hilir','Mengalir di alur sempit','Bercabang membentuk delta'],
    'Melindungi habitatnya':['Memusatkan semua di kandang','Memindahkannya ke kebun binatang','Melatihnya menjadi jinak'],
    'Letusan gunung api':['Pelarutan batu kapur','Pengikisan aliran sungai','Pencairan es gletser'],
    'Mengurangi erosi':['Mempercepat erosi','Mempercepat aliran air','Memperbesar kemiringan lereng'],
    'Padi':['Jagung','Gandum','Sorgum'],
    'Subak':['Banjar','Kelompok tani','Koperasi tani']
   };
   const safe=(t,alt)=>t.toLowerCase().includes(key.toLowerCase())?alt:t;
   const hints=[x||safe(h1,'Perhatikan lagi bentuk dan suasana tempat pada foto.'),y||safe(h2,'Kata pertama jawaban dimulai dengan '+key[0]+'.')];
   const explanations=e?[e,f]:[fa.includes(key)?fa:key+'. '+fa,fb.includes(key)?fb:key+'. '+fb];
   const visual={photo,label};
   put('photo',photo,()=>qa('Tebak foto',[q],[key,...(related[key]||[b,c,...extra])],hints,explanations.map(v=>v.trim()),visual))
 }
 for(const [q,key,b,c,x,y,e,f] of splitRows(rawNature)){
  const extra=tambahanAlam[ni++];put('nature',q,()=>qa('Alam & peta',[q],[key,b,c,...extra],[x,y],[e,f]));
 }
 if(pi!==tambahanFoto.length||ni!==tambahanAlam.length)throw Error('Cek data pilihan');
}
// Buat katalog tetap, lalu acak saat bermain. Huruf pada pin mengikuti pilihan.
function makeTrips(){
 let seed=86337;const fixed=()=>((seed=(1664525*seed+1013904223)>>>0)/4294967296);
 const trios=[],pairs=[];
 for(const a of cities)for(const b of cities){
   if(a===b)continue;
   const dx=b.x-a.x,dy=b.y-a.y;
   if(Math.hypot(dx,dy)>5.8 && Math.max(Math.abs(dx),Math.abs(dy))>2.75*Math.min(Math.abs(dx),Math.abs(dy)))
       pairs.push([a,b,Math.abs(dx)>Math.abs(dy)?dx>0?1:3:dy>0?0:2]);
   if(a.i<b.i&&dist(a,b)>6)for(const c of cities)
     if(c.i>b.i&&dist(a,c)>6&&dist(b,c)>6)trios.push([a,b,c]);
 }
 const sides=['atas','kanan','bawah','kiri'];
 for(let k=0;k<4;k++){
   const axis=k%2?'x':'y',sign=k<2?1:-1,d=compass[k],side=sides[k];
   const sets=shuffle(trios,fixed).map(g=>g.slice().sort((a,b)=>sign*(b[axis]-a[axis]))).filter(g=>sign*(g[0][axis]-g[1][axis])>(k%2?4:2.1));
   const selected=[];
   for(const base of sets){
     const group=fourPins(base,axis,sign,k%2?4:2.1);
     if(group&&!selected.some(old=>old.every(t=>group.includes(t))))selected.push(group);
     if(selected.length===45)break
   }
   if(selected.length!==45)throw Error('Pin '+d);
   for(const set of selected){
    const target=set[0].name;
    put('read',d,()=>qa('Baca peta',['Dari empat pin di peta, mana yang paling '+d+'?', 'Tempat mana yang letaknya paling '+d+' di peta?'],set.map(c=>c.name),['Pastikan arah utara berada di atas.','Cari ujung pin yang paling '+side+'.'],['Pin '+target+' paling '+side+'. Di peta ini, sisi '+side+' menunjukkan arah '+d+'.',target+' terletak lebih ke '+d+' daripada '+set[1].name+' dan '+set[2].name+'.'],{trio:set}))
   }
 }
 const routes=[0,1,2,3].map(k=>shuffle(pairs.filter(pair=>pair[2]===k),fixed));
 const journeyCount=1000-bank.length-90-120-60;
 for(let j=0;j<journeyCount;j++){
   let route=routes[j%4].pop()||routes[1].pop()||routes[3].pop();
   let [a,b,k]=route,d=compass[k];
   put('direction',a.name+b.name,()=>qa('Arah perjalanan',['Dari '+a.name+' ke '+b.name+', ke arah mana kita paling banyak bergerak?',b.name+' berada di sebelah mana dari '+a.name+'? Pilih arah terdekat.'],choices(sentence(d),[...compass.map(sentence),'Timur laut','Tenggara','Barat daya','Barat laut']),['Mulai dari pin biru dan ikuti garis ke pin merah.','Dari pin biru, pin merah terutama berada di sisi '+sides[k]+'.'],[b.name+' terletak lebih ke '+d+' dari '+a.name+'. Pada peta, arahnya ke '+sides[k]+'.','Ikuti garis ke '+sides[k]+'. Arah utama dari '+a.name+' ke '+b.name+' adalah '+d+'.'],{route:[a,b]}))
 }
 let combos=shuffle(cities.flatMap(a=>cities.filter(b=>a!==b&&a.z!==b.z).map(b=>[a,b])),fixed);
 for(const [i,[a,b]] of combos.slice(0,120).entries()){
   const h=7+i%11,delta=b.z-a.z,m=h+delta,op=delta>0?'tambah':'kurangi',gap=Math.abs(delta);
   const why=b.name+' ('+zones[b.z]+') '+gap+' jam lebih '+(delta>0?'maju':'lambat')+' dari '+a.name+' ('+zones[a.z]+').';
   put('hour',a.name+b.name,()=>qa('Jam Indonesia',['Saat di '+a.name+' pukul '+clock(h)+', pukul berapa di '+b.name+'?', 'Jam di '+a.name+' menunjukkan '+clock(h)+'. Saat yang sama, jam berapa di '+b.name+'?'],choices(clock(m),bandHours(h,m)),[a.name+' memakai '+zones[a.z]+' dan '+b.name+' memakai '+zones[b.z]+'.','Dari jam awal, '+op+' '+gap+' jam.'],[why+' Jadi, jam di '+b.name+' menunjukkan '+clock(m)+'.',clock(h)+(delta>0?' + ':' - ')+gap+' jam = '+clock(m)+'. '+why],{hour:h,a,b}))
 }
 let same=shuffle(cities.flatMap(a=>[0,1,2].map(z=>[a,z])),fixed);
 for(const [a,z] of same.slice(0,90)){
  const diff=z-a.z,desc=diff===0?'sama dengan':Math.abs(diff)+' jam lebih '+(diff>0?'maju dari':'lambat dari');
  put('zones',a.name+z,()=>{
   const reps=citiesInZone(a,z),b=reps[0];
   return qa('Beda waktu',['Di mana jamnya '+desc+' jam di '+a.name+'?'],choices(b,reps),[a.name+' menggunakan '+zones[a.z]+'.','Cari daerah yang memakai '+zones[z]+'.'],[b+' memakai '+zones[z]+'. Jam di sana '+desc+' jam di '+a.name+'.','Saat '+a.name+' menunjukkan 10.00, jam di '+b+' menunjukkan '+clock(10+diff)+'.'],{pin:a})
  })
 }
 for(let step of [2,3,4,5,6,7,8,9,10,12])for(let cm of [2,3,4,5,6,7]){
   const val=step*cm;
   put('scale','jarak',()=>qa('Skala peta',['Jarak dua desa di peta '+cm+' cm. Jika 1 cm mewakili '+step+' km, berapa jarak sebenarnya?', 'Setiap 1 cm mewakili '+step+' km. Jarak sekolah ke museum di peta '+cm+' cm. Berapa km jarak sebenarnya?'],choices(val+' km',[val-step,val+step,val,val+2*step,val+3*step,val+4*step].map(v=>v+' km')),['Hitung banyaknya ruas. Tiap ruas mewakili '+step+' km.','Kalikan '+cm+' dengan '+step+'.'],[cm+' ruas dikali '+step+' km menghasilkan '+val+' km.','Tambah '+step+' km sebanyak '+cm+' kali. Jarak sebenarnya adalah '+val+' km.'],{cm,step}))
 }
}
makeRegions();makeStories();makeTrips();
