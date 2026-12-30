'use strict';
// Sepuluh topik per kelas, tiap topik punya seratus susunan angka atau diagram.
const mathCount=1000;
const fmtID=new Intl.NumberFormat('id-ID',{maximumFractionDigits:3});
const rupiah=n=>'Rp'+fmtID.format(n);
const num=n=>fmtID.format(n);
const gcdInt=(a,b)=>b?gcdInt(b,a%b):a;
function pec(n,d){const k=gcdInt(n,d);return d===k?String(n/k):(n/k)+'/'+(d/k)}
const hourText=m=>String(Math.floor(m/60)).padStart(2,'0')+'.'+String(m%60).padStart(2,'0');
const peopleM=['Rani','Dito','Mira','Lani','Rio','Tia','Edo','Nina','Yudi','Sari'];
const itemsM=['buku','bolpoin','topi','peta','kartu','map','pensil','gelas','pita','kipas'];
function band(first,last){return Array.from({length:last-first+1},(_,i)=>i+first)}
function combinations(low,high,cond){
 const result=[];
 for(let x=low;x<=high;x++)for(let y=x+1;y<=high;y++)if(cond(x,y))result.push([x,y]);
 return result
}
const pairsK=combinations(3,28,(x,y)=>y%x!==0&&x*y/gcdInt(x,y)<=175);
const pairsF=combinations(6,45,(x,y)=>gcdInt(x,y)>1&&y%x!==0);
const simpleFractions=band(2,11).flatMap(d=>band(1,d-1).map(n=>[n,d]));
const factorPairs=band(2,12).flatMap(x=>band(x,13).filter(y=>x*y<=100).map(y=>[x,y]));
const addFracs=band(2,7).flatMap(d=>[2,3].flatMap(k=>band(1,d-1).flatMap(a=>band(1,d*k-a*k).map(b=>[a,d,b,k*d]))));
function mathCase(g,t,i){
 const a=Math.floor(i/10),b=i%10,person=peopleM[b],item=itemsM[a];
 function make(code,values,title,q,answer,alts,hints,explain,draw,style=''){
   const display=x=>style==='Rp'?rupiah(x):typeof x==='string'?x:num(x)+(style?' '+style:'');
   const used=new Set();
   let extras=[];
   if(code==='time')extras=[5,15,-5,-15,20].map(d=>hourText(values[0]+values[1]+d));
   else if(code==='shaded'||code==='addFraction'){
     const d=values[code==='shaded'?1:3];
     extras=[(d-1)+'/'+d,'1/'+d,'1/'+(d+1),'2/'+(d+2),'1/'+(d+3),'2/'+(d+3),'3/'+(d+4)];
   }else{
     const step=style==='Rp'?500:code==='decimal'?.1:1;
     extras=[-2,2,3,-3,4,5].map(d=>Math.round((answer+d*step)*100)/100)
   }
   const pool=[answer,...alts,...extras].filter(x=>{
     if(typeof x==='number'&&x<0)return false;
     const key=typeof x==='string'&&x.includes('/')?pec(...x.split('/').map(Number)):display(x);
     if(used.has(key))return false;
     used.add(key);return true
   }).map(display);
   return {code,values,title,q,correct:display(answer),pool,hints,explain,draw}
 }
 function calc(label,top,bottom){return {kind:'calc',label,top,bottom}}
 function eq(top,bottom){return calc('Ayo berhitung',top,bottom)}
 function parts(label,arr){return {kind:'parts',label,arr}}
 function shape(kind,w,h,unit){return {kind,w,h,unit}}
 if(g===4&&t===0){
   const n=1234+i*73,k=[10,100,1000][i%3],digit=Math.floor(n/k)%10;
   const m=digit===0?n+k:n,v=Math.floor(m/k)%10;
   return make('place',[m,k],'Nilai tempat','Berapa nilai angka berwarna oranye pada bilangan ini?',v*k,[v,v*(k===10?100:k/10),v*(k===1000?100:1000),v*10],
    ['Dari kanan, urutannya satuan, puluhan, ratusan, lalu ribuan.','Lihat berapa angka yang ada di kanan kotak oranye.'],
    ['Angka '+v+' ada di tempat '+({10:'puluhan',100:'ratusan',1000:'ribuan'})[k]+'. Nilainya '+v+' × '+num(k)+' = '+num(v*k)+'.','Ada '+v+' kelompok berisi '+num(k)+'. Jadi nilainya '+num(v*k)+'.'],{kind:'place',n:m,k})
 }
 if(g===4&&(t===1||t===2)){
   const plus=t===1,x=plus?132+i*5:518+i*4,y=plus?59+(i*37)%272:78+(i*23)%364,z=plus?x+y:x-y;
   return make(plus?'add':'sub',[x,y],plus?'Penjumlahan':'Pengurangan',
    plus?person+' punya '+x+' stiker dan mendapat '+y+' lagi. Berapa jumlah stikernya?':'Di perpustakaan ada '+x+' buku. Jika '+y+' dipinjam, berapa buku yang tersisa?',z,[z+10,z-10,z-1,z+1],
    [plus?'Jumlahkan kedua kelompok stiker.':'Ambil jumlah yang dipinjam dari jumlah awal.','Pecah '+y+' menjadi '+(y-y%10)+' dan '+y%10+'. Hitung bertahap.'],
    [x+(plus?' + ':' − ')+y+' = '+z+'. '+(plus?'Sekarang ada '+z+' stiker.':'Masih ada '+z+' buku.'),'Hitung dulu '+x+(plus?' + ':' − ')+(y-y%10)+' = '+(plus?x+y-y%10:x-y+y%10)+'. Lalu '+(plus?'tambah ':'kurangi ')+y%10+' sehingga hasilnya '+z+'.'],
    eq(x+(plus?' + ':' − ')+y,'=  ?'))
 }
 if(g===4&&t===3){
   const [r,c]=factorPairs[(i*7)%50],mul=i<50,n=r*c;
   return make(mul?'array':'split',[r,c],'Kelompok benda',mul?'Ada '+r+' baris. Tiap baris berisi '+c+' kelereng. Berapa semuanya?':person+' membagi '+n+' kelereng rata ke '+r+' kantong. Berapa isi tiap kantong?',mul?n:c,mul?[n+c,n-r,r+c,n+1,n-1]:[c+1,c-1,c+2],
    [mul?'Hitung banyak baris dan banyak kelereng per baris.':'Setiap baris mewakili satu kantong.','Coba cari perkalian yang tepat untuk gambar ini.'],
    [r+' × '+c+' = '+n+'. '+(mul?'Semuanya ada '+n+' kelereng.':'Tiap kantong berisi '+c+' kelereng.'),mul?'Tambahkan '+c+' sebanyak '+r+' kali. Hasilnya '+n+'.':n+' ÷ '+r+' = '+c+'. Periksa dengan '+r+' × '+c+' = '+n+'.'],{kind:'dots',r,c})
 }
 if(g===4&&t===4){
   const x=3+i,step=2+(i*7)%13,down=b%2===1;
   const row=band(0,4).map(j=>x+step*(down?4-j:j)),v=row[4];
   return make('pattern',[...row.slice(0,4)],'Pola bilangan','Bilangan apa yang melanjutkan pola ini?',v,[v+step+1,v+1,v-1,v+2],
    ['Bandingkan dua angka yang bersebelahan.','Setiap langkah '+(down?'berkurang ':'bertambah ')+step+'.'],
    ['Pola ini '+(down?'turun ':'naik ')+step+' setiap langkah. '+row[3]+(down?' − ':' + ')+step+' = '+v+'.','Jarak setiap dua angka berurutan adalah '+step+'. Setelah '+row[3]+' ada '+v+'.'],{kind:'pattern',row:row.slice(0,4)})
 }
 if(g===4&&t===5){
   const [n,d]=simpleFractions[i%50],blue=i<50,v=blue?n:d-n,word=blue?'biru':'kuning';
   return make('shaded',[n,d,blue],'Pecahan','Berapa bagian pita yang berwarna '+word+'? Tulis sebagai pecahan.',v+'/'+d,[v+'/'+(d+1),(v+1)+'/'+d,(v+2)+'/'+(d+2),'1/'+(d+2)],
    ['Banyak semua potongan menjadi penyebut.','Hitung potongan '+word+' untuk mencari pembilang.'],
    ['Ada '+d+' potongan sama besar. Sebanyak '+v+' berwarna '+word+', jadi bagiannya '+v+'/'+d+'.','Tulis jumlah bagian '+word+' di atas dan jumlah seluruh bagian di bawah. Hasilnya '+v+'/'+d+'.'],{kind:'strip',n,d})
 }
 if((g===4&&t===6)||(g===5&&t===7)){
   const mass=g===5,base=mass?1000:100,small=mass?'g':'cm',big=mass?'kg':'m',x=a+1,y=(b+1)*(mass?75:7),v=x*base+y;
   return make(mass?'mass':'length',[x,y],mass?'Satuan berat':'Satuan panjang',mass?'Berat satu karung beras '+x+' kg '+y+' g. Berapa gram semuanya?':'Panjang pita '+x+' m '+y+' cm. Berapa sentimeter panjangnya?',v,[x+y,x*base+y*2,v+base,v-10],
    ['Ingat, 1 '+big+' sama dengan '+num(base)+' '+small+'.','Ubah '+x+' '+big+' dahulu, lalu tambahkan '+y+' '+small+'.'],
    [x+' × '+num(base)+' = '+num(x*base)+'. Tambah '+y+' menjadi '+num(v)+' '+small+'.',x+' '+big+' = '+num(x*base)+' '+small+'. Jadi '+num(x*base)+' + '+y+' = '+num(v)+' '+small+'.'],calc('Ubah satuan',x+' '+big+'  '+y+' '+small,'?  '+small),small)
 }
 if((g===4&&t===7)||(g===5&&t===4)||(g===6&&t===3)){
   const w=a+4,h=b+3,v=g===4?w*h:g===5?2*(w+h):w*h/2;
   if(g===4)return make('grid',[w,h],'Luas petak','Berapa luas lantai ini dalam satuan persegi?',v,[v+w,v-h,2*(w+h),v+1],
    ['Tiap petak bernilai satu satuan persegi.','Hitung petak dalam satu baris, lalu kalikan dengan banyak baris.'],
    ['Ada '+h+' baris berisi '+w+' petak. Luasnya '+h+' × '+w+' = '+v+' satuan persegi.','Tiap baris luasnya '+w+' satuan persegi. Jumlah '+h+' baris adalah '+v+' satuan persegi.'],shape('grid',w,h,''));
   if(g===5)return make('perimeter',[w,h],'Keliling','Taman ini akan dipagari seluruhnya. Berapa meter pagar yang dibutuhkan?',v,[w+h,w*h,v+w,v+2],
    ['Pagar mengelilingi keempat sisi taman.','Jumlahkan panjang dan lebar, lalu kalikan dua.'],
    [w+' + '+h+' + '+w+' + '+h+' = '+v+' m. Itulah panjang seluruh pagar.','Dua pasang sisi sama panjang. Kelilingnya 2 × ('+w+' + '+h+') = '+v+' m.'],shape('rect',w,h,'m'),'m');
   return make('triangle',[w,h],'Luas segitiga','Berapa luas bendera segitiga ini?',v,[v*2,w+h,v+2,v+1],
    ['Tinggi diukur tegak lurus terhadap alas.','Dua segitiga seperti ini membentuk satu persegi panjang.'],
    ['Alas × tinggi = '+w+' × '+h+' = '+(w*h)+'. Bagi dua, luasnya '+num(v)+' cm².','Setengah luas persegi panjang berukuran '+w+' cm × '+h+' cm adalah '+num(v)+' cm².'],shape('triangle',w,h,'cm'),'cm²')
 }
 if((g===4&&t===8)||(g===5&&t===2)){
   const qty=g===4?1:2+a,price=g===4?500+250*b:1250+250*b,pay=g===4?5000+a*500:50000;
   const v=pay-qty*price;
   return make('money',[qty,price,pay],'Uang kembalian',person+' membeli '+qty+' '+item+'. Berapa uang kembaliannya?',v,[v+500,v-500,pay-price,v+250,v-250],
    [qty===1?'Kurangi uang yang dibayarkan dengan harga barang.':'Kalikan banyak barang dengan harga satuannya.','Uang kembalian adalah selisih uang yang dibayarkan dan total belanja.'],
    ['Belanja '+qty+' × '+rupiah(price)+' = '+rupiah(qty*price)+'. Kembalian '+rupiah(pay)+' − '+rupiah(qty*price)+' = '+rupiah(v)+'.','Dari '+rupiah(pay)+', terpakai '+rupiah(qty*price)+' untuk '+qty+' '+item+'. Sisanya '+rupiah(v)+'.'],{kind:'money',price,pay,qty,item},'Rp')
 }
 if(t===9){
   const u=2+a,v=3+b,values=g===4?[u,u+2,v,2+(b*3)%8]:g===5?[u+7,2*v,6+v,3+u]:[u+4,v+3,2*u+4,2*v+5];
   if(g===6)values[3]+= (4-values.reduce((s,x)=>s+x,0)%4)%4;
   const [p,q,r,s]=values,total=p+q+r+s,answer=g===4?p+r:g===5?Math.abs(p+q-r-s):total/4;
   return make('graph',[g,...values],'Diagram batang',g===4?'Berapa buku yang dipinjam pada Senin dan Rabu jika digabung?':g===5?'Berapa selisih jumlah pinjaman dua hari pertama dan dua hari terakhir?':'Rata-rata berapa buku yang dipinjam setiap hari?',answer,[answer+1,answer+2,answer-1,answer+4,total],
    [g===4?'Cari batang hari pertama dan ketiga.':g===5?'Gabungkan Senin dengan Selasa dan Rabu dengan Kamis.':'Jumlahkan nilai keempat batang.','Baca angka di atas tiap batang. '+(g===4?'Tambahkan dua hari yang ditanya.':g===5?'Kurangi total yang besar dengan yang kecil.':'Bagi totalnya dengan empat.')],
    g===4?['Senin '+p+' buku dan Rabu '+r+' buku. Jumlahnya '+p+' + '+r+' = '+answer+'.','Pilih batang pertama dan ketiga. Jika digabung, ada '+p+' + '+r+' = '+answer+' buku.']:g===5?['Dua hari pertama '+(p+q)+', dua hari terakhir '+(r+s)+'. Selisihnya '+answer+' buku.','Senin + Selasa = '+(p+q)+' dan Rabu + Kamis = '+(r+s)+'. Ambil selisihnya, yaitu '+answer+'.']:['Seluruhnya '+total+' buku dalam 4 hari. Rata-rata '+total+' ÷ 4 = '+answer+' buku.','('+values.join(' + ')+') ÷ 4 = '+answer+'. Setiap hari rata-rata '+answer+' buku.'],{kind:'graph',values},'buku')
 }
 if(g===5&&(t===0||t===1)){
   const times=t===0,x=12+i,y=3+((i*7)%12),product=x*y;
   return make(times?'multiply':'divide',[x,y],times?'Perkalian':'Pembagian',times?'Satu dus berisi '+x+' jeruk. Berapa jeruk dalam '+y+' dus?':product+' bibit dibagi rata ke '+y+' kebun. Berapa bibit untuk tiap kebun?',times?product:x,times?[product+y,product-y,product+x,product+10]:[x+1,x-1,x+10],
    [times?'Kalikan jumlah dus dengan banyak jeruk per dus.':'Cari angka yang jika dikali '+y+' menghasilkan '+num(product)+'.',times?'Pisahkan '+x+' menjadi '+(x-x%10)+' dan '+x%10+'.':'Berapa kelompok berisi '+y+' yang dapat dibuat dari '+num(product)+'?'],
    times?[x+' × '+y+' = '+num(product)+'. Jadi ada '+num(product)+' jeruk.','Hitung '+(x-x%10)+' × '+y+' dan '+x%10+' × '+y+'. Jumlahkan '+num((x-x%10)*y)+' + '+x%10*y+' = '+num(product)+'.']:[num(product)+' ÷ '+y+' = '+x+'. Tiap kebun mendapat '+x+' bibit.','Cek dengan perkalian. '+x+' × '+y+' = '+num(product)+', jadi tiap kebun mendapat '+x+' bibit.'],eq(times?x+' × '+y:num(product)+' ÷ '+y,'=  ?'))
 }
 if(g===5&&t===3){
   const [n,d,m,k]=addFracs[(i*13)%addFracs.length],r=n*k/d+m;
   return make('addFraction',[n,d,m,k],'Penjumlahan pecahan','Berapa hasil penjumlahan dua pecahan pada gambar?',pec(r,k),[pec(r+1,k),pec(n+m,d+k),pec(r+2,k),pec(r+1,k+2)],
    ['Samakan penyebutnya menjadi '+k+'.','Kalikan pembilang dan penyebut pecahan pertama dengan '+k/d+'.'],
    [n+'/'+d+' = '+n*k/d+'/'+k+'. Jumlahnya '+(r-m)+'/'+k+' + '+m+'/'+k+' = '+pec(r,k)+'.','Ubah ke penyebut '+k+'. Pembilang baru '+(r-m)+' + '+m+' = '+r+', sehingga hasilnya '+pec(r,k)+'.'],{kind:'fraction',n,d,m,k})
 }
 if(g===5&&(t===5||t===6)){
   const kpk=t===5,[p,q]=(kpk?pairsK:pairsF)[i],f=gcdInt(p,q),v=kpk?p*q/f:f;
   return make(kpk?'lcm':'gcd',[p,q],kpk?'KPK':'FPB',kpk?'Dua bel berbunyi bersamaan. Setelah berapa menit keduanya berbunyi bersama lagi?':'Buah dibagi ke paket identik tanpa sisa. Paling banyak ada berapa paket?',v,kpk?[v+p,q,p+q,v*2]:[v-1,v+1,v*2,v+3],
    [kpk?'Cari kelipatan positif terkecil yang sama.':'Jumlah paket harus membagi kedua jumlah buah tanpa sisa.',kpk?'Coba kelipatan '+q+' yang juga habis dibagi '+p+'.':'Cari faktor bersama terbesar dari '+p+' dan '+q+'.'],
    kpk?['KPK '+p+' dan '+q+' adalah '+v+'. Bel pertama berbunyi lagi '+v/p+' kali dan bel kedua '+v/q+' kali hingga bertemu.','Kelipatan positif pertama yang sama adalah '+p+' × '+v/p+' = '+q+' × '+v/q+' = '+v+' menit.']:['FPB '+p+' dan '+q+' adalah '+v+'. Tiap paket berisi '+p/v+' apel dan '+q/v+' pir.',v+' adalah pembagi bersama terbesar. '+p+' ÷ '+v+' = '+p/v+' dan '+q+' ÷ '+v+' = '+q/v+'.'],calc(kpk?'Selang waktu bel':'Buah untuk dibagi',kpk?p+' menit':p+' apel',kpk?q+' menit':q+' pir'),kpk?'menit':'paket')
 }
 if(g===5&&t===8){
   const m=7*60+5*i,dt=15+5*((7*i)%19),end=m+dt;
   return make('time',[m,dt],'Lama kegiatan',person+' mulai membaca pada jam di gambar. Jika membaca selama '+dt+' menit, pukul berapa ia selesai?',hourText(end),[hourText(end+10),hourText(end-10),hourText(end+30)],
    ['Tambahkan '+dt+' menit ke waktu mulai.','Setiap 60 menit menjadi satu jam.'],
    ['Mulai pukul '+hourText(m)+'. Setelah '+dt+' menit, jam menunjukkan '+hourText(end)+'.','Jarum panjang maju '+dt/5+' langkah angka. Dari '+hourText(m)+' menjadi '+hourText(end)+'.'],{kind:'clock',m,dt})
 }
 if(g===6&&t===0){
   const x=60+20*a,p=5*(b+1),v=x*p/100;
   return make('percent',[x,p],'Persen',p+'% dari '+x+' bibit sudah tumbuh. Berapa bibit yang tumbuh?',v,[v+1,v+x/20,v+5,x-v],
    ['Persen berarti per seratus.','Cari 5% dengan membagi jumlah bibit dengan 20.'],
    [p+'% × '+x+' = ('+p+' × '+x+') ÷ 100 = '+v+' bibit.','Sebanyak 5% dari '+x+' adalah '+x/20+'. Maka '+p+'% adalah '+p/5+' × '+x/20+' = '+v+'.'],{kind:'percent',p,x},'bibit')
 }
 if(g===6&&t===1){
   const x=1+a,y=x+2,k=3+b;
   return make('ratio',[x,y,k],'Perbandingan','Ada '+(x*k)+' kelereng biru. Sesuai perbandingan pada gambar, berapa kelereng kuning?',y*k,[x*k,y*k+1,y+k,x*y,y*k+2],
    ['Bagi jumlah kelereng biru dengan '+x+' untuk mencari nilai satu bagian.','Cari nilai satu bagian, lalu kalikan dengan '+y+'.'],
    ['Satu bagian = '+x*k+' ÷ '+x+' = '+k+'. Jadi kelereng kuning ada '+y+' × '+k+' = '+y*k+'.','Bagian biru dikali '+k+' menjadi '+x*k+'. Bagian kuning juga dikali '+k+', menjadi '+y*k+'.'],{kind:'ratio',x,y})
 }
 if(g===6&&t===2){
   const w=5+a,h=3+b,l=2+(b+2*a)%5,v=w*h*l;
   return make('box',[w,h,l],'Volume balok','Berapa volume kotak berbentuk balok ini?',v,[w*h,w+h+l,v+w*h,v-1],
    ['Cari luas alas kotak lebih dahulu.','Kalikan panjang, lebar, dan tinggi.'],
    ['Volume = '+w+' × '+l+' × '+h+' = '+num(v)+' cm³.','Luas alas '+w+' × '+l+' = '+w*l+' cm². Kalikan tinggi '+h+' cm, hasilnya '+num(v)+' cm³.'],{kind:'box',w,h,l},'cm³')
 }
 if(g===6&&t===4){
   const k=2+a,d=2+b,v=k*d;
   return make('distance',[k,d],'Skala','Jarak di peta '+d+' cm. Berapa kilometer jarak sebenarnya?',v,[k+d,v+1,v+k,v-k],
    ['Ubah penyebut skala dari sentimeter ke kilometer.','Setiap 100.000 cm sama dengan 1 km.'],
    ['Setiap 1 cm mewakili '+k+' km. Jarak sebenarnya '+d+' × '+k+' = '+v+' km.',d+' × '+num(k*100000)+' = '+num(v*100000)+' cm. Bagi 100.000 untuk mendapat '+v+' km.'],calc('Skala peta','1 : '+num(k*100000),d+' cm di peta'),'km')
 }
 if(g===6&&t===5){
   const d=3+a,n=1+(b%d)%(d-1),v=(b+2)*d;
   return make('share',[n,d,v],'Pecahan dari jumlah',person+' membawa '+v+' roti. Sebanyak '+n+'/'+d+' bagian dibagikan. Berapa roti yang dibagikan?',n*(b+2),[n*(b+2)+1,n*(b+2)-1,v-n,v],
    ['Bagi semua roti menjadi '+d+' kelompok sama besar.','Hitung satu bagian lalu kalikan dengan '+n+'.'],
    [v+' ÷ '+d+' = '+(b+2)+'. Maka '+n+' bagian berisi '+n+' × '+(b+2)+' = '+(n*(b+2))+' roti.','Hitung ('+n+' × '+v+') ÷ '+d+' = '+n*(b+2)+'. Itulah banyak roti yang dibagikan.'],{kind:'strip',n,d,share:v},'roti')
 }
 if(g===6&&t===6){
   const x=21+i,y=12+b*3,v=x+y;
   return make('decimal',[x,y],'Bilangan desimal','Berapa liter isi kedua botol jika digabung?',v/10,[(v+1)/10,(v-1)/10,(v+10)/10,x+y],
    ['Sejajarkan posisi koma, lalu jumlahkan.','Ubah kedua bilangan menjadi persepuluhan.'],
    [num(x/10)+' + '+num(y/10)+' = '+num(v/10)+' liter.','Gabungkan '+x+' dan '+y+' persepuluhan menjadi '+v+' persepuluhan, yaitu '+num(v/10)+' liter.'],eq(num(x/10)+' L  +  '+num(y/10)+' L','=  ?'),'liter')
 }
 if(g===6&&t===7){
   const k=2+a,q=6+b,m=2+b,v=k*q+m;
   return make('unknown',[k,m,v],'Bilangan misteri',k+' kotak berisi sama banyak pensil. Ditambah '+m+' pensil lepas, totalnya '+v+'. Berapa pensil per kotak?',q,[q+1,q-1,m,q+2],
    ['Kurangi dulu jumlah pensil lepas.','Setelah dikurangi '+m+', bagi dengan banyak kotak.'],
    ['Pensil di dalam kotak ada '+v+' − '+m+' = '+(v-m)+'. Tiap kotak berisi '+(v-m)+' ÷ '+k+' = '+q+'.','Coba isi '+q+' pensil per kotak. '+k+' × '+q+' + '+m+' = '+v+', sesuai dengan totalnya.'],eq(k+' × ? + '+m,'= '+v))
 }
 if(g===6&&t===8){
   const x=12+a,p=5*(b+1),cost=x*10000,v=cost-cost*p/100;
   return make('discount',[cost,p],'Diskon','Toko memberi potongan harga. Berapa yang harus dibayar untuk satu tas?',v,[v+1000,v-1000,cost-v,cost],
    ['Hitung dulu nilai potongan harga.','Harga akhir adalah harga awal dikurangi diskon.'],
    ['Potongan '+p+'% = '+rupiah(cost-v)+'. Bayar '+rupiah(cost)+' − '+rupiah(cost-v)+' = '+rupiah(v)+'.','Yang dibayar '+(100-p)+'% dari '+rupiah(cost)+', yaitu '+rupiah(v)+'.'],calc('Harga tas',rupiah(cost),'Diskon '+p+'%'),'Rp')
 }
 throw Error('Data matematika tidak dikenal')
}
function makeMath(g,t,i){
 const c=mathCase(g,t,i);
 const options=choices(c.correct,c.pool);
 return {...qa(c.title,[c.q],options,c.hints,c.explain,{math:c.draw}),grade:g,id:'m'+g+'-'+t+'-'+i,type:c.code,subject:c.code,values:c.values}
}
function mathRound(g){
 return shuffle(band(0,9)).map(t=>makeMath(g,t,Math.floor(Math.random()*100)))
}
