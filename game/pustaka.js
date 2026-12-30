// The reference pages are available before a round. They share the same
// font and examples that are used on the quiz cards and the final report.
const pepakIcons=['📖','ꦧꦸ','💬','🎭','🌿','🎵'];
let pepakPage=0;
function pepakMenu(){
 const caption=duel?'Duel 2 Pemain':'Kelas '+grade;
 return '<div class="pepakLead"><span lang="jv" class="carakan">ꦧꦱꦗꦮ</span><b>'+caption+' · Pilih materi</b></div>'+
 '<div class="catalog babList">'+pepakChapters.map(([id,title,subtitle,n],j)=>
  '<button class="course bab'+j+'" id="bab'+j+'"><i aria-hidden="true">'+pepakIcons[j]+'</i><span><b>'+title+'</b><small>'+subtitle+'</small></span></button>').join('')+
 '</div><button id="readPepak" class="pepakLink">'+icon('book')+' Buka ringkasan Pepak '+icon('next')+'</button>'
}
const pepakPages=[
 ['Sandhangan','Sandhangan mengubah bunyi aksara dasar. Coba baca contoh dengan aksara ka.',
  [['ꦏ','ka','tanpa tanda'],['ꦏꦶ','ki','wulu'],['ꦏꦸ','ku','suku'],['ꦏꦺ','ké','taling'],['ꦏꦼ','kê','pepet'],['ꦏꦺꦴ','ko','taling tarung']],
  'é seperti pada méja. ê seperti pada sêga.'],
 ['Panyigeg lan wyanjana','Perhatikan bunyi di akhir atau di tengah suku kata.',
  [['ꦏꦁ','kang','cecak'],['ꦏꦂ','kar','layar'],['ꦏꦃ','kah','wignyan'],['ꦏ꧀','k','pangkon'],['ꦏꦿ','kra','cakra'],['ꦏꦽ','krê','keret'],['ꦏꦾ','kya','pengkal']],
  'Layar menutup suku kata dengan r. Cakra menyisipkan r sebelum vokal.'],
 ['Pasangan','Pasangan menghilangkan bunyi a dari aksara sebelumnya.',
  [['ꦧꦏ꧀ꦠꦶ','bak + ti','bakti'],['ꦱꦩ꧀ꦥꦸꦤ꧀','sam + pun','sampun'],['ꦭꦶꦤ꧀ꦠꦁ','lin + tang','lintang'],['ꦏꦤ꧀ꦕ','kan + ca','kanca']],
  'Pada bakti, pasangan ta membuat ka berbunyi k. Wulu membuat ta berbunyi ti.'],
 ...[0,10].map(i=>['Pasangan '+(i+1)+'–'+(i+10),'Latihan bunyi. Bandingkan pasangan yang muncul sesudah kata pak.',
  carakan.slice(i,i+5).map((c,j)=>[c,carakan[i+j+5]].flatMap(s=>['ꦥꦏ꧀'+aksaraMap[s],'pak '+s+'a'])),
  'Baca tiap contoh dari kiri ke kanan. Huruf ka di tengah hanya berbunyi k.']),
 ['Unggah-ungguh','Saat berbicara sopan, bedakan kata untuk dirimu dan orang yang dihormati.',
  [['Ngoko','Kula','Simbah'],['mangan','nedha','dhahar'],['turu','tilem','saré'],['lunga','kesah','tindak'],['mulih','wangsul','kondur'],['tuku','tumbas','mundhut']],
  'Kula nedha. Simbah dhahar. Keduanya berarti makan.'],
 ['Silsilah Pandhawa','Di kisah wayang Jawa, Pandu dan Kunti memiliki tiga putra. Dua putra lainnya adalah anak Pandu dan Madrim.',
  [['Pandu + Kunti','Puntadewa, Bima, Arjuna'],['Pandu + Madrim','Nakula, Sadewa'],['Bima + Arimbi','Gatotkaca'],['Arjuna + Sembadra','Abimanyu'],['Abimanyu + Utari','Parikesit']],
  'Bapaké berarti ayahnya. Ibuné berarti ibunya. Putrané berarti anaknya.'],
 ['Kawruh basa','Pelajari sebutan khusus, kata searti, dan lawan kata.',
  [['Anaké sapi','Pedhèt'],['Anaké kebo','Gudèl'],['Anaké jaran','Bélo'],['Dasanama geni','Agni, dahana'],['Kosok balen gedhé','Cilik'],['Kosok balen adoh','Cedhak']],
  'Dasanama adalah nama lain. Kosok balen berarti lawan kata.'],
 ['Tembang macapat','Dalam pola macapat, angka menyatakan jumlah suku kata dan huruf menyatakan vokal terakhir.',
  [['Guru gatra','Jumlah baris per bait'],['Guru wilangan','Suku kata per baris'],['Guru lagu','Vokal terakhir tiap baris'],['Pocung','12u · 6a · 8i · 12a'],['Gambuh','7u · 10u · 12i · 8u · 8o']],
  'Pocung punya empat baris. Baris pertamanya terdiri dari 12 suku kata dan diakhiri vokal u.']
];
function pepakReference(){
 const [title,lead,rows,tip]=pepakPages[pepakPage];
 return '<div class="pepakBook"><p>'+lead+'</p><table>'+rows.map(row=>'<tr>'+row.map(s=>
  javaneseText(s)?'<td lang="jv" class="carakan">'+s+'</td>':'<td>'+s+'</td>').join('')+'</tr>').join('')+
  '</table><p>'+tip+'</p></div><div class="pepakNav"><button id="prevPage" class="pill" '+(!pepakPage?'disabled':'')+' aria-label="Halaman sebelumnya">‹</button><b>'+
  (pepakPage+1)+' / '+pepakPages.length+'</b><button id="nextPage" class="pill" '+(pepakPage===pepakPages.length-1?'disabled':'')+' aria-label="Halaman berikutnya">›</button>'+
  '<button id="closeBook" class="pill selected">Pilih materi</button></div>'
}
function wirePepak(which){
 if(which==='pepak'){
   pepakChapters.forEach((_,j)=>on('bab'+j,()=>{pepakChoice=j;dialog(duel?readyScreen():'mode')}));
   on('readPepak',()=>{pepakPage=0;dialog('pepBook')})
 }else if(which==='pepBook'){
   on('closeBook',()=>cancel());
   for(const [key,d] of [['prevPage',-1],['nextPage',1]])on(key,()=>{
     pepakPage=Math.min(pepakPages.length-1,Math.max(0,pepakPage+d));
     dialog('pepBook');focus($(key).disabled?'closeBook':key)
   })
 }
}
function aksaraCard(prompt){
 const lines=prompt.split('\n');
 return '<div class="wordpic jawa reading">'+cardSky()+'<div class="palmLeaf '+(lines.length>1?'double':'')+'">'+
   lines.map((s,j)=>'<div>'+(lines.length>1?'<b>'+(j+1)+'</b>':'')+'<span lang="jv" class="carakan">'+s.replace(/^\d+\. /,'')+'</span></div>').join('')+'</div>'+
   '<div class="little">'+buddy()+'</div></div>'
}
