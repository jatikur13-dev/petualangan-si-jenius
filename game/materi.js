const courses={
 geo:['Geografi','🌏','Jelajah Nusantara'],math:['Matematika','🧮','Angka & logika'],
 ipa:['IPA','🔬','Alam & tubuh'],en:['Bahasa Inggris','💬','Words & phrases'],
 id:['Bahasa Indonesia','📚','Kata & cerita'],sejarah:['Sejarah Indonesia','🏛️','Tokoh & peristiwa'],
 umum:['Pengetahuan Umum','💡','Seni, sains & olahraga'],mix:['Campuran','🎲','Semua pelajaran']
};
const pools={};let family;
for(const line of rawLessons.trim().split(/\r?\n/)){
 if(!line)continue;
 const [a,b,c]=line.split('|');
 if(a.startsWith('@')){family={key:a.slice(1),title:b,rows:[]};continue}
 const group=pools[family.key]??=[];
 const row={a,b,c,family,id:family.key+group.length};
 family.rows.push(row);group.push(row)
}
const mainKeys=Object.keys(courses).filter(k=>k!=='mix');
function wordPuzzle(row,tier,repeat=false){
 const {a,b,c,family:f}=row,k=f.key;
 const language=k==='en'||['Lawan kata','Persamaan kata'].includes(f.title);
 let reverse=language&&(tier>0||Math.random()<.25);
 const short=f.rows.filter(t=>t.b.length<=38);
 if(!language&&tier===2&&short.length>=5&&short.includes(row))reverse=true;
 if(repeat)reverse=!!row.flip&&(language||short.length>=5&&b.length<=38);
 const key=reverse?'b':'a',correct=row[key],prompt=reverse?a:b;
 const pool=reverse&&!language?short:f.rows;
 const data=pool.map(r=>r[key]);
 if(!reverse&&tier===0&&!language)data.push(...pools[k].map(r=>r.a));
 const text=k==='en'?(reverse?'Apa arti kata ini dalam bahasa Indonesia?':'Apa bahasa Inggrisnya?'):
 language?(f.title==='Lawan kata'?'Mana lawan katanya?':'Kata mana yang artinya sama?'):
 reverse?'Keterangan mana yang cocok?':({
  'Hari bersejarah':'Kapan peristiwa ini terjadi?','Tokoh bangsa':'Siapa tokoh yang dimaksud?','Menuju merdeka':'Siapa tokoh dalam cerita ini?', 'Jenis kalimat':'Termasuk jenis kalimat apa?',
  'Kata tanya':'Kata tanya mana yang tepat?', 'Profesi':'Apa nama pekerjaan ini?','Tata surya':'Planet apa yang dimaksud?','Jejak kerajaan':'Kerajaan apa yang dimaksud?','Olahraga':'Olahraga apa ini?'
 })[f.title]||'Mana yang cocok dengan petunjuk ini?';
 const link=k==='en'?a+' artinya '+b.toLowerCase()+'.':language?(f.title==='Lawan kata'?a+' berlawanan dengan ':a+' searti dengan ')+b.toLowerCase()+'.':a+' cocok dengan “'+b+'”.';
 const lead=correct.split(' ')[0];
 const hints=['Cari yang berawalan '+correct[0]+'.','Kata pertama pada jawaban terdiri dari '+lead.length+' karakter.'];
 const repeatText=repeat&&!reverse&&!row.wasReverse?'Petunjuk baru. '+hints[0]+' '+text:text;
 const r=qa(f.title,[repeatText],choices(correct,data),hints,[c,link],{card:{prompt,k}});
 return {...r,id:row.id,type:'lesson',course:k,explanation:[link,c],entry:row,reverse,skill:f.title,
   reasonText:language?'Coba buat kalimatmu sendiri dengan kata ini.':'Coba ceritakan kembali dengan bahasamu sendiri.'}
}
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
function mapPuzzle(c,tier){
 let trio=[c];
 for(const t of shuffle(cities))if(trio.length<4&&trio.every(b=>dist(t,b)>6.2))trio.push(t);
 if(trio.length!==4)return mapPuzzle(c,tier);
 const target=tier===2?c.site:tier===1?c.prov:c.name;
 const ask=tier===2?'Pilih pin provinsi tempat '+target+' berada.':'Sentuh pin yang menunjukkan '+target+'.';
 return {...qa('Peta interaktif',[ask],trio.map(t=>t.name),['Cari Pulau '+c.island+'.','Kota yang dituju ada di '+c.prov+'.'],[c.name+' ada di '+c.prov+'.',c.note],{trio}),id:'map'+c.i+'-'+tier,type:'mapgame',course:'geo',skill:'Mencari lokasi',target:c,explanation:[c.name+' ada di '+c.prov+', Pulau '+c.island+'.',c.site+' juga ada di provinsi ini. '+c.note]}
}
function newSource(){
 return {bags:{},mix:[],order:[],math:[],count:{},last:[],retry:[],nextMap:0}
}
// Kedua perangkat membuat pembagian yang sama dari angka ronde bersama.
function partDeck(tag,items,side,seed){
 let a=seed;
 for(const c of tag)a=(Math.imul(a,31)+c.charCodeAt(0))>>>0;
 const rnd=()=>((a=(Math.imul(1664525,a)+1013904223)>>>0)/4294967296);
 const key=x=>tag==='geophoto'||tag==='geopin'?x.subject:tag==='life0'?x%40:tag==='life2'?x%5:x;
 const groups=[...new Set(items.map(key))];
 if(groups.length<2)throw Error('Perlu dua kelompok untuk '+tag);
 const hand=new Set(shuffle(groups,rnd).filter((_,i)=>i%2===side));
 return items.filter(v=>hand.has(key(v)))
}
function takeCard(tag,items){
 if(source.side!=null&&/^(map$|geo|word|mt\d|life\d)/.test(tag)){
   const split=source.split??={};
   items=split[tag]??=partDeck(tag,items,source.side,source.seed)
 }
 const bags=source.bags;
 if(!bags[tag]?.length)bags[tag]=shuffle(items);
 return bags[tag].pop()
}
function ordinary(k,tier,schoolGrade=grade){
 const n=source.count[k]=(source.count[k]||0)+1;
 if(k==='geo'){
   if(trackMode==='map'||n%5===2)return mapPuzzle(takeCard('map',cities),tier);
   const levels=[['photo','island','pin','nature','prov'],['photo','prov','place','read','zone','direction'],['zones','read','scale','hour','direction']];
   let type=n===1&&tier<2?'photo':takeCard('types'+tier,levels[tier]);
   if(n%7===0)type=takeCard('allGeoTypes',[...new Set(bank.map(r=>r.type))]);
   const r=takeCard('geo'+type,bank.filter(t=>t.type===type));
   return {...r.make(),type:r.type,course:'geo',id:r.id,subject:r.subject,skill:null}
 }
 if(k==='math'){
   if(trackMode==='daily'||n%4===2){const kind=takeCard('life',[0,1,2]);return mathLife(kind,takeCard('life'+kind,band(0,99)),tier)}
   const levels={4:[[0,1,3,4,5],[2,6,7,8,9],[2,4,6,7,8,9]],5:[[0,1,4,7],[1,2,4,7,8,9],[3,5,6,8,9]],6:[[0,1,5,6],[1,3,4,5,7],[2,3,4,7,8,9]]};
   const t=n%5===0?takeCard('allMath',band(0,9)):takeCard('m'+tier,levels[schoolGrade][tier]);
   const i=takeCard('mt'+t,band(0,99));
   return {...makeMath(schoolGrade,t,i),course:k,mathT:t,mathN:i}
 }
 const row=takeCard('word'+k,pools[k]);
 return wordPuzzle(row,tier)
}
function retryQuestion(o,schoolGrade=grade){
 let q;
 if(o.entry)q=wordPuzzle({...o.entry,flip:!o.reverse,wasReverse:o.reverse},o.tier,true);
 else if(o.type==='daily')q=mathLife(o.lifeKind,source?.side!=null?takeCard('life'+o.lifeKind,band(0,99)):(o.lifeN+13)%100,o.tier);
 else if(o.type==='mapgame')q=mapPuzzle(o.target,(o.tier+1)%3);
 else if(o.course==='math'){
   const next=source?.side!=null?takeCard('mt'+o.mathT,band(0,99)):(o.mathN+7)%100;
   q={...makeMath(schoolGrade,o.mathT,next),course:'math',mathT:o.mathT,mathN:next}
 }else{
   q={...o,opts:shuffle(o.opts)};
   if(o.visual.trio)q.q='Pin mana yang paling '+o.subject+'? Bandingkan letak keempat ujung pin.';
   else if(o.visual.hour)q.q='Di '+o.visual.a.name+' pukul '+clock(o.visual.hour)+'. Cari waktu setempat di '+o.visual.b.name+'.';
   else if(o.visual.route)q.q='Ikuti jalur biru ke merah. Ke arah mana perjalananmu paling jauh?';
   else if(o.visual.cm)q.q='Ada '+o.visual.cm+' ruas. Setiap ruas berarti '+o.visual.step+' km. Berapa jaraknya?';
   else q.q='Coba lagi. '+o.hints[0]+' '+o.q
 }
 if(q.q===o.q&&q.visual.card?.prompt===o.visual.card?.prompt)q.q='Latihan ulang. '+q.q;
 return {...q,retry:true}
}
function questionForTurn(p=players[0],number=turn,other=null){
 let boss=p.bossDue,q;
 p.bossDue=false;
 const tier=boss?2:p.tier;
 if(!boss&&source.retry.length&&source.retry[0].due<=number)q=retryQuestion(source.retry.shift().q,p.grade);
 else{
   const k=course==='mix'?takeCard('mix',mainKeys):course;
   q=ordinary(k,tier,p.grade);
   for(let j=0;j<12&&(source.last.includes(k+q.id)||(other&&other.course===k&&other.correct===q.correct));j++)q=ordinary(k,tier,p.grade)
 }
 source.last.push(q.course+q.id);if(source.last.length>8)source.last.shift();
 q.boss=boss;q.tier=q.retry?q.tier??tier:tier;q.skill=q.skill||q.title;q.reason=q.reasonText||pick(q.explain);q.clue=pick(q.hints);
 if(other&&q.opts.indexOf(q.correct)===other.opts.indexOf(other.correct))q.opts.push(q.opts.shift());
 return q
}
