let duel=false,course='geo',trackMode='',mode='belajar',turn=0,players=[],source,baseQ,pausedAt=0,expires=0,iceUntil=0,feedbackDue=0,grade=5,viewPlayer=0,prev='guide',lost='';
const modes={lan:{label:'Duel 2 HP',seconds:120},belajar:{label:'Belajar',seconds:300},easy:{label:'Mudah',seconds:180},medium:{label:'Sedang',seconds:120},hard:{label:'Sulit',seconds:60},survival:{label:'Survival',seconds:0},duel:{label:'Duel',seconds:120}};
const currentMode=()=>mode;
const subject=()=>trackMode==='map'?'Peta interaktif':trackMode==='daily'?'Misi sehari-hari':courses[course][0]+(['math','mix'].includes(course)?' • Kelas '+grade:'');
const challenge=()=>['easy','medium','hard'].includes(mode);
const levelNames=['Dasar','Terampil','Mahir'];
function status(){
 const n=connected.length;
 $('device').innerHTML=icon('pad')+(n?n+' stik siap':native?'Sambungkan stik':'Keyboard & stik')+
  (native||n?'<span class="padKeys"><kbd>✚</kbd> Gerak <kbd>A</kbd> Pilih <kbd>B</kbd> Kembali'+(native?' <kbd>View</kbd> Layar penuh':'')+'</span>':'');
 for(let i=0;i<2;i++)if($('pad'+i))$('pad'+i).textContent=slots[i]!=null&&connected.includes(slots[i])?'Stik '+(i+1)+' siap':'Tekan A di stik '+(i+1)
}
function home(){
 if(room)leaveRoom();
 closeDialog(false);scene('home');players=[];source=null;baseQ=null;turn=0;lost='';duel=false;trackMode='';tools();status();
 $('location').innerHTML=icon('pin')+'Raja Ampat, Papua Barat Daya';
 $('main').innerHTML='<div class="home"><h1 class="logo">'+$('logo').innerHTML+'</h1><div class="actions"><div class="subjects">'+button('solo','Main Sendiri','play','primary')+button('duel','Duel 2 Pemain','pad','primary math-btn')+'</div>'+button('guide','Cara Main','book','secondary')+'</div></div>';
 on('solo',()=>{duel=false;dialog('courses')});on('duel',()=>{duel=true;dialog(window.Lokal?'netPick':'courses')});on('guide',()=>dialog('guide'));focus('solo')
}
function pickCourse(k){
 trackMode=['map','daily'].includes(k)?k:'';
 course=k==='map'?'geo':k==='daily'?'math':k;
 dialog(!trackMode&&['math','mix'].includes(course)?'class':duel?readyScreen():'mode')
}
function gallery(){
 return '<div class="catalog">'+Object.entries({...courses,map:['Peta interaktif','📍','Sentuh pin di peta'],daily:['Misi sehari-hari','🛍️','Belanja, jam, panjang']}).map(([k,[name,ic,sub]])=>'<button class="course '+k+'" data-course="'+k+'" id="go-'+k+'"><i>'+ic+'</i><span><b>'+name+'</b><small>'+sub+'</small></span></button>').join('')+'</div>'
}
function lobby(){
 return '<div class="lesson">'+subject()+' • 2 menit</div><div class="pads">'+[0,1].map(i=>'<div>'+icon('pad')+'Pemain '+(i+1)+'<strong id="pad'+i+'"></strong><small>'+(i?'Tombol 1–5':'Tombol A–E')+'</small></div>').join('')+'</div>'+
  rule('pad','<b>Dua stik, dua sisi layar</b>Pakai arah atau analog untuk memilih dan A untuk menjawab. X memberi petunjuk, LB untuk 50:50, RB membekukan waktu. Tekan Start untuk jeda.')+
 rule('star','Soal kalian berbeda. Jawab tanpa menunggu lawan. Poin tertinggi menang. Bisa juga pakai keyboard atau sentuh layar.')+button('launch','Mulai Duel','play','primary')
}
function guideText(){
 return (native?rule('pad','<b>Main dengan stik</b>Arah atau analog kiri untuk bergerak. A memilih, B kembali. Start menjeda atau melanjutkan permainan. View atau Select mengubah layar penuh. Di beranda, tekan B untuk keluar. Di kios, Y menambah dan LT mengurangi barang.'):'')+
 rule('play','<b>Jawab dengan A–E</b>Ketuk pilihan atau pin pada peta. Pakai arah dan Enter di PC. Jawaban benar bernilai 100 poin. Salah? Cari garis hijau dan coba lagi beberapa soal kemudian.')+
 rule('star','<b>Combo dan Boss</b>Tiap 5 benar beruntun memberi bonus 250 poin. Setelah tiap 10 jawaban benar, hadapi Boss senilai 500 poin. Soal menyesuaikan kemampuanmu.')+
 rule('time','<b>Atur waktu bermain</b>Belajar 5 menit. Tantangan menambah 1 detik jika benar dan mengurangi 3 detik jika salah. Survival berakhir setelah 3 kali salah.')+
 rule('hint','<b>Bantuan sekali per ronde</b>50:50 menyisakan dua pilihan. Bekukan waktu 5 detik. Petunjuk boleh dipakai di tiap soal. Di kios, tambah barang dengan +, tombol Y, atau T dan U di keyboard.')+
 rule('pad','<b>Stik dan keyboard</b>A untuk menjawab, X petunjuk, LB untuk 50:50, RB untuk waktu beku, Start untuk jeda. Keyboard solo memakai A–E atau 1–5, H, Q, R dan Esc. Saat duel satu layar, pemain kedua memakai 1–5, I, O, P. Waktu beku berlaku untuk keduanya.')+
 (window.Lokal?rule('pin','<b>Duel 2 HP</b>Hubungkan kedua HP ke satu Wi-Fi atau hotspot pribadi. Pemain pertama membuat ruang. Pemain kedua memilih Gabung ruang lalu memindai QR atau mengetik alamat dan PIN. Soal berbeda, waktu 2 menit tanpa jeda. Kamera hanya dipakai untuk memindai QR.'):'')+
 rule('book','<b>Rapor petualangan</b>Lihat medali, gelar, materi dan pembahasan. Gulir dengan atas dan bawah. Kiri dan kanan untuk memilih tombol.')+button('dismiss','Mengerti','ok','primary')+'<button id="refs" class="text">Sumber & kredit</button>'
}
function cancel(){
 if(modal.startsWith('net')){cancelNet();return}
 if(mode==='lan'&&['ask','feedback'].includes(stage)){if(modal)closeDialog(false);else dialog('netLeave');return}
 if(modal==='courses'&&window.Lokal&&duel){leaveRoom();dialog('netPick');return}
 if(modal==='level')dialog('mode');
 else if(['mode','ready'].includes(modal))dialog(!trackMode&&['math','mix'].includes(course)?'class':'courses');
 else if(modal==='class')dialog('courses');
 else if(modal==='refs')dialog(prev);
 else if(modal==='quit')dialog('pause');
 else if(modal)closeDialog();
 else if(['ask','feedback'].includes(stage))dialog('pause');
 else if(stage==='done')home()
}
function closeDialog(resume=true){
 if(!modal)return;
 modal='';applyMix();$('shade').hidden=true;$('popup').innerHTML='';
 ['main','top'].forEach(k=>$(k).inert=false);
 if(resume){
  if(stage==='ask'||stage==='feedback'){
    const elapsed=performance.now()-pausedAt;expires+=elapsed;
    if(iceUntil>pausedAt)iceUntil+=elapsed;
    if(stage==='ask')players.forEach(p=>{if(p.lock)p.due+=elapsed;else p.q.opened+=elapsed});else feedbackDue+=elapsed;
    lost=''
  }
  focus(lastFocus)
 }
}
function pause(){if(mode==='lan'&&['ask','feedback'].includes(stage)){cancel();return}if(modal==='pause')cancel();else if(!modal&&['ask','feedback'].includes(stage))dialog('pause')}
function loseFocus(){if(mode==='lan')return;if(!modal&&['ask','feedback'].includes(stage))dialog('pause')}
