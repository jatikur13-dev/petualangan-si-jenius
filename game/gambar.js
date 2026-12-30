function mathArt(v){
 const ink='#113a61',blue='#138cec',gold='#ffca34',orange='#ef501f',aqua='#02ab9d',violet='#7952cf',white='#fffef5';
 function textM(x,y,value,size=29,color=ink,font='Lilita'){
  const w=String(value).length;
  return '<text x="'+x+'" y="'+y+'" text-anchor="middle" fill="'+color+'" font-size="'+Math.min(size,Math.floor(925/Math.max(1,w)))+'" font-weight="'+(font==='Nunito'?800:400)+'" font-family="'+font+',sans-serif">'+value+'</text>'
 }
 function rect(x,y,w,h,c,r=12,stroke='none',sw=2){
  return '<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="'+r+'" fill="'+c+'" stroke="'+stroke+'" stroke-width="'+sw+'"/>'
 }
 function line(x,y,z,w,color=ink,width=3){return '<path d="M'+x+' '+y+'L'+z+' '+w+'" fill="none" stroke="'+color+'" stroke-width="'+width+'" stroke-linecap="round"/>'}
 const row=(n,fn)=>Array.from({length:n},(_,j)=>fn(j)).join('');
 const badge=(x,y,w,label,color=ink)=>rect(x-w/2,y-22,w,46,color,22)+textM(x,y+9,label,27,white);
 const dot=(x,y,r,c)=>'<circle cx="'+x+'" cy="'+y+'" r="'+r+'" fill="'+c+'"/>';
 const bar=(x,y,w,h,n,d,c=blue,bg=gold)=>row(d,j=>rect(x+j*w/d,y,w/d-3,h,j<n?c:bg,Math.min(w/d/6,8),ink,1.6));
 const heading=s=>textM(300,52,s,32,ink);
 let art='',alt='',kind=v.kind;
 if(kind==='place'){
   const digits=String(v.n).split(''),which=digits.length-1-Math.round(Math.log10(v.k));
   art=heading('Nilai angka')+row(4,j=>{
    const x=49+j*128;
    return rect(x,108,116,152,ink,20)+rect(x,101,116,152,j===which?orange:white,20,ink,3)+textM(x+58,207,digits[j],96,j===which?white:ink)
   })+badge(300,319,215,num(v.n));
   alt='Angka '+digits[which]+' ditandai pada '+num(v.n)
 }else if(kind==='calc'){
   art=heading(v.label)+rect(38,92,524,203,'#b5d8d0',21)+rect(38,84,524,204,white,21,ink,4)+textM(300,168,v.top,63,ink)+line(86,191,514,191,'#bbdfed')+textM(300,262,v.bottom,55,violet);
   alt=[v.label,v.top,v.bottom].join(' ')
 }else if(kind==='pattern'){
   art=heading('Temukan pola')+row(5,j=>{
    const x=18+115*j;
    return rect(x,138,102,102,ink,17)+rect(x,131,102,102,j===4?gold:white,17,ink,3)+textM(x+51,199,v.row[j]||'?',44)+(j<4?'<path d="M'+(x+34)+' 119 q25-33 68 0" fill="none" stroke="'+aqua+'" stroke-width="5" stroke-dasharray="6 7"/>':'')
   });alt=v.row.join(', ')+', ?'
 }else if(kind==='dots'){
   const step=Math.min(488/v.c,292/v.r),size=step*.35;
   art=row(v.r,j=>{
    const y=178+(j-(v.r-1)/2)*step;
    return rect(300-v.c*step/2-8,y-step*.45,v.c*step+16,step*.9,white,step*.22)+row(v.c,k=>{
      const x=300+(k-(v.c-1)/2)*step;
      return dot(x,y,size,ink)+dot(x,y-1,size*.89,j%2?gold:blue)+dot(x-size*.31,y-size*.36,size*.22,white)
    })
   });alt=v.r+' baris dengan '+v.c+' kelereng per baris'
 }else if(kind==='strip'){
   art=heading(v.share?'Bagian yang dibagikan':'Satu pita utuh')+bar(44,112,515,115,v.n,v.d)+badge(300,296,288,v.share?v.share+' roti seluruhnya':v.d+' bagian sama besar');
   alt=v.n+' dari '+v.d+' bagian berwarna biru, sisanya kuning'
 }else if(kind==='fraction'){
   art=textM(300,63,v.n+'/'+v.d+'   +   '+v.m+'/'+v.k,47)+bar(60,105,480,73,v.n,v.d,blue,white)+bar(60,223,480,73,v.m,v.k,violet,white)+textM(300,212,'+',37);
   alt=v.n+'/'+v.d+' ditambah '+v.m+'/'+v.k
 }else if(kind==='money'){
   art=rect(71,30,458,305,'#90c7be',19)+rect(71,22,458,306,white,19,ink,3)+headingReceipt();
   function headingReceipt(){return badge(300,65,309,'Kios Nusantara')+textM(300,133,v.qty+' '+v.item,37,violet)+textM(300,179,rupiah(v.price)+' per '+v.item,30)+line(112,201,488,201,'#9ecbd1')+textM(300,242,'Dibayar',26)+textM(300,295,rupiah(v.pay),48,'#00775e')}
   alt=v.qty+' '+v.item+', masing-masing '+rupiah(v.price)+'. Dibayar '+rupiah(v.pay)
 }else if(['grid','rect','triangle'].includes(kind)){
   const step=Math.min(387/v.w,233/v.h),w=v.w*step,h=v.h*step,x=(600-w)/2,y=(316-h)/2;
   if(kind==='grid')art=row(v.h,j=>row(v.w,k=>rect(x+k*step,y+j*step,step,step,(k+j)%2?'#73d4fd':'#c1f3ff',0,ink,1.7)));
   if(kind==='rect')art=rect(x,y,w,h,'#a9e468',3,ink,5)+rect(x+7,y+7,w-14,h-14,'none',3,'#fcffd0',3);
   if(kind==='triangle')art='<path d="M'+x+' '+y+'v'+h+'h'+w+'Z" stroke="'+ink+'" stroke-width="5" fill="'+gold+'"/>'+rect(x,y+h-16,16,16,white,0,ink);
   const u=v.unit?' '+v.unit:'';
   art+=badge(300,y+h+41,128,v.w+u)+badge(x-54,158,96,v.h+u);
   alt=v.w+u+' mendatar, '+v.h+u+' tegak'
 }else if(kind==='graph'){
   const max=Math.max(...v.values);
   art=heading('Buku yang dipinjam')+line(45,286,555,286)+row(4,j=>{
     const x=82+j*121,h=175*v.values[j]/max;
     return rect(x,286-h,75,h,[blue,violet,orange,aqua][j],6,ink,2)+textM(x+37.5,273-h,v.values[j],31)+textM(x+37.5,325,['Senin','Selasa','Rabu','Kamis'][j],26)
   });alt='Senin hingga Kamis, '+v.values.join(', ')+' buku'
 }else if(kind==='clock'){
   const hand=(n,len,c,sw)=>line(300,143,300+len*Math.sin(Math.PI*n/30),143-len*Math.cos(Math.PI*n/30),c,sw);
   art=dot(300,143,132,ink)+dot(300,143,124,white)+row(12,i=>textM(300+102*Math.sin(Math.PI*i/6),152-102*Math.cos(Math.PI*i/6),i||12,25))+hand(v.m/12,60,orange,12)+hand(v.m,85,blue,8)+dot(300,143,8,ink)+badge(300,316,323,v.read?(v.m<720?'Pagi':'Siang'):'Mulai pukul '+hourText(v.m));
   alt='Jam menunjukkan pukul '+hourText(v.m)
 }else if(kind==='percent'){
   art=row(100,i=>rect(61+27*(i%10),45+27*Math.floor(i/10),24,24,i<v.p?blue:white,4,ink,1.1))+textM(448,162,v.p+'%',64,ink)+textM(448,220,'dari '+v.x,35);
   alt=v.p+' persen dari '+v.x
 }else if(kind==='ratio'){
   const unit=486/v.y;
   art=heading('Biru dan kuning')+bar(56,88,v.x*unit,56,v.x,v.x)+bar(56,163,v.y*unit,56,v.y,v.y,gold)+badge(300,295,205,v.x+' : '+v.y);
   alt='Biru berbanding kuning '+v.x+' banding '+v.y
 }else if(kind==='box'){
   const scale=Math.min(322/v.w,207/v.h),w=v.w*scale,h=v.h*scale,dx=12*v.l,dy=8*v.l,x=(580-w-dx)/2,y=(317-h+dy)/2;
   art=rect(x,y,w,h,'#83e2ff',0,ink,4)+'<path d="M'+x+' '+y+'l'+dx+' -'+dy+'h'+w+'l-'+dx+' '+dy+'Z" stroke="'+ink+'" stroke-width="4" fill="#fff4a4"/><path d="M'+(x+w)+' '+y+'l'+dx+' -'+dy+'v'+h+'l-'+dx+' '+dy+'Z" stroke="'+ink+'" stroke-width="4" fill="#36b0df"/>'+badge(x+w/2,y+h+35,120,v.w+' cm')+badge(x-57,y+h/2,99,v.h+' cm')+badge(x+w+dx+42,y-dy/2,95,v.l+' cm');
   alt='Panjang '+v.w+' cm, lebar '+v.l+' cm, tinggi '+v.h+' cm'
 }
 return '<div class="math-art"><svg role="img" aria-label="'+alt+'" viewBox="0 0 600 360" preserveAspectRatio="xMidYMid meet">'+art+'</svg></div>'
}
