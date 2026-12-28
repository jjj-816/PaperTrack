export function art(){
let seed=91,r=()=>((seed=seed*16807%2147483647)/2147483647),a=''
for(let j=0;j<5;j++){
let d='',trees=''
for(let x=0;x<=804;x+=3){
let y=150+j*22-x*.104+Math.sin(x/53+j*2)*21+Math.sin(x/23+j)*7+Math.sin(x/9)*2+r()*4
if(j===4)y=228-(x-470)*.25+9*Math.sin(x/40)
d+=`${x?'L':'M'}${x} ${y}`
if(j>=3&&x>350&&r()<.6){let h=(4+r()*18)*(j-2);trees+=`<path d="M${x} ${y+4}l${-h*.16} 0 ${h*.1} ${-h*.44}h${-h*.05}l${h*.11} ${-h*.56} ${h*.11} ${h*.56}h${-h*.05}l${h*.1} ${h*.44}z"/>`}
}
a+=`<g fill="${['#c2ddd0','#a6ccbc','#85b7a6','#559483','#246b60'][j]}">${trees}<path d="${d}V230H0Z"/></g>`
}
return `<svg class="art" preserveAspectRatio="none" viewBox="0 0 800 220"><defs><linearGradient id="fade"><stop stop-color="#e5f3ec"/><stop offset="1" stop-color="#e5f3ec" stop-opacity="0"/></linearGradient><linearGradient id="sky" x2="0" y2="1"><stop stop-color="#d7ece5"/><stop offset=".6" stop-color="#faf6e3"/></linearGradient></defs><path fill="url(#sky)" d="M0 0H800V220H0z"/><circle cx="525" cy="69" r="36" fill="#f6ce93"/>${a}<path fill="url(#fade)" d="M0 0H595V220H0z"/><g stroke="#3d7066" stroke-width="1.6" fill="none"><path d="M406 57q7-2 12 4 4-8 12-8M438 42q5-1 9 3 3-6 8-6M455 64q4-1 7 2 2-5 6-5"/></g></svg>`
}
