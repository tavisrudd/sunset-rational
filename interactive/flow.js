'use strict';
const PUBLIC=false;
const rows=[0,1];
const grid=document.getElementById('signs');
const buttons=[];
const sums=[];
for (let r=0;r<2;r++) {
  buttons[r]=[16,8,4,2,1].map(w=>{
    const b=document.createElement('button');
    b.onclick=()=>{rows[r]^=w; draw()};
    grid.append(b);
    return {b,w};
  });
  sums[r]=document.createElement('strong');
  grid.append(sums[r]);
}
function draw(){
  let d=0;
  for(let r=0;r<2;r++){
    sums[r].textContent=31-2*rows[r];
    for(const {b,w} of buttons[r]){
      const differs=!!((rows[0]^rows[1])&w);
      if(!r && differs)d++;
      b.classList.toggle('different',differs);
      b.textContent=(rows[r]&w?'−':'+')+w;
      b.setAttribute('aria-label','Row '+(r+1)+', '+(rows[r]&w?'negative ':'positive ')+w+'. Change sign');
    }
  }
  const pair=d===1||d===5;
  document.querySelector('output').textContent='Labels '+rows.join(' and ')+'. '+d+
    (d===1?' sign differs. ':' signs differ. ')+'The pairing is '+Number(pair)+
    (d===3?'. Opposite parity alone does not suffice.':'. It is one exactly at distances one and five.');
}
document.getElementById('three').onclick=()=>{rows[1]=rows[0]^7;draw()};
document.getElementById('opposite').onclick=()=>{rows[1]=31-rows[0];draw()};
draw();
if (PUBLIC) {
  try {
    const theme = parent.document.documentElement.dataset.theme;
    if (theme) document.documentElement.dataset.theme = theme;
  } catch {
    // An embedded standalone figure can have a cross-origin parent.
  }
  document.getElementById('proof').href = '../../read/#prop:marked-lattice';
  if (new URLSearchParams(location.search).has('embed')) {
    document.body.classList.add('embed');
    new ResizeObserver(() => parent.postMessage(
      {plateHeight: document.body.offsetHeight}, location.origin
    )).observe(document.querySelector('main'));
  }
}
