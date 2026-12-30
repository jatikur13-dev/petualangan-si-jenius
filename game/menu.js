let duel=false,course='geo',trackMode='',mode='belajar',turn=0,players=[],source,baseQ,pausedAt=0,feedbackDue=0,grade=5,viewPlayer=0,prev='guide',lost='';
const modes={lan:{label:'Duel 2 HP',seconds:120},belajar:{label:'Belajar',seconds:300},easy:{label:'Mudah',seconds:180},medium:{label:'Sedang',seconds:120},hard:{label:'Sulit',seconds:60},survival:{label:'Survival',seconds:0},duel:{label:'Duel',seconds:120}};
const currentMode=()=>mode;
const subject=()=>trackMode==='map'?'Peta interaktif':trackMode==='daily'?'Misi sehari-hari':courses[course][0]+(['math','mix'].includes(course)?' • Kelas '+grade:'');
const challenge=()=>['easy','medium','hard'].includes(mode);
const levelNames=['Dasar','Terampil','Mahir'];
function status(){
 const n=connected.length;
 $('device').innerHTML=icon('pad')+(n?n+' stik terdeteksi':native?'Sambungkan stik':'Keyboard & stik')+
  (native||n?'<span class="padKeys"><kbd>✚</kbd> Gerak <kbd>A / ✕</kbd> Pilih <kbd>B / ○</kbd> Kembali'+(native?' <kbd>View</kbd> Layar penuh':'')+'</span>':'');
 if(modal==='ready'&&$('joinNote'))lobbyStatus()
}
function home(){
 soloSeat=0;unpair();
 if(room)leaveRoom();
 closeDialog(false);scene('home');players=[];source=null;baseQ=null;turn=0;lost='';duel=false;trackMode='';tools();status();
 $('location').innerHTML=icon('pin')+'Raja Ampat, Papua Barat Daya';
 $('main').innerHTML='<div class="home"><h1 class="logo">'+$('logo').innerHTML+'</h1><div class="actions"><div class="subjects">'+button('solo','Main Sendiri','play','primary')+button('duel','Duel 2 Pemain','pad','primary math-btn')+'</div>'+'<div class="learnRow">'+button('guide','Cara Main','book','secondary')+button('practice','Latihan Stik','pad','secondary')+'</div>'+switches('pick')+'</div></div>';
 bindSwitches('pick');on('practice',()=>dialog('practice'));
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
 return '<div class="lesson">'+subject()+' • 2 menit per pemain</div>'+switches('ready')+
 '<div class="padStatus"><span id="pad0"></span><span id="pad1"></span></div>'+
 '<div id="joinNote" role="status"></div><small>R2 / RT untuk ganti mode stikmu.</small>'+
 rule('time','<b>Soal dan waktu masing-masing</b>Benar +1 detik, salah −3 detik. Beku hanya untuk jam sendiri. Saat jam teman habis, teruslah bermain! Poin terbanyak menang.')+button('launch','Mulai Duel','play','primary')+'<button id="newPads" class="text">Pasangkan ulang stik</button>'
}
function guideText(){
 return rule('pad','<b>Normal atau Alternatif?</b>Tekan R2 / RT di beranda untuk ganti mode stikmu. Normal pakai arah atau analog kiri lalu A atau ✕. Alternatif langsung pilih jawaban dengan empat tombol di kanan.'+
 '<div class="keyGuide">'+answerIds.map(j=>face(j)+' → '+letters[j]).join('&ensp;')+'</div>Di menu, A atau ✕ untuk pilih. B atau ○ untuk kembali. Start untuk jeda. View atau Select untuk layar penuh.'+(native?' Di beranda, B atau ○ untuk keluar.':''))+
 rule('play','<b>Jawab dengan A–D</b>Ketuk pilihan atau pin pada peta. Pakai arah dan Enter di PC. Jawaban benar bernilai 100 poin. Salah? Cari garis hijau dan coba lagi beberapa soal kemudian.')+
 rule('star','<b>Combo dan Boss</b>Tiap 5 benar beruntun memberi bonus 250 poin. Setelah tiap 10 jawaban benar, hadapi Boss senilai 500 poin. Soal menyesuaikan kemampuanmu.')+
 rule('time','<b>Atur waktu bermain</b>Belajar 5 menit. Tantangan menambah 1 detik jika benar dan mengurangi 3 detik jika salah. Survival berakhir setelah 3 kali salah.')+
 rule('hint','<b>Bantuan</b>R2 / RT untuk petunjuk selama bermain. LB / L1 menyisakan dua pilihan. RB / R1 membekukan waktu 5 detik. Keduanya sekali per ronde. Di kios, tekan analog kanan (R3) untuk menambah barang dan L2 / LT untuk mengurangi.')+
 rule('pad','<b>Duel satu layar</b>Kalian punya soal dan jam sendiri. Mulai dari 2 menit, benar +1 detik, salah −3 detik. Yang kehabisan waktu menunggu teman selesai. Keyboard P1 memakai A–D, H, Q, R, T dan P2 memakai 1–4, I, O, P, U.')+
 (window.Lokal?rule('pin','<b>Duel 2 HP</b>Hubungkan kedua HP ke satu Wi-Fi atau hotspot pribadi. Pemain pertama membuat ruang. Pemain kedua memilih Gabung ruang lalu memindai QR atau mengetik alamat dan PIN. Soal berbeda, waktu 2 menit tanpa jeda. Kamera hanya dipakai untuk memindai QR.'):'')+
 rule('book','<b>Rapor petualangan</b>Lihat medali, gelar, materi dan pembahasan. Gulir dengan atas dan bawah. Kiri dan kanan untuk memilih tombol.')+button('dismiss','Mengerti','ok','primary')+'<button id="refs" class="text">Sumber & kredit</button>'
}
function cancel(){
 if(modal==='pause'&&missingSeat()>=0)return;
 if(modal==='ready')unpair();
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
    const elapsed=performance.now()-pausedAt;
    for(const p of players){
      if(p.finished)continue;
      p.expires+=elapsed;
      if(p.iceUntil>pausedAt)p.iceUntil+=elapsed;
      if(p.lock)p.due+=elapsed;else p.q.opened+=elapsed
    }
    if(stage==='feedback')feedbackDue+=elapsed;
    lost=''
  }
  focus(lastFocus)
 }
}
function pause(){if(mode==='lan'&&['ask','feedback'].includes(stage)){cancel();return}if(modal==='pause')cancel();else if(!modal&&['ask','feedback'].includes(stage))dialog('pause')}
function loseFocus(){if(mode==='lan')return;if(!modal&&['ask','feedback'].includes(stage))dialog('pause')}
