function buddy(motion=''){
 return '<svg class="buddy '+motion+'" viewBox="0 0 240 204" aria-hidden="true"><g fill="#0f4264" stroke="#102f51" stroke-width="6" stroke-linejoin="round"><path class="wing leftwing" d="M73 117Q19 97 10 67Q-4 121 51 153Z"/><path class="wing rightwing" d="M167 117Q221 97 230 67Q244 121 189 153Z"/><ellipse cx="120" cy="126" rx="74" ry="65"/><ellipse cx="120" cy="139" rx="54" ry="53" fill="#fef7dc"/><path fill="#ffb225" d="M95 179q-26-2-28 16h39zM145 179q26-2 28 16h-39z"/><path d="M120 22Q80 9 63 31L40 13L47 62Q18 126 120 155Q222 126 193 62L200 13L177 31Q160 9 120 22Z" fill="#1278a2"/><path d="M120 25Q144 7 160 17L132 44Z" fill="#37ceba"/><g fill="#ffc437"><circle cx="84" cy="82" r="45"/><circle cx="156" cy="82" r="45"/></g><g fill="white" stroke-width="3"><circle cx="84" cy="82" r="35"/><circle cx="156" cy="82" r="35"/></g><g class="eyes" stroke="none"><ellipse cx="92" cy="82" rx="15" ry="21"/><ellipse cx="148" cy="82" rx="15" ry="21"/><circle cx="87" cy="73" r="6" fill="white"/><circle cx="143" cy="73" r="6" fill="white"/></g><path d="M101 111Q120 98 139 111L120 135Z" fill="#ff9b33" stroke-width="4"/><path d="M67 129Q120 158 173 129L167 151Q120 177 73 151Z" fill="#ff4948"/><path d="M153 160l36 25 4-21-29-20z" fill="#ff4948"/></g></svg>'
}
function clap(){
 if(!sound||!ac)return;
 const ctx=ac,b=ctx.createBuffer(1,Math.floor(ctx.sampleRate*1.3),ctx.sampleRate),out=b.getChannelData(0);
 for(let j=0;j<48;j++){
   let start=Math.floor((Math.random()*.97)*ctx.sampleRate),prev=0;
   for(let i=0;i<ctx.sampleRate*.078;i++){const n=Math.random()*2-1;out[start+i]+=(n-prev)*.064*Math.exp(-i/(ctx.sampleRate*.016));prev=n}
 }
 const src=ctx.createBufferSource(),f=ctx.createBiquadFilter();f.type='bandpass';f.frequency.value=1250;f.Q.value=.67;
 src.buffer=b;src.connect(f);f.connect(ctx.destination);src.start(ctx.currentTime+.1)
}
function cheer(){
 tone('end');clap();
 for(let i=0;i<42;i++){
   const f=document.createElement('i');f.className='confetti';f.style.cssText='left:'+Math.random()*98+'%;animation-delay:'+Math.random()+'s;background:'+pick(['#ffd92b','#04dac8','#ff593d','#e68aff']);$('main').append(f);f.onanimationend=()=>f.remove()
 }
}
function wordImage(v){
 const {prompt,k}=v.card;
 if(k==='jawa'&&javaneseText(prompt))return aksaraCard(prompt);
 const size=prompt.length>76?'small':prompt.length>35?'mid':'big';
 if(stage==='done'||stage==='waiting')return '<div class="wordpic '+size+' '+k+'"><div class="bubble">'+prompt+'</div></div>';
 const lines=prompt.split('\n');
 let layout='story',words=prompt;
 if(lines.length>1&&lines.every(s=>/^\d+\. /.test(s))){
   layout='clues';
   words=lines.map((line,i)=>'<div class="clueRow"><b>'+(i+1)+'</b><span>'+line.replace(/^\d+\. /,'')+'</span></div>').join('')
 }else if(lines.length===5&&lines[1].includes('→')){
   layout='trial';
   const rows=lines.slice(1).map(line=>line.trim().split(/\s+/));
   words='<strong>'+lines[0].split(' • ')[0]+'</strong><table><thead><tr><th>Uji</th><th>Awal</th><th>Akhir</th></tr></thead><tbody>'+
    rows.map(([name,a,,b])=>'<tr><th>'+name+'</th><td>'+a+'</td><td>'+b+'</td></tr>').join('')+'</tbody></table>'
 }else if(k==='math'&&/^[\d\s×−+()·?]+$/.test(prompt))layout='sum';
 return '<div class="wordpic '+size+' '+k+' '+layout+'">'+cardSky()+'<div class="bubble">'+words+'</div><div class="little">'+buddy()+'</div></div>'
}
function uniqueArt(o,tag){
 return media(o).replaceAll('id="coast"','id="coast'+tag+'"').replaceAll('href="#coast"','href="#coast'+tag+'"').replaceAll('waterlines','waterlines'+tag)
}
