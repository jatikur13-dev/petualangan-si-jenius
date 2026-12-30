
// One panoramic illustration in the background and a closer view behind
// the reading cards. The landscape is made of paths so it also works offline.
const skyIcons=[
 '<circle cx="16" cy="16" r="7"/><path d="M16 2v4m0 20v4M2 16h4m20 0h4M6 6l3 3m14 14 3 3M6 26l3-3M23 9l3-3" stroke="currentColor" stroke-width="3" stroke-linecap="round"/>',
 '<path d="M1 26 13 5l7 12 4-6 8 15H1Z"/><path d="m9 16 4-7 4 7-4-2Z" fill="#fff"/>',
 '<path d="M18 1c3 11-7 12-4 18 3-1 6-4 8-9 12 14-2 22-7 21C1 29 3 16 11 9c-1 4 1 5 2 5 3-3 4-7 5-13Z"/>',
 '<path d="M15 1q1 12 14 14-13 1-14 15Q13 16 1 15 13 13 15 1Zm11 0 1 4 4 1-4 1-1 4-1-4-4-1 4-1Z"/>'
];
function journeyBadge(){
 const j=journey;
 return '<div class="skyBadge"><svg aria-hidden="true" viewBox="0 0 32 32" fill="currentColor">'+skyIcons[j]+'</svg><strong>'+journeys[j].name+'</strong><span class="skySteps" role="img" aria-label="Tahap '+(j+1)+' dari 4">'+journeys.map((_,i)=>'<i class="'+(i<=j?'reached':'')+'"></i>').join('')+'</span></div>'
}
function landscapeArt(){
 const rng=indexRandom(4242),many=(n,render)=>Array.from({length:n},(_,i)=>render(i)).join('');
 const sparkle='M0-9Q1-1 8 0Q1 1 0 9Q-1 1-8 0Q-1-1 0-9Z';
 const stars=many(96,i=>'<path transform="translate('+Math.round(rng()*900)+' '+Math.round(30+rng()*370)+') scale('+(i%5===0?.4+rng()*.66:.1+rng()*.23).toFixed(2)+')" d="'+sparkle+'"/>');
 const flecks=many(33,()=>'<rect rx="3" x="'+Math.round(50+rng()*800)+'" y="'+Math.round(465+rng()*122)+'" width="'+Math.round(8+rng()*43)+'" height="4"/>');
 const palm='<path d="M-5 18Q17-90-5-142L2-144Q27-70 13 18Z"/>'+
 '<path d="M0-142Q-64-196-103-141l31-8-6 8 31-6-6 7Q-12-148 0-139Q-76-143-66-71l15-23-1 10 16-24 1 8Q-16-132 0-138Q-20-120-5-76L4-98l4 9 2-22 6 6Q14-126 0-142Q46-129 73-83l-2-16 13 15Q76-150 0-142Q28-166 98-145L80-161l15 4Q43-211 0-142Q15-178 54-207Q7-206 0-158Q-27-214-66-195Q-11-166 0-142Z"/>';
 const cloud='<path d="M0 23Q8 10 30 13Q45-1 61 6C75-31 124-28 135 1Q158-4 168 12Q188 6 207 23Z"/><path opacity=".55" d="M43 29h128l-68 5Z"/>';
 const clouds=[[12,101,.81],[346,42,.44],[691,70,1.16],[-45,310,1.28],[208,354,.72],[445,301,.47],[761,325,.87]].map(([x,y,s])=>'<g transform="translate('+x+' '+y+') scale('+s+')">'+cloud+'</g>').join('');
 return '<svg class="scenery" viewBox="0 0 900 600" preserveAspectRatio="none" aria-hidden="true">'+
 '<g class="constellation" fill="#fff8d8">'+stars+'<path opacity=".45" d="M46 168 87 156 126 187 171 178 203 138 250 140" fill="none" stroke="white" stroke-width="2"/><path d="M603 93l96-48-88 51-14 4zM303 229l49-29-44 32z" opacity=".72"/></g>'+
 '<g class="sunrise"><circle cx="690" cy="383" r="112" fill="#ffe5ae" opacity=".13"/><circle cx="690" cy="383" r="89" fill="#fff3bc" opacity=".2"/><circle cx="690" cy="383" r="68" fill="#fff4bb"/></g>'+
 '<g class="moonrise" fill="#ffedac"><path d="M760 289a64 64 0 1 1-74 75 60 60 0 0 0 74-75Z"/><path transform="translate(753 344) scale(1.6)" d="'+sparkle+'"/></g>'+
 '<g class="dayClouds" fill="var(--cloud)">'+clouds+'</g>'+
 '<path class="flock" d="M111 355q14-5 24 6 10-15 26-14M167 320q10-4 17 5 7-11 19-11M57 335q10-4 16 4 7-10 18-10" stroke="var(--ridge)" stroke-width="4" stroke-linecap="round" fill="none"/>'+
 '<path fill="var(--mist)" d="M0 363 31 350 83 391 130 399 187 370 233 399 323 380 428 422 516 362 569 354 614 371 692 423 751 386 776 381 852 322 900 356V520H0Z"/>'+
 '<path fill="var(--ridge)" d="M0 391L73 433 185 365 210 341H249L275 368 362 409 448 422 536 418 611 395 722 435 812 391 900 389V488H0Z"/>'+
 '<path fill="var(--mist)" opacity=".65" d="m140 397 70-56h38l27 27 63 32-84-27-20-18-15 27-3-20-28 29 7-18Z"/>'+
 '<path class="lava" fill="#ffbc54" d="m174 376 36-35h39l27 28-35-20-6 13-5-12-17 24 4-25Z"/>'+
 '<path fill="var(--hill)" d="M0 388Q30 372 61 388L119 432Q171 439 210 423T331 432Q490 477 637 422L698 409Q724 401 757 414L858 370 900 373V473H0Z"/>'+
 '<path fill="var(--water)" d="M0 455H900V600H0Z"/><path fill="var(--cloud)" opacity=".54" d="M0 456H900V460H0ZM637 468H753L667 473ZM627 480H715L675 485ZM652 493H750L683 496Z"/>'+
 '<g fill="var(--cloud)" opacity=".43">'+flecks+'</g>'+
 '<g class="sail" transform="translate(650 479)"><path d="M0 19H81L66 30H15Z" fill="#45295e"/><path fill="#fff6cb" d="M36-38V14H4Z"/><path fill="var(--sun)" d="M42-30V14H73Z"/></g>'+
 '<path fill="var(--shore)" d="M0 498Q80 474 149 524T327 574Q388 575 500 558T734 535Q817 494 900 505V600H0Z"/>'+
 '<g fill="var(--near)"><g transform="translate(55 526) rotate(-9) scale(.93)">'+palm+'</g><g transform="translate(116 557) rotate(11) scale(.53)">'+palm+'</g><g transform="translate(848 536) rotate(7) scale(-.91 .91)">'+palm+'</g>'+
 '<path d="M0 507q99-8 185 37t213 32q118-18 192-9t152-18q69-37 158-26v77H0Z"/></g></svg>'
}
function placeSky(){
 const art=landscapeArt();
 $('scene').innerHTML='<div class="skyPanorama">'+art.replace('aria-hidden="true">','aria-hidden="true"><g id="islandVista">').replace('</svg>','</g></svg>')+'</div>'
}
function cardSky(){
 return '<svg class="scenery" viewBox="0 0 900 600" preserveAspectRatio="none" aria-hidden="true"><use href="#islandVista"/></svg>'
}
