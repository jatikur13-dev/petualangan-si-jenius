const courses={
 geo:['Geografi','🌏','Jelajah Nusantara'],math:['Matematika','🧮','Angka & logika'],
 ipa:['IPA','🔬','Alam & tubuh'],en:['Bahasa Inggris','💬','Words & phrases'],
 id:['Bahasa Indonesia','📚','Kata & cerita'],sejarah:['Sejarah Indonesia','🏛️','Tokoh & peristiwa'],
 umum:['Pengetahuan Umum','💡','Seni, sains & olahraga'],jawa:['Bahasa Jawa','ꦗꦮ','Pepak Basa Jawa'],
 mix:['Campuran','🎲','Semua pelajaran']
};
const mainKeys=Object.keys(courses).filter(k=>k!=='mix');
function mathLife(kind,n,tier){
 const units=['pensil','spidol','krayon','sedotan','pita'],item=units[n%5];
 let data,answer,pool,question,steps,tip,skill;
 if(kind===0){
   const price=500+(n%10)*250+500*tier,qty=2+Math.floor(n/10)%4+tier,cost=price*qty,paid=Math.ceil((cost+1000+n%4*500)/5000)*5000;
   answer=rupiah(paid-cost);skill='Belanja';
   data={kind:'money',item,price,qty,pay:paid};
   pool=[cost,paid,paid-cost+500,paid-cost-500,paid-cost+1000,paid-cost+250,paid-price].map(rupiah);
   question='Kamu membeli '+qty+' '+item+'. Berapa uang kembaliannya?';
   tip='Kalikan harga satuan dengan jumlah barang. Kurangi uangmu dengan hasilnya.';
   steps=['Harga '+qty+' '+item+' adalah '+qty+' × '+rupiah(price)+' = '+rupiah(cost)+'.','Kamu menyerahkan '+rupiah(paid)+'. Sisanya '+rupiah(paid)+' − '+rupiah(cost)+' = '+answer+'.']
 }else if(kind===1){
   const m=360+n*5,dt=[0,15,35][tier];
   answer=hourText(m+dt);skill='Membaca jam';
   data={kind:'clock',m,dt,read:true};
   pool=[-10,5,10,15,30,60,0].map(d=>hourText(m+dt+d));
   question=dt?'Kamu berangkat pada jam di gambar. Pukul berapa kamu tiba setelah '+dt+' menit?':'Pukul berapa sekarang? Gunakan waktu pagi atau siang sesuai gambar.';
   tip='Jarum pendek untuk jam. Tiap langkah angka pada jarum panjang berarti 5 menit.';
   steps=['Jarum pendek menunjukkan jam '+Math.floor(m/60)+'. Jarum panjang menunjukkan '+m%60+' menit.','Waktu awal '+hourText(m)+'. '+(dt?'Tambah '+dt+' menit. Kamu sampai pukul '+answer+'.':'Jadi tulis '+answer+'.')]
 }else{
   const a=tier?1+n%4:0,b=a+2+Math.floor(n/4)%7+(tier===2?.5:0);
   answer=num(b-a)+' cm';skill='Mengukur panjang';
   data={kind:'ruler',a,b,item};pool=[b-a+1,b-a-1,b-a+2,b-a+.5,b-a-.5,b].map(v=>num(v)+' cm');
   question='Berapa panjang '+item+' di atas penggaris?';tip='Lihat kedua ujungnya, lalu kurangi angka akhir dengan angka awal.';
   steps=['Ujung kiri sejajar dengan '+num(a)+' cm. Ujung kanan sejajar dengan '+num(b)+' cm.','Berarti panjangnya '+num(b)+' − '+num(a)+' = '+answer+'.']
 }
 return {...qa(skill,[question],choices(answer,pool),[tip,'Amati lagi angka pada gambar. '+tip],[tip,steps[0]],{math:data}),id:'life'+kind+'-'+n+'-'+tier,type:'daily',skill,course:'math',explanation:steps,lifeKind:kind,lifeN:n}
}
function rulerImage(v){
 const start=40+40*v.a,end=40+40*v.b;
 return '<div class="math-art"><svg viewBox="0 0 600 360" role="img" aria-label="Penggaris dengan benda"><rect x="22" y="155" width="556" height="120" rx="14" fill="#ffdb5a" stroke="#173f67" stroke-width="5"/>'+
 Array.from({length:27},(_,i)=>'<path d="M'+(40+i*20)+' 157v'+(i%2?21:40)+'" stroke="#16446a" stroke-width="3"/>'+(i%2?'':'<text x="'+(40+i*20)+'" y="229" text-anchor="middle" font-family="Lilita" fill="#15416c" font-size="25">'+i/2+'</text>')).join('')+
 '<text x="535" y="260" font-size="21" fill="#144263">cm</text><rect x="'+start+'" y="85" width="'+(end-start)+'" height="46" rx="7" fill="#ef6345" stroke="#942f2e" stroke-width="3"/><path d="M'+(start+7)+' 96H'+(end-7)+'" stroke="#ffb85b" stroke-width="6"/><path d="M'+start+' 133v24M'+end+' 133v24" stroke="#b7312e" stroke-dasharray="5 3" stroke-width="4"/><text x="'+((end+start)/2)+'" y="65" fill="#114469" text-anchor="middle" font-size="27">'+v.item+'</text></svg></div>'
}
function newSource(){return {mix:[]}}
function questionForTurn(p=players[0],number=turn,other=null){
 const boss=p.bossDue;
 p.bossDue=false;
 const tier=boss?2:p.tier;
 if(course==='mix'&&!source.mix.length)source.mix=shuffle(mainKeys);
 const k=course==='mix'?source.mix.pop():course;
 const q=drawClassCard(trackMode||k,p.grade??grade,tier);
 q.boss=boss;q.tier=tier;q.skill=q.skill||q.title;
 q.reason=q.reasonText||pick(q.explain);q.clue=pick(q.hints);
 if(other&&q.opts.indexOf(q.correct)===other.opts.indexOf(other.correct))q.opts.push(q.opts.shift());
 return q
}
