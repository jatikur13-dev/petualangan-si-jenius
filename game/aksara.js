// Only the twenty ordinary letters, their pasangan, and sandhangan.
// Pangkon followed by a consonant is rendered as a pasangan by the font.
// A syllable exercise is labelled as such, not passed off as a dictionary word.
const carakan='h n c r k d t s w l p dh j y ny m g b th ng'.split(' ');
const aksaraMap=Object.fromEntries(carakan.map((s,i)=>[s,'ꦲꦤꦕꦫꦏꦢꦠꦱꦮꦭꦥꦝꦗꦪꦚꦩꦒꦧꦛꦔ'[i]]));
const swaraMap={a:['','tanpa sandhangan swara'],i:['ꦶ','wulu'],u:['ꦸ','suku'],'é':['ꦺ','taling'],'ê':['ꦼ','pepet'],o:['ꦺꦴ','taling tarung']};
const sigegMap={ng:['ꦁ','cecak'],r:['ꦂ','layar'],h:['ꦃ','wignyan'],n:['ꦤ꧀','na lan pangkon'],k:['ꦏ꧀','ka lan pangkon'],t:['ꦠ꧀','ta lan pangkon']};
const javaneseText=s=>/[ꦀ-꧟]/u.test(s);
function syllable(c,v){
 if(!aksaraMap[c]||!swaraMap[v]||v==='ê'&&['r','l'].includes(c))throw Error('Suku kata '+c+v);
 return aksaraMap[c]+swaraMap[v][0]
}
const pepakWords=[
 // Readable examples take priority over isolated drills.
 ['buku','ꦧꦸꦏꦸ','buku','bu + ku'],['susu','ꦱꦸꦱꦸ','susu','su + su'],
 ['siji','ꦱꦶꦗꦶ','satu','si + ji'],['sapu','ꦱꦥꦸ','sapu','sa + pu'],
 ['watu','ꦮꦠꦸ','batu','wa + tu'],['guru','ꦒꦸꦫꦸ','guru','gu + ru'],
 ['tuku','ꦠꦸꦏꦸ','membeli','tu + ku'],['turu','ꦠꦸꦫꦸ','tidur','tu + ru'],
 ['kutha','ꦏꦸꦛ','kota','ku + tha'],['kudu','ꦏꦸꦢꦸ','harus','ku + du'],
 ['pari','ꦥꦫꦶ','padi','pa + ri'],['kali','ꦏꦭꦶ','sungai','ka + li'],
 ['roti','ꦫꦺꦴꦠꦶ','roti','ro + ti'],['tali','ꦠꦭꦶ','tali','ta + li'],
 ['sapi','ꦱꦥꦶ','sapi','sa + pi'],['soto','ꦱꦺꦴꦠꦺꦴ','soto','so + to'],
 ['méja','ꦩꦺꦗ','meja','mé + ja'],['sêga','ꦱꦼꦒ','nasi','sê + ga'],
 ['sêpur','ꦱꦼꦥꦸꦂ','kereta api','sê + pur'],['pêthik','ꦥꦼꦛꦶꦏ꧀','petik','pê + thik'],
 ['kêbo','ꦏꦼꦧꦺꦴ','kerbau','kê + bo'],['gula','ꦒꦸꦭ','gula','gu + la'],
 ['sawah','ꦱꦮꦃ','sawah','sa + wah'],['bocah','ꦧꦺꦴꦕꦃ','anak','bo + cah'],
 ['gajah','ꦒꦗꦃ','gajah','ga + jah'],['sêkolah','ꦱꦼꦏꦺꦴꦭꦃ','sekolah','sê + ko + lah'],
 ['gêdhang','ꦒꦼꦝꦁ','pisang','gê + dhang'],['kucing','ꦏꦸꦕꦶꦁ','kucing','ku + cing'],
 ['gunung','ꦒꦸꦤꦸꦁ','gunung','gu + nung'],['wayang','ꦮꦪꦁ','wayang','wa + yang'],
 ['pasar','ꦥꦱꦂ','pasar','pa + sar'],['jaran','ꦗꦫꦤ꧀','kuda','ja + ran'],
 ['pitik','ꦥꦶꦠꦶꦏ꧀','ayam','pi + tik'],['bapak','ꦧꦥꦏ꧀','ayah','ba + pak'],
 ['sampun','ꦱꦩ꧀ꦥꦸꦤ꧀','sudah','sam + pun'],['sampah','ꦱꦩ꧀ꦥꦃ','sampah','sam + pah'],
 ['sambêl','ꦱꦩ꧀ꦧꦼꦭ꧀','sambal','sam + bêl'],['tandur','ꦠꦤ꧀ꦢꦸꦂ','menanam','tan + dur'],
 ['kanca','ꦏꦤ꧀ꦕ','teman','kan + ca'],['tinta','ꦠꦶꦤ꧀ꦠ','tinta','tin + ta'],
 ['pintêr','ꦥꦶꦤ꧀ꦠꦼꦂ','pandai','pin + têr'],['kêmbang','ꦏꦼꦩ꧀ꦧꦁ','bunga','kêm + bang'],
 ['lintang','ꦭꦶꦤ꧀ꦠꦁ','bintang','lin + tang'],['bukti','ꦧꦸꦏ꧀ꦠꦶ','bukti','buk + ti'],
 ['bakti','ꦧꦏ꧀ꦠꦶ','bakti','bak + ti'],['lunga','ꦭꦸꦔ','pergi','lu + nga'],
 ['banyu','ꦧꦚꦸ','air','ba + nyu'],['nyapu','ꦚꦥꦸ','menyapu','nya + pu'],
 ['jêruk','ꦗꦼꦫꦸꦏ꧀','jeruk','jê + ruk'],['kacang','ꦏꦕꦁ','kacang','ka + cang'],
 ['gêlas','ꦒꦼꦭꦱ꧀','gelas','gê + las'],['mangan','ꦩꦔꦤ꧀','makan','ma + ngan'],
 ['topi','ꦠꦺꦴꦥꦶ','topi','to + pi'],['bali','ꦧꦭꦶ','kembali','ba + li'],
 ['tulis','ꦠꦸꦭꦶꦱ꧀','tulis','tu + lis'],['wulan','ꦮꦸꦭꦤ꧀','bulan','wu + lan'],
 ['padhang','ꦥꦝꦁ','terang','pa + dhang'],['putih','ꦥꦸꦠꦶꦃ','putih','pu + tih'],
 ['klambi','ꦏ꧀ꦭꦩ꧀ꦧꦶ','baju','klam + bi'],['krama','ꦏꦿꦩ','ragam bahasa halus','kra + ma']
];


// IDs do not depend on the order of the four options or on grade.
// A question may be shared by two grades. It must still stay on the same side in a duel.
function aksaraPack(g){
 const rows=[];
 function insert(key,topic,make,cues=[]){
   rows.push({id:'jawa/aks/'+key,topic,chapter:1,kind:'maca',cues,make})
 }
 function drill(key,topic,cells,tip,explain){
   const reverse=keyHash(key+'arah')%4===0;
   const [latin,jawa]=cells[0];
   insert(key,topic,()=>prepared('jawa',topic,reverse?latin:jawa,
    reverse?'Tulisan Jawa mana yang tepat untuk bunyi ini?':'Bagaimana cara membaca tulisan ini?',
    cells.map(row=>row[reverse?1:0]),[tip,'é seperti pada méja, ê seperti pada sêga.'],
    [jawa+' diwaca “'+latin+'”.',explain]),[latin])
 }
 function select(key,items,n){
   const ordered=shuffle(items,indexRandom(keyHash(key)));
   if(n>items.length)throw Error(key+' '+items.length);
   return Array.from({length:n},(_,i)=>ordered[(i+Math.floor((g-4)*items.length/3))%items.length])
 }
 const words=pepakWords;
 for(const [i,row] of words.entries()){
   const [latin,jawa,meaning,pieces]=row;
   const similar=([s,t])=>{
     const shared=[...jawa].filter(c=>t.includes(c)).length;
     return shared*2+3*(s[0]===latin[0])+2*(s.at(-1)===latin.at(-1))-
       Math.abs(s.length-latin.length)-Math.abs(t.length-jawa.length)
   };
   const choices=shuffle(words.filter(r=>r!==row),indexRandom(keyHash(latin)))
     .sort((a,b)=>similar(b)-similar(a)).slice(0,3);
   const join=jawa.indexOf('꧀');
   const letterAt=n=>carakan.find(c=>aksaraMap[c]===jawa[n]);
   const tip=join>=0&&join<jawa.length-1?
     'Pasangan '+letterAt(join+1)+'a membuat '+letterAt(join-1)+'a berbunyi '+letterAt(join-1)+'. ':
     'Gabungkan suku katanya dari kiri ke kanan. ';
   drill('tembung'+i,'Maca tembung',[row,...choices],'Baca tiap suku kata dari kiri ke kanan.',
     tip+pieces+' menjadi '+latin+(meaning===latin?'':', artinya '+meaning)+'.')
 }
 const vowels=Object.keys(swaraMap);
 const endingKeys=Object.keys(sigegMap);
 function alternatives(keys,key){
   const i=keys.indexOf(key);
   return [key,keys[(i+1)%keys.length],keys[(i+keys.length-1)%keys.length],keys[(i+2)%keys.length]]
 }
 const open=[],closed=[];
 for(const c of carakan){
   const allowed=vowels.filter(v=>v!=='ê'||!['r','l'].includes(c));
   for(const v of allowed){
    if(v!=='a')open.push([c,v,allowed]);
    for(const last of endingKeys)closed.push([c,v,last])
   }
 }
 for(const [c,v,allowed] of open){
   const list=alternatives(allowed,v).map(x=>[c+x,syllable(c,x)]);
   drill('swara-'+c+v,'Sandhangan swara',list,'Perhatikan tanda vokal pada huruf dasarnya.',
    'Aksara '+c+'a diberi '+swaraMap[v][1]+'. Bunyi a berubah menjadi '+v+'.')
 }
 for(const [c,v,last] of select('tutup',closed,[370,320,275][g-4])){
   const list=alternatives(endingKeys,last).map(x=>[c+v+x,syllable(c,v)+sigegMap[x][0]]);
   drill('sigeg-'+c+v+last,'Panyigeg wanda',list,'Lihat tanda penutup suku kata. Cecak untuk ng, layar untuk r, dan wignyan untuk h.',
     'Awalnya '+c+v+'. Tanda '+sigegMap[last][1]+' menambahkan bunyi akhir '+last+'.')
 }
 for(const c of ['k','g','p','b','t','d','m','s','w','n']){
   const group=[['ra','ꦿ','cakra'],['rê','ꦽ','keret'],['ya','ꦾ','pengkal'],['ri','ꦿꦶ','cakra dan wulu'],['ru','ꦿꦸ','cakra dan suku']];
   for(const [end,,mark] of group){
     const list=alternatives(group.map(t=>t[0]),end).map(x=>[c+x,aksaraMap[c]+group.find(t=>t[0]===x)[1]]);
     drill('sisip-'+c+end,'Sandhangan wyanjana',list,'Cakra menyisipkan r, keret memberi bunyi rê, pengkal menyisipkan y.',
      'Aksara '+c+'a dengan '+mark+' dibaca '+c+end+'.')
   }
 }
 // Use a word boundary to practise every pasangan, including ra and ya.
 for(const c of carakan){
   const list=alternatives(carakan,c).map(x=>['pak '+x+'a','ꦥꦏ꧀'+aksaraMap[x]]);
   drill('bentuk-'+c,'Rupa pasangan • latihan bunyi',list,
     'Bagian depan selalu berbunyi pak. Cari pasangan yang menyambungnya.',
     'Pa bertemu ka menjadi paka. Pasangan '+c+'a mematikan vokal a pada ka. Hasilnya pak '+c+'a.')
 }
 // Pairs of actual words, kept separate so a final pangkon cannot join the next word.
 const count=[445,375,305][g-4];
 for(const [a,b] of select('rong-tembung',chooseSet(words,2),count)){
   const id='loro-'+a[0]+'-'+b[0];
   const [x,y]=shuffle([a,b],indexRandom(keyHash(id)));
   const rest=shuffle(words.filter(t=>t!==a&&t!==b),indexRandom(keyHash(id+'o')));
   insert(id,'Rong tembung',()=>prepared('jawa','Rong tembung',indexedLines([x[1],y[1]]),
     'Apa bacaan nomor 1 dan 2 secara berurutan?',
     [[x,y],[y,x],[x,rest[0]],[rest[1],y]].map(([f,s])=>f[0]+' • '+s[0]),
     'Baca nomor 1 sampai selesai. Lalu periksa tulisan nomor 2.',
     [x,y].map(r=>r[1]+' = '+r[3]+' → '+r[0]+(r[0]===r[2]?'':' ('+r[2]+')')+'.')),[a[0],b[0]])
 }
 // These are sound patterns, not vocabulary. The medial consonant has no vowel.
 const joins=[];
 const first=['ka','ba','sa','ta','ma','pa','ga','wa','ja','la','da','na','ra','pi','bu','tu','si','ki','gu','li','su','mu','pu','di','ku'];
 for(const stem of first)for(const [stop,next] of [['n','d'],['n','t'],['m','b'],['m','p'],['n','c'],['n','j'],['k','t'],['k','s'],['s','t'],['n','dh'],['n','th'],['s','p']]){
   for(const v of ['a','i','u','é','o'])joins.push([stem,stop,next,v])
 }
 const seen=new Set([...words.map(w=>w[1]),...carakan.map(c=>'ꦥꦏ꧀'+aksaraMap[c])]);
 const base=(stem,stop)=>syllable(stem[0],stem[1])+aksaraMap[stop]+'꧀';
 const possible=joins.filter(([s,f,n,v])=>!seen.has(base(s,f)+syllable(n,v)));
 for(const [stem,stop,next,v] of select('pasangan',possible,1600-rows.length)){
   const front=base(stem,stop),latin=stem+stop+next+v;
   const list=alternatives(['a','i','u','é','o'],v).map(x=>[stem+stop+next+x,front+syllable(next,x)]);
   const alt=next==='b'?'p':next==='d'?'t':next==='t'?'d':next==='p'?'b':next==='j'?'c':next==='c'?'j':next==='dh'?'th':next==='th'?'dh':'t';
   list[2]=[stem+stop+alt+v,front+syllable(alt,v)];
   list[3]=[stem+stop+'a'+next+v,front.slice(0,-1)+syllable(next,v)];
   drill('pas-'+latin,'Pasangan • latihan bunyi',list,'Pasangan mematikan vokal a pada huruf tepat sebelumnya. Coba gabungkan bunyinya.',
     'Pasangan '+next+'a membuat '+stop+'a hanya berbunyi '+stop+'. Baca '+stem+stop+' lalu '+next+v+'.')
 }
 return rows
}
