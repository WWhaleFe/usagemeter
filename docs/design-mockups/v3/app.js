{
const $=i=>document.getElementById(i), clone=o=>JSON.parse(JSON.stringify(o)), clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const KEY='um3-mock-4', still=matchMedia('(prefers-reduced-motion:reduce)').matches;
let saved={}; try{saved=JSON.parse(localStorage.getItem(KEY))||{}}catch{}
const S={...DEF,...saved.S}; let L=saved.L||clone(LAYOUTS.base), order=saved.order||['claude','gemini','codex','grok'];
const show=saved.show||{};
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify({S,L,order,show}))}catch{}};
const stage=$('stage'), box=$('box'), win=$('win');
const IC={gear:'<circle cx="12" cy="12" r="3"/><path d="M10.37 5.19L10.55 2.31L13.45 2.31L13.63 5.19L15.66 6.03L17.83 4.12L19.88 6.17L17.97 8.34L18.81 10.37L21.69 10.55L21.69 13.45L18.81 13.63L17.97 15.66L19.88 17.83L17.83 19.88L15.66 17.97L13.63 18.81L13.45 21.69L10.55 21.69L10.37 18.81L8.34 17.97L6.17 19.88L4.12 17.83L6.03 15.66L5.19 13.63L2.31 13.45L2.31 10.55L5.19 10.37L6.03 8.34L4.12 6.17L6.17 4.12L8.34 6.03z"/>',pin:'<path d="M9 4h6l-1 6 3 3H7l3-3zM12 13v7"/>',re:'<path d="M20 11a8 8 0 1 0-2 6M20 5v6h-6"/>',bar:'<path d="M5 20v-8M12 20V5M19 20v-5"/>',list:'<path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01"/>',line:'<rect x="4" y="5" width="16" height="14" rx="2"/><path d="M4 9h16" stroke-width="3"/>',x:'<path d="M5 5l14 14M19 5L5 19"/>'};
const ic=n=>`<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${IC[n]}</svg>`;
const os=()=>stage.dataset.os, scene=()=>$('scene').value;

/* 데이터 */
const used=(a,i)=>{ if(scene()==='tight'){ if(a==='codex'&&!i)return 96; if(a==='claude'&&!i)return 82 } return AIS[a].items[i][1] };
const failed=a=>scene()==='fail'&&a==='gemini';
const val=u=>S.fill==='remain'?100-u:u;
const hex=c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16)), mix=(c,d,t)=>'#'+hex(c).map((v,i)=>Math.round(v+(hex(d)[i]-v)*t).toString(16).padStart(2,'0')).join(''), lum=c=>{const[x,y,z]=hex(c);return(x*.3+y*.59+z*.11)/255};
const baseC=(a,o=S)=>o.ringColor==='ai'?(o.ac[a]||AIS[a].c):o.color;
const tone=(a,u,o=S,c)=>o.warn&&u>=90?o.w90:o.warn&&u>=75?o.w75:c||baseC(a,o);
function subC(a,n,o=S){ // 메인 색에서 n번째 보조 고리 색을 만든다
  const c=baseC(a,o),t=o.subAmt/100; if(o.subMode==='custom')return n===1?o.sub1:o.sub2; if(o.subMode==='same')return c;
  let m=o.subMode; if(m==='light'&&lum(c)>.85)m='dark'; // 흰색은 더 연해질 수 없어 진한 쪽으로 바꾼다
  return mix(c,m==='light'?'#ffffff':'#000000',Math.min(.82,t*(n===1?1:1.45)));
}
const hoursLeft=t=>(+(t.match(/(\d+)일/)||[])[1]||0)*24+(+(t.match(/(\d+)시간/)||[])[1]||0)+(+(t.match(/(\d+)분/)||[])[1]||0)/60;
function ringPlan(a,o=S){ // 바깥에서 안쪽 순서의 고리 목록
  let ix={both:[0,1],'5h':[0],wk:[1],all:[0,1,2]}[o.rings].filter(i=>AIS[a].items[i]);
  const main=o.main==='wk'&&ix.includes(1)?1:ix[0],subs=ix.filter(i=>i!==main); let n=0;
  const L=[main,...subs].map(i=>{const u=used(a,i),isM=i===main;if(!isM)n++;return{i,u,main:isM,c:isM?tone(a,u,o):o.warnSub?tone(a,u,o,subC(a,n,o)):subC(a,n,o)}});
  return{main,list:o.mainPos==='in'&&o.ov!=='over'?[...L.slice(1),L[0]]:L};
}
function ring(a,sz,o=S,need=0){ // need: 가운데 글자를 12px로 넣는 데 필요한 안쪽 반지름
  const f=failed(a),{main,list}=ringPlan(a,o),m=sz/2,k=sz/54,over=o.ov==='over'; let q=1,rs;
  for(;;){ let r=m-.5; rs=list.map(x=>{const w=(x.main?o.th:o.th*o.thSub/100)*k*q; if(over)return{...x,w,r:m-.5-o.th*k*q/2}; const e={...x,w,r:r-w/2}; r-=w+(o.ov==='touch'?0:2*k*(need?q:1)); return e});
    const last=rs.at(-1),free=over?m-.5-o.th*k*q:last.r-last.w/2; if(free>=Math.max(12*k,need)||q<.3){rs.free=free;break} q-=.05 }
  const sw=o.shape==='gauge'?.75:1,N=12,rot=o.shape==='gauge'?135:-90,seg=o.shape==='seg';
  const dash=v=>{ if(seg){const on=Math.round(v/100*N);return on?Array(on).fill(`${100/N-2.2} 2.2`).join(' ')+' 0 1000':'0 1000'} return `${v*sw} 1000`};
  const cap=o.cap==='round'&&!seg?'round':'butt',el=(x,v,c)=>`<circle cx="${m}" cy="${m}" r="${x.r.toFixed(2)}" pathLength="100" stroke="${c}" stroke-width="${x.w.toFixed(2)}" stroke-linecap="${cap}" stroke-dasharray="${dash(v)}"/>`;
  let g=rs.map((x,i)=>(o.rtrack&&!(over&&i)?el(x,100,'var(--trk,#313338)'):'')+(f||val(x.u)<=0?'':el(x,val(x.u),x.c==='#ffffff'?'var(--b1,#fff)':x.c))).join('');
  if(f)g=rs.filter((x,i)=>!(over&&i)).map(x=>`<circle cx="${m}" cy="${m}" r="${x.r}" pathLength="100" stroke="#4b4e55" stroke-width="${x.w}" stroke-dasharray="3 5"/>`).join('');
  if(o.pace&&!f){const x=rs.find(x=>x.main),el2=Math.min(1,hoursLeft(AIS[a].items[main][2])/(main?168:5)),v=o.fill==='remain'?el2:1-el2,t=v*sw*2*Math.PI,c=Math.cos(t),d=Math.sin(t),r1=x.r-x.w/2-1.2*k,r2=x.r+x.w/2+.5;
    g+=`<path d="M${m+c*r1} ${m+d*r1}L${m+c*r2} ${m+d*r2}" stroke="#000" stroke-width="${4*k}"/><path d="M${m+c*r1} ${m+d*r1}L${m+c*r2} ${m+d*r2}" stroke="#fff" stroke-width="${1.7*k}"/>`}
  const u=used(a,main),t=o.center==='none'?'':o.center==='num'||f?(f?'-':val(u)):AIS[a].items[main][2].replace(/일 .*/,'일').replace('시간 ',':').replace('분','').replace(/^(\d+)$/,'0:$1').replace(/:(\d)$/,':0$1');
  const fs=need?Math.max(12,Math.min(sz*(o.center==='time'?.22:.28),rs.free*(o.center==='time'?.72:1.05))):Math.min(sz*(o.center==='time'?.22:.28),rs.free*(o.center==='time'?.72:1.05));
  return `<svg class="rg" width="${sz}" height="${sz}" viewBox="0 0 ${sz} ${sz}" role="img" aria-label="${AIS[a].n} ${f?'읽기 실패':rs.map(x=>`${AIS[a].items[x.i][0]} ${val(x.u)}%`).join(', ')}"><g transform="${o.dir==='ccw'?`translate(${sz} 0) scale(-1 1) `:''}rotate(${rot} ${m} ${m})">${g}</g><text x="${m}" y="${(m+fs*.36).toFixed(1)}" font-size="${fs.toFixed(1)}">${t}</text></svg>`;
}
const urgent=()=>order.filter(a=>!failed(a)).sort((a,b)=>used(b,0)-used(a,0))[0];
function chart(w,h,wide){
  const a=urgent(), H=+S.chartH, end=val(used(a,0)), pts=[];
  for(let i=0;i<=48;i++){const back=(48-i)/48, ph=((back*H/5)%1), base=used(a,0)*(1-ph)*(back<.2?1:.55+.4*Math.sin(i*1.700)**2); pts.push([i/48*w,(1-(S.fill==='remain'?100-base:base)/100)*h])}
  pts[48][1]=(1-end/100)*h;
  return `<small>${AIS[a].n}${wide?` ${H}시간`:''}</small><svg viewBox="0 -2 ${w} ${h+4}" preserveAspectRatio="none" aria-hidden="true"><path d="M0 ${h}H${w}M0 ${h/2}H${w}" stroke="var(--trk,#313338)"/><path d="M${pts.map(p=>p.map(n=>n.toFixed(1)).join(' ')).join('L')}" fill="none" stroke="${tone(a,used(a,0)).replace('#ffffff','var(--b1,#fff)')}" stroke-width="2" stroke-linejoin="round"/></svg>`;
}

/* ── 상자 내용 ── */
const G=8,PX=14,PT=12,HD=36;
// 고리 크기: 칸 너비, 칸 높이, 기본 고리, 이름을 뺀 고리, 넓은 칸, 세로로 긴 칸. 고리를 줄이면 칸과 상자도 같이 줄어든다
const SIZES={m:[76,80,54,64,60,70],s:[64,68,44,52,48,58],xs:[56,56,36,44,40,48]}; let CW,CH,SX,SY,RZ;
function metric(){[CW,CH,...RZ]=SIZES[S.ringSize]||SIZES.m;SX=CW+G;SY=CH+G;stage.dataset.rs=S.ringSize} metric();
let view='glance',pinned=false,edit=null,toastAi=null,hist=[],infoK='h',popup=null;
const kind=p=>p.length>1?'c':(p==='t'||p==='b')?'h':'v';
const WN={chart:'사용 추이',reset:'다음 초기화',pace:'소진 예상',tokens:'오늘 토큰',tools:'단추 묶음'};
const px=n=>n*SX-G, py=n=>n*SY-G;

function detailSize(k){
  const rows=a=>AIS[a].items.filter((_,i)=>show[a+i+'0']!==false).length, hh=a=>28+rows(a)*34;
  if(k==='v')return [240,HD+8+order.reduce((s,a)=>s+hh(a)+8,0)+8];
  return [400,HD+8+Math.max(hh(order[0]),hh(order[1]))+12+Math.max(hh(order[2]),hh(order[3]))+12];
}
function inner(t,a,cw,ch){
  const nd=S.ringSize==='m'||S.center==='none'?0:S.center==='time'?14.2:11.8;
  const W=px(cw),H=py(ch);
  if(t==='ring'){const wide=cw>1&&ch===1,time=AIS[a].items[ringPlan(a).main][2],nm=AIS[a].n;
    if(wide)return['ring wide',ring(a,RZ[2],S,nd)+`<dl><b>${nm}</b>5시간 ${AIS[a].items[0][2]}<br>주간 ${val(used(a,1))}%</dl>`];
    const f=failed(a)?'다시 시도 중':time,lab=S.under==='none'?'':S.under==='time'?`<span class="nm"><span class="a">${f}</span><span class="b">${nm}</span></span>`:`<span class="nm"><span class="a">${nm}</span><span class="b">${f}</span></span>`;
    return['ring',ring(a,ch>1&&cw>1?Math.min(W,H-24)-8:ch>1?RZ[3]:S.under==='none'?RZ[1]:RZ[0],S,nd)+lab]}
  if(t==='chart')return[cw>1?'ch':'ch sm',chart(W-(cw>1?24:16),H-36,cw>1)];
  if(t==='tools')return['tool',(S.header&&cur.k==='h'?[['re','새로고침','refresh'],['bar','분석 열기','analytics'],['line','테두리 선 켜고 끄기','lines'],['pin','상자 고정','pin']]:[['list','자세히 보기','detail'],['pin','상자 고정','pin'],['re','새로고침','refresh'],['gear','설정','settings']]).map(b=>`<button data-do="${b[2]}" class="${b[2]==='pin'&&pinned?'on':''}" aria-label="${b[1]}" title="${b[1]}">${ic(b[0])}</button>`).join('')];
  const u=urgent(),d={reset:['다음 초기화','초기화',AIS[u].items[0][2],AIS[u].items[0][2].replace(/시간.*/,'시간'),AIS[u].n+(cw>1?' 5시간':'')],pace:['이 속도라면','소진 예상','17:40에 소진','17:40','Claude'+(cw>1?' 5시간':'')],tokens:['오늘 토큰','오늘 토큰','4.2M','4.2M',cw>1?'어제보다 12% 적음':'어제 4.8M']}[t];
  return[cw>1?'txt':'txt sm',cw>1?`<small>${d[0]}</small><b>${d[2]}</b><small>${d[4]}</small>`:`<small>${d[1]}</small><b>${d[3]}</b><small>${d[4]}</small>`];
}
const header=(w)=>edit?`<button class="on">${{h:'위·아래 배치',v:'왼쪽·오른쪽',c:'꼭짓점'}[kind(edit)]} 편집 중</button>`:w<150?`<button class="ic ${view==='detail'?'on':''}" data-do="${view==='detail'?'glance':'detail'}" aria-label="자세히 보기" title="자세히 보기">${ic('list')}</button><span class="sp"></span><button class="ic" data-do="settings" aria-label="설정" title="설정">${ic('gear')}</button>`:`<button data-do="glance" class="${view==='glance'?'on':''}">한눈에</button><button data-do="detail" class="${view==='detail'?'on':''}">자세히</button><span class="sp"></span>${w<230?'':`<button class="ic ${pinned?'on':''}" data-do="pin" aria-label="상자 고정" title="상자 고정">${ic('pin')}</button>`}<button class="ic" data-do="settings" aria-label="설정" title="설정">${ic('gear')}</button>`;
const detail=k=>`<div class="dt" style="grid-template-columns:repeat(${k==='v'?1:2},minmax(0,1fr))">${order.map(a=>`<div><h4>${S.ringColor==='ai'?`<i style="background:${baseC(a)}"></i>`:''}${AIS[a].n}<small>${failed(a)?'마지막 13:41':AIS[a].plan}</small></h4>${AIS[a].items.map((it,i)=>show[a+i+'0']===false?'':`<div class="it"><div><span>${it[0]} <em>${it[2]}</em></span><b>${val(used(a,i))}%</b></div><u><i style="width:${val(used(a,i))}%;background:${failed(a)?'#777':tone(a,used(a,i))}"></i></u></div>`).join('')}</div>`).join('')}</div>`;

/* ── 자리 계산: 메뉴바·작업 표시줄·Dock·노치를 피한 결과만 돌려준다. 놓을 수 없으면 이유를 돌려준다 ── */
const EXT=40;   // 붙는 변은 화면 밖으로 늘려 두어 모서리 틈이 생기지 않게 한다
let SW=1,SH=1,dockBox=null;
function measure(){SW=stage.clientWidth;SH=stage.clientHeight;const d=stage.querySelector('.dock'),s=stage.getBoundingClientRect();
  dockBox=null; if(os()!=='win'&&stage.dataset.dock!=='none'){const r=d.getBoundingClientRect();dockBox=[r.left-s.left,r.top-s.top,r.right-s.left,r.bottom-s.top]}}
// 메뉴바·작업 표시줄·Dock과 만나는 방법. behind: 화면 끝에서 솟되 그 줄은 비워 두고 정보는 안쪽에만 놓는다
const dockOver=()=>S.dockWay==='behind'&&!(os()==='win'&&S.mat==='bar')||S.dockWay==='cover', barT=()=>os()==='win'?0:32, barB=()=>os()==='win'?44:0;
// 상자 재질. bar는 메뉴바(Windows는 작업 표시줄)와 같은 색으로, 메뉴바가 그대로 늘어난 것처럼 이어진다
const dark=()=>stage.dataset.look==='dark'; // 기기 테마
const plain=matchMedia('(prefers-reduced-transparency:reduce)'),mat=(o=S)=>o.mat==='bar'?'bar':o.mat==='glass'&&os()!=='win'&&!plain.matches?((o.tone==='auto'?dark()?'dark':'light':o.tone)==='light'?'light':'glass'):'solid'; // Windows에는 유리가 없다
const tint=(m,o,flat)=>{const k=1-o.clear/100;return m==='glass'?`rgba(16,18,24,${.56*k})`:m==='light'?`rgba(250,251,253,${.62*k})`:m!=='bar'?`rgba(0,0,0,${k})`:os()==='win'?dark()?'#202329':'#E3E8EB':flat?'rgba(20,40,60,.58)':'linear-gradient(rgba(20,40,60,.22) 32px,rgba(20,40,60,.6) 96px)'};
const look=m=>m==='bar'&&os()==='win'?dark()?'glass':'light':m;
const rad=()=>S.fitR?os()==='win'?12:26:S.radius; // 기기의 창 모서리와 같은 결로
const work=()=>[0,os()!=='win'&&(S.menuWay==='below'||S.menuWay==='behind'&&S.mat==='bar')?32:0,SW,os()==='win'&&!dockOver()?SH-44:SH];
const padT=()=>S.menuWay==='behind'&&S.mat!=='bar'?barT():0, padB=()=>S.dockWay==='behind'&&dockOver()?barB():0;
const notchBox=()=>os()==='notch'&&S.notch!=='over'?[SW/2-93-S.notchGap,0,SW/2+93+S.notchGap,280]:null;
const island=()=>os()==='island'?[SW/2-S.islW/2,5,SW/2+S.islW/2,5+S.islH]:null;
const cross=(a,b)=>a[0]<b[2]&&a[2]>b[0]&&a[1]<b[3]&&a[3]>b[1];
const dockSide=()=>dockBox?{bottom:'b',left:'l',right:'r'}[stage.dataset.dock]:null;
function dodge(c,L,lo,hi,ob,opt,u){ // 한 변 위에서 장애물 ob=[시작,끝]을 피한 중심. 못 피하면 null
  if(c+L/2<=ob[0]||c-L/2>=ob[1])return c; if(opt==='hide')return null;
  const a=ob[0]-L/2,b=ob[1]+L/2,okA=a-L/2>=lo,okB=b+L/2<=hi; if(!okA&&!okB)return null;
  return okA&&(!okB||u<(ob[0]+ob[1])/2)?a:b;
}
function solve(tg,mode){ // tg={p,x,y}
  metric();
  if(tg.p==='m')return floating(tg);
  const p=tg.p,k=kind(p),w=work(),nb=notchBox(),fl=S.flare,simple=mode==='toast'||(view==='detail'&&!edit);
  if(k==='c'&&!simple){ // ㄱ자가 들어갈 자리가 없으면 가까운 변의 곧은 상자로 대신한다
    const c=corner(tg,w,nb); if(!c.no||edit)return c;
    const dx=Math.min(tg.x,SW-tg.x),dy=Math.min(tg.y,SH-tg.y),sides=dy<dx?[p[0],p[1]]:[p[1],p[0]];
    for(const q of sides){const r=solve({...tg,p:q,free:1},mode);if(!r.no)return r} return c }
  const ease=o=>tg.slide&&o==='hide'?'side':o,nOpt=ease(S.notch),iOpt=ease(S.isl),dOpt=ease(S.dockWay); // 따라가는 중에는 막힌 곳에서 꺼지지 않고 비켜 지나간다
  const l=L[k],head=k==='h'&&(S.header||edit);
  let cw,chh,items=[];
  if(mode==='toast'){[cw,chh]=[316,84];items=[{key:'ts',x:0,y:0,w:cw,h:chh}]}
  else if(simple){[cw,chh]=detailSize(k);items=[{key:'dt',x:0,y:0,w:cw,h:chh},{key:'hd',x:12,y:4,w:cw-24,h:28}]}
  else{const top=head?HD+4:PT; cw=PX*2+px(l.c);chh=top+py(l.r)+PT;
    items=l.w.map((o,i)=>({key:o[0]+':'+o[1],i,t:o[0],a:o[1],cw:o[4],ch:o[5],x:PX+o[2]*SX,y:top+o[3]*SY,w:px(o[4]),h:py(o[5])}));
    if(head)items.push({key:'hd',x:12,y:4,w:cw-24,h:28}); }
  if(k==='c'){const pd=p[0]==='t'?padT():padB(),s=Math.min(1,(w[3]-w[1]-24-pd)/chh),W=cw*s,H=chh*s+pd,x=p[1]==='l'?w[0]:w[2]-W,y=p[0]==='t'?w[1]:w[3]-H,r=[x,y,x+W,y+H];
    if(nb&&p[0]==='t'&&cross(r,nb))return{no:'노치'}; if(dockBox&&S.dockWay!=='cover'&&cross(r,dockBox))return{no:'Dock'}; return pack(p,k,r,r,0,s,x,y+(p[0]==='t'?pd:0),items,cw,chh)}
  const vert=k==='v',lo=vert?barT():w[0],hi=vert?SH-barB():w[2]; let len=vert?chh:cw,dep=vert?cw:chh;
  const s=Math.min(1,(hi-lo-2*fl-8)/len,vert?1:(w[3]-w[1]-20)/dep); len*=s;dep*=s;
  const fixed=S.posMode==='fixed'&&!tg.free,u=fixed?lo+(hi-lo)*S.pos/100:vert?tg.y:tg.x;
  let c=clamp(u,lo+len/2+fl+4,hi-len/2-fl-4),gap=0,pad=p==='t'?padT():p==='b'?padB():0;
  if(p==='t'&&nb){if(u>nb[0]&&u<nb[2]&&nOpt==='hide')return{no:'노치'};c=dodge(c,len,lo,hi,[nb[0]-fl,nb[2]+fl],nOpt,u);if(c===null)return{no:'노치'}}
  if(p==='t'&&os()==='notch'&&S.notch==='over'&&w[1]===0&&c-len/2<SW/2+93&&c+len/2>SW/2-93)pad=Math.max(pad,34); // 노치를 감쌀 때 정보는 노치 아래부터
  const I=p==='t'&&mat()!=='bar'&&island(); // 메뉴바 색일 때는 메뉴바 아래로 이어지므로 아일랜드에 닿지 않는다
  if(I&&c-len/2<I[2]+8&&c+len/2>I[0]-8){ // 아일랜드와 겹치는 자리
    if(iOpt==='hide')return{no:'아일랜드'};
    if(iOpt==='side'){c=dodge(c,len,lo,hi,[I[0]-fl-8,I[2]+fl+8],'side',u);if(c===null)return{no:'아일랜드'}}
    else{ // 삼키기: 아일랜드가 상자 안에 완전히 들어오게 한 뒤 하나로 잇는다
      const iw=I[2]-I[0]; c=len>iw+28?clamp(c,I[2]+14-len/2,I[0]-14+len/2):SW/2; const a=c-len/2,b=c+len/2,flo=S.islEdge==='float',g=flo?5:0;
      if(w[1]>0){const y=w[1]+(flo?6:0),r=[a,flo?y:y-30,b,y+dep],n=[I[0]-7,flo?I[1]-3:-EXT,I[2]+7,y+26],l=pack(p,k,r,n,1,s,a,y,items,cw,chh,g);l.B=n;return Object.assign(l,{isl:I,neck:[n[0]-(flo?0:26),n[2]+(flo?0:26)],wy:0,fA:I.slice(),fB:I.slice()})}
      const y=flo?I[1]-3:0,pad=Math.max(I[3],padT())-y,r=[a,y,b,y+pad+dep],l=pack(p,k,r,r,0,s,a,y+pad,items,cw,chh,g); return Object.assign(l,{isl:I,wy:0,fA:I.slice(),fB:I.slice()}) }
  }
  if(dockSide()===p){const o=vert?[dockBox[1]-8,dockBox[3]+8]:[dockBox[0]-8,dockBox[2]+8];
    if(S.dockWay==='cover');
    else if(S.dockWay==='behind'){if(c+len/2+fl>o[0]&&c-len/2-fl<o[1])pad=4+(p==='b'?SH-dockBox[1]:p==='l'?dockBox[2]:SW-dockBox[0])}
    else if(S.dockWay!=='above'){c=dodge(c,len,lo,hi,[o[0]-fl,o[1]+fl],dOpt,u);if(c===null)return{no:'Dock'}}
    else if(c+len/2+fl>o[0]&&c-len/2-fl<o[1])gap=8+(p==='b'?SH-dockBox[1]:p==='l'?dockBox[2]:SW-dockBox[0]) }
  dep+=pad; const a=c-len/2,b=c+len/2,r=p==='t'?[a,w[1],b,w[1]+dep]:p==='b'?[a,(gap?SH-gap:w[3])-dep,b,gap?SH-gap:w[3]]:p==='l'?[gap||w[0],a,(gap||w[0])+dep,b]:[(gap?SW-gap:w[2])-dep,a,gap?SW-gap:w[2],b];
  if(dockBox&&S.dockWay!=='cover'&&!(S.dockWay==='behind'&&dockSide()===p)&&cross(r,dockBox))return{no:'Dock'}; if(nb&&cross(r,nb))return{no:'노치'};
  return pack(p,k,r,r,0,s,r[0]+(p==='l'?pad:0),r[1]+(p==='t'?pad:0),items,cw,chh,gap);
}
function pack(p,k,A,B,ell,s,ox,oy,items,cw,chh,gap=0){
  const w=work(),ex=r=>gap?r.slice():[r[0]<=w[0]?r[0]-EXT:r[0],r[1]<=w[1]?r[1]-EXT:r[1],r[2]>=w[2]?r[2]+EXT:r[2],r[3]>=w[3]?r[3]+EXT:r[3]];
  // 닫힌 모습: 붙은 변으로 납작해진다
  const flat=(r,side)=>{const m=[(r[0]+r[2])/2,(r[1]+r[3])/2],q=r.slice(); if(side==='t')return[m[0]-30,q[1]-EXT,m[0]+30,q[1]-16]; if(side==='b')return gap?[m[0]-30,q[3],m[0]+30,q[3]-1]:[m[0]-30,q[3]+16,m[0]+30,q[3]+EXT]; if(side==='l')return gap?[q[0],m[1]-30,q[0]-1,m[1]+30]:[q[0]-EXT,m[1]-30,q[0]-16,m[1]+30]; return gap?[q[2],m[1]-30,q[2]-1,m[1]+30]:[q[2]+16,m[1]-30,q[2]+EXT,m[1]+30]};
  const sideA=p[0],sideB=k==='c'?p[1]:p;
  return{p,k,ell,s,ox,oy,cw,chh,items,gap,a:A,b:B,A:ex(A),B:ex(B),fA:flat(A,sideA),fB:flat(B,sideB)};
}
function corner(tg,w,nb){ // ㄱ자: 목록이 한 변에서 꼭짓점을 돌아 다른 변으로 이어진다
  const p=tg.p,lf=p[1]==='l',tp=p[0]==='t',ls=L.c.w,n=ls.length; if(!n)return{no:'빈 상자'};
  const dx=lf?tg.x-w[0]:w[2]-tg.x,dy=tp?tg.y-w[1]:w[3]-tg.y,t=clamp((Math.max(0,dx)-Math.max(0,dy))/S.corner,-1,1)/2+.5;
  const pd=tp?padT():padB(),free=S.dockWay==='cover'; let maxW=w[2]-w[0]-24,maxH=SH-barT()-barB()-24;
  if(tp&&nb)maxW=(lf?nb[0]:SW-nb[2])-S.flare; const ds=free?null:dockSide();
  if(!tp&&ds==='b')maxW=(lf?dockBox[0]:SW-dockBox[2])-8-S.flare;
  if(ds===p[1])maxH=(tp?dockBox[1]-w[1]:w[3]-dockBox[3])-8-S.flare-pd;
  // 어느 꼭짓점이든 가로는 왼쪽에서 오른쪽, 세로는 위에서 아래로 읽히게 나눈다. j = 꼭짓점을 뺀 항목 중 앞쪽 팔에 가는 수
  // 앞쪽 팔: 왼쪽 두 꼭짓점은 세로, 오른쪽 두 꼭짓점은 가로. 각 팔은 꼭짓점에서 가까운 것부터 늘어놓는다
  if(S.cshape==='rect')return block(p,w,ls,maxW,maxH,pd);
  const m=n-1,cn=j=>p==='tl'?0:p==='br'?m:j, rest=j=>ls.filter((_,i)=>i!==cn(j));
  const V=j=>{const a=lf?rest(j).slice(0,j):rest(j).slice(j);return tp?a:a.reverse()},H=j=>{const a=lf?rest(j).slice(j):rest(j).slice(0,j);return lf?a:a.reverse()};
  const ln=(o,arm)=>arm==='v'&&o[0]==='chart'?1:o[2],sum=(a,arm)=>a.reduce((s,o)=>s+ln(o,arm),0);
  const len=j=>[PX*2+px(1+sum(H(j),'h')),PT*2+py(1+sum(V(j),'v'))],over=j=>{const q=len(j);return Math.max(0,q[0]-maxW)+Math.max(0,q[1]-maxH)};
  const want=lf?(1-t)*(n-1):t*(n-1); let j=0,best=1e9; for(let i=0;i<n;i++){const c=over(i)*100+Math.abs(i-want);if(c<best){best=c;j=i}}
  const [lw,lh]=len(j),s=Math.min(1,maxW/lw,maxH/lh); if(s<.6)return{no:'자리 부족'};
  const items=[],put=(o,off,arm)=>{const c=arm==='h'?ln(o,arm):1,r=arm==='v'?ln(o,arm):1,W=px(c),Hh=py(r),X=arm==='h'?off*SX:0,Y=arm==='v'?off*SY:0;
    items.push({key:o[0]+':'+o[1],i:ls.indexOf(o),t:o[0],a:o[1],cw:c,ch:r,w:W,h:Hh,x:lf?PX+X:-PX-X-W,y:tp?PT+Y:-PT-Y-Hh})};
  const q0=ls[cn(j)]; put([q0[0],q0[1],1],0,'c'); items[0].i=cn(j); let o=1; H(j).forEach(q=>{put(q,o,'h');o+=ln(q,'h')}); o=1; V(j).forEach(q=>{put(q,o,'v');o+=ln(q,'v')});
  const cx=lf?w[0]:w[2],cy=tp?w[1]:w[3],T=(PX*2+CW)*s,U=(PT*2+CH)*s+pd,W=lw*s,Hh=lh*s+pd;
  const A=[lf?cx:cx-W,tp?cy:cy-U,lf?cx+W:cx,tp?cy+U:cy],B=[lf?cx:cx-T,tp?cy:cy-Hh,lf?cx+T:cx,tp?cy+Hh:cy];
  return pack(p,'c',A,B,1,s,cx,tp?cy+pd:cy-pd,items,0,0);
}
function tile(ls,maxW,maxH){ // 사각형: 빈칸이 적고 너무 길쭉하지 않은 칸 수를 골라 줄마다 꽉 채운다
  let best=null;
  for(let C=Math.max(...ls.map(o=>o[2]));C<=ls.reduce((s,o)=>s+o[2],0);C++){
    const rows=[[]]; let u=0; for(const o of ls){if(u+o[2]>C){rows.push([]);u=0}rows.at(-1).push({o,c:o[2]});u+=o[2]}
    const gap=rows.reduce((s,r)=>s+C-r.reduce((t,i)=>t+i.c,0),0),W=PX*2+px(C),H=PT*2+py(rows.length),s=Math.min(1,maxW/W,maxH/H),cost=gap*.7+Math.abs(Math.log(W/H/1.6))+(1-s)*20;
    if(!best||cost<best.cost)best={cost,C,rows,W,H,s} }
  const {C,rows}=best,wide=['chart','reset','pace','tokens','ring','tools']; best.items=[];
  rows.forEach((r,y)=>{const rest=C-r.reduce((t,i)=>t+i.c,0); if(rest)[...r].sort((a,b)=>wide.indexOf(a.o[0])-wide.indexOf(b.o[0]))[0].c+=rest; // 남는 칸은 넓어져도 되는 항목이 채운다
    let x=0; for(const {o,c} of r){best.items.push({key:o[0]+':'+o[1],i:ls.indexOf(o),t:o[0],a:o[1],cw:c,ch:1,w:px(c),h:CH,x:PX+x*SX,y:PT+y*SY});x+=c}});
  return best;
}
function block(p,w,ls,maxW,maxH,pd){
  const lf=p[1]==='l',tp=p[0]==='t',{W,H,s,items}=tile(ls,maxW,maxH); if(s<.6)return{no:'자리 부족'};
  for(const i of items){if(!lf)i.x-=W;if(!tp)i.y-=H}
  const cx=lf?w[0]:w[2],cy=tp?w[1]:w[3],h=H*s+pd,r=[lf?cx:cx-W*s,tp?cy:cy-h,lf?cx+W*s:cx,tp?cy+h:cy];
  return pack(p,'c',r,r,0,s,cx,tp?cy+pd:cy-pd,items,0,0);
}
function floating(tg){ // 마우스 옆에 뜨는 상자. 꼭짓점 상자의 정보를 네모로 놓는다
  const d=dockSide(),z=[12+(d==='l'?dockBox[2]:0),barT()+8,(d==='r'?dockBox[0]:SW)-12,(d==='b'?dockBox[1]:SH-barB())-8]; let W,H,s=1,items;
  if(view==='detail'){[W,H]=detailSize('h');s=Math.min(1,(z[3]-z[1])/H,(z[2]-z[0])/W);items=[{key:'dt',x:0,y:0,w:W,h:H},{key:'hd',x:12,y:4,w:W-24,h:28}]}
  else ({W,H,s,items}=tile(L.c.w,z[2]-z[0],z[3]-z[1]));
  const w=W*s,h=H*s,x=clamp(tg.x-w/2,z[0],z[2]-w); let y=tg.y+18; if(y+h>z[3])y=tg.y-18-h; y=clamp(y,z[1],z[3]-h);
  const r=[x,y,x+w,y+h],l=pack('m',view==='detail'?'h':'c',r,r,0,s,x,y,items,0,0,1),m=[clamp(tg.x,x,x+w),clamp(tg.y,y,y+h)]; l.fA=[m[0]-14,m[1]-10,m[0]+14,m[1]+10];l.fB=l.fA.slice(); return l;
}
const solved=(tg,m)=>{const r=solve(tg,m);return r.no?null:r};
function aim(p,mode){ // 마우스 없이 여는 자리(미리보기·알림·편집)
  const k=kind(p); if(k==='c')return{p,x:p[1]==='l'?0:SW,y:p[0]==='t'?0:SH,free:1};
  for(const f of[.5,.2,.8,.12,.88]){const t={p,x:SW*f,y:SH*f,free:1};if(solved(t,mode))return t} return null;
}

/* ── 움직임: 사각형 두 개(가로 팔 A, 세로 팔 B)를 용수철로 움직이고, 점액처럼 이어 붙여 윤곽을 뽑는다 ── */
const sp=(x=0)=>({x,v:0,t:x}), quad=()=>[sp(),sp(),sp(),sp()];
const M={A:quad(),B:quad(),E:sp(),F:sp(),O:sp(),G:sp()}; const all=()=>[...M.A,...M.B,M.E,M.F,M.O,M.G];
const P=new Map(); const cur={mode:'closed',lay:null,k:'h',sig:''};
let hover=null,peek=null,pv='l',mouse={x:0,y:0},raf=0,last=0,tIn=0,tOut=0,tToast=0,PAGE='presets',wasWin=false,why='';
function want(){
  if(edit){const t=aim(edit);const l=t&&solved(t);return l?{mode:'open',lay:l}:{mode:'closed'}}
  if(popup&&S.menuAway)return{mode:'closed'};
  if(toastAi){for(const p of['t','tr','r','l','b',...S.places]){if(!S.places.includes(p))continue;const t=aim(p,'toast');if(t)return{mode:'toast',lay:solved(t,'toast')}}}
  if(S.mode==='line')return{mode:'closed'};
  if(hover){const l=solve(hover);if(!l.no)return{mode:'open',lay:l};why=l.no;return{mode:'closed'}}
  if(peek){const l=solve(peek);if(!l.no)return{mode:'peek',lay:l,tg:peek};why=l.no;return{mode:'closed'}}
  if(pinned&&cur.tg){const l=solved(cur.tg);if(l)return{mode:'open',lay:l}}
  if(S.preview&&!win.hidden&&['presets','open','place','look','ring','layout'].includes(PAGE)){const t=aim(pv),l=t&&solved(t);if(l)return{mode:'open',lay:l,pre:1}}
  return{mode:'closed'};
}
const setT=(q,r)=>r.forEach((v,i)=>q[i].t=v), snap=(q,r)=>r.forEach((v,i)=>{q[i].x=q[i].t=v;q[i].v=0});
function bump(l,tg){ // 예고 돌기
  const w=work(),x=clamp(tg.x,l.a[0]+20,l.a[2]-20),y=clamp(tg.y,l.b[1]+20,l.b[3]-20),d=20;
  if(l.isl){const i=l.isl,q=[i[0]-6,l.gap?i[1]-3:-EXT,i[2]+6,i[3]+(l.neck?16:12)];return[q,q]}
  if(l.k==='c'){const L0=l.p[1]==='l',T0=l.p[0]==='t',e=66;return[[L0?-EXT:w[2]-e,T0?w[1]-EXT:w[3]-d,L0?e:w[2]+EXT,T0?w[1]+d:w[3]+EXT],[L0?-EXT:w[2]-d,T0?w[1]-EXT:w[3]-e,L0?d:w[2]+EXT,T0?w[1]+e:w[3]+EXT]]}
  const r={t:[x-42,w[1]-EXT,x+42,w[1]+d],b:[x-42,l.a[3]-d,x+42,l.gap?l.a[3]:l.a[3]+EXT],l:[l.gap?l.a[0]:-EXT,y-42,l.a[0]+d,y+42],r:[l.a[2]-d,y-42,l.gap?l.a[2]:l.a[2]+EXT,y+42]}[l.p];return[r,r];
}
function retarget(){
  const w=want(),l=w.lay; stage.classList.toggle('pre',!!w.pre);stage.classList.toggle('up',w.mode!=='closed'&&!w.pre); const wasShut=M.O.x<.02&&(cur.mode==='closed');
  if(w.mode==='closed'){ if(cur.lay){setT(M.A,cur.lay.fA);setT(M.B,cur.lay.fB)} M.F.t=S.flare;M.O.t=0;cur.mode='closed' }
  else{
    if(wasShut){ // 닫혀 있었으면 마우스 있는 자리에서 시작
      const [a]=w.tg?bump(l,w.tg):[l.fA]; const f=l.isl?[l.isl,l.isl]:w.tg?(l.k==='c'?[l.fA,l.fB]:(()=>{const q=a.slice(),i={t:3,b:1,l:2,r:0}[l.p],j={t:1,b:3,l:0,r:2}[l.p];if(l.gap)q[i]=q[j];else q[i]=l.fA[i];return[q,q]})()):[l.fA,l.fB];
      snap(M.A,f[0]);snap(M.B,f[1]);M.E.x=l.ell;M.E.v=0;M.G.x=+(l.gap>0);M.G.v=0;P.clear();cur.slid=false }
    else if(w.mode==='open'&&cur.mode==='open')cur.slid=true;
    if(w.mode==='peek'){const b=bump(l,w.tg);setT(M.A,b[0]);setT(M.B,b[1]);M.F.t=44;M.O.t=0}
    else{setT(M.A,l.A);setT(M.B,l.B);M.F.t=S.flare;M.O.t=1; cur.lay=l; draw(l,w.mode)}
    M.G.t=+(l.gap>0);M.E.t=l.ell; if(w.mode==='peek')cur.lay=l;
     cur.mode=w.mode;
  }
  const nub=$('nub'),on=w.mode==='peek'&&how()==='click'; nub.hidden=!on;
  if(on){const b=bump(l,w.tg)[0],W=work(),x=l.isl?(b[0]+b[2])/2:l.k==='c'?(l.p[1]==='l'?12:SW-12):clamp(l.p==='l'?b[2]-10:l.p==='r'?b[0]+10:(b[0]+b[2])/2,10,SW-10),y=l.isl?b[3]-8:l.k==='c'?(l.p[0]==='t'?W[1]+12:W[3]-12):l.p==='t'?b[3]-10:l.p==='b'?b[1]+10:(b[1]+b[3])/2;
    nub.style.transform=`translate(${x-8}px,${y-8}px) rotate(${{t:0,b:180,l:-90,r:90,tl:-45,tr:45,bl:-135,br:135}[l.p]}deg)`}
  kick();
}
function draw(l,mode){ // 내용은 구성이 바뀔 때만 다시 그리고, 자리는 용수철로 옮긴다
  cur.k=l.k; const sig=[mode,l.k,edit,view,pinned,JSON.stringify(S),scene(),order,JSON.stringify(show),l.items.map(i=>[i.key,i.cw,i.ch,i.i,i.w])].join('|');
  if(sig!==cur.sig){cur.sig=sig; let h='';
    if(edit&&l.k!=='c'){const g=L[l.k],top=l.k==='h'?HD+4:PT;for(let y=0;y<g.r;y++)for(let x=0;x<g.c;x++)h+=`<div class="grid" data-gx="${PX+x*SX}" data-gy="${top+y*SY}" style="width:${CW}px;height:${CH}px"></div>`}
    for(const i of l.items){
      const st=`style="width:${i.w}px;height:${i.h}px"`;
      if(i.key==='hd')h+=`<div class="el hd" data-key="hd" ${st}>${header(i.w)}</div>`;
      else if(i.key==='dt')h+=`<div class="el" data-key="dt" ${st}>${detail(l.k)}</div>`;
      else if(i.key==='ts')h+=`<div class="el tst" data-key="ts" ${st}>${ring(toastAi,56)}<div><b>${AIS[toastAi].n} 5시간 한도 ${used(toastAi,0)}% 사용</b><small>${AIS[toastAi].items[0][2]} 뒤에 초기화됩니다</small></div></div>`;
      else{const [c,b]=inner(i.t,i.a,i.cw,i.ch),nm=i.t==='ring'?AIS[i.a].n:WN[i.t];
        h+=`<div class="el w ${c}" data-key="${i.key}" data-i="${i.i}" ${edit?`tabindex="0" role="group" aria-label="${nm}, 화살표 키로 이동"`:i.t==='ring'?'data-do="detail"':''} ${st}>${b}${edit?`<button class="x" data-rm="${i.i}" aria-label="${nm} 빼기"><span>${ic('x')}</span></button>${i.t==='tools'?'':'<div class="rs" title="크기 바꾸기"></div>'}`:''}</div>`}
    }
    const had=new Set([...box.querySelectorAll('.el')].map(e=>e.dataset.key)); box.innerHTML=h; if(cur.slid)box.querySelectorAll('.el').forEach(e=>{if(!had.has(e.dataset.key))e.classList.add('in')}); box.classList.toggle('editing',!!edit) }
  for(const i of l.items){const X=l.ox+i.x*l.s,Y=l.oy+i.y*l.s,q=P.get(i.key);if(q){q.x.t=X;q.y.t=Y}else P.set(i.key,{x:sp(X),y:sp(Y)})}
  for(const k of[...P.keys()])if(!l.items.some(i=>i.key===k))P.delete(k);
  els=[...box.querySelectorAll('.el')]; box.querySelectorAll('.grid').forEach(g=>g.style.transform=`translate(${l.ox+g.dataset.gx*l.s}px,${l.oy+g.dataset.gy*l.s}px) scale(${l.s})`);
}
let els=[];
function kick(){if(!raf){last=performance.now();raf=requestAnimationFrame(tick)}}
function tick(now){
  raf=0; const dt=Math.min(.033,(now-last)/1000);last=now; const opening=M.O.t>0,K=opening?250:340,z=opening?1-.6*S.bounce/100:1; let busy=false;
  const vert=cur.lay?.k==='v',list=all().map((q,i)=>[q,i<8&&opening&&cur.lay&&cur.lay.k!=='c'&&((i%2===0)!==vert)?K*.62:K]);
  for(const q of P.values())list.push([q.x,K],[q.y,K]);
  for(const [q,k] of list){ if(still){q.x=q.t;q.v=0;continue} for(let n=0;n<4;n++){q.v+=(-k*(q.x-q.t)-2*z*Math.sqrt(k)*q.v)*dt/4;q.x+=q.v*dt/4}
    const e=q===M.O||q===M.E||q===M.G?.004:.15; if(Math.abs(q.x-q.t)>e||Math.abs(q.v)>(e<.1?.02:2))busy=true;else{q.x=q.t;q.v=0} }
  const ol=outline(),cp=`path("${ol}")`; if(stage.dataset.rim==='1'){const d=rimPath(ol);for(const q of $('rim').querySelectorAll('.r'))q.setAttribute('d',d)} $('bg').style.clipPath=cp;$('fg').style.clipPath=cp;
  const l=cur.lay,vis=cur.mode==='open'||cur.mode==='toast';
  let pr=0; if(l){const f=(q,r)=>Math.min((q[2].x-q[0].x)/(r[2]-r[0]),(q[3].x-q[1].x)/(r[3]-r[1]));pr=clamp((Math.min(f(M.A,l.A),f(M.B,l.B))-.72)/.24,0,1)*(vis?1:clamp(M.O.x,0,1));if(cur.slid&&vis)pr=1}
  box.style.opacity=pr;$('fg').style.pointerEvents=vis&&pr>.5?'auto':'none';
  if(l)for(const e of els){const q=P.get(e.dataset.key);if(q&&!e.classList.contains('drag'))e.style.transform=`translate(${q.x.x.toFixed(2)}px,${q.y.x.toFixed(2)}px) scale(${l.s})`}
  if(busy)kick();else if(cur.mode==='closed'){$('bg').style.clipPath=$('fg').style.clipPath='path("M0 0")'}
}
function rimPath(p){ // 유리의 빛나는 테두리. 화면 끝과 닿은 변에는 그리지 않아 기기 화면에서 그대로 이어져 보인다
  const w=work(),on=([x,y])=>x<=w[0]+2||x>=w[2]-2||y<=w[1]+2||y>=w[3]-2; let d='';
  for(const part of p.split('Z')){const q=(part.match(/-?[\d.]+ -?[\d.]+/g)||[]).map(t=>t.split(' ').map(Number)); if(q.length<3)continue; q.push(q[0]); let pen=false; for(let i=1;i<q.length;i++){if(on(q[i-1])&&on(q[i])){pen=false;continue} d+=(pen?'':`M${q[i-1].join(' ')}`)+`L${q[i].join(' ')}`;pen=true}}
  return d||'M0 0'}
function outline(){
  const l=cur.lay; if(!l)return'M0 0'; const w0=work(),w=l.wy===undefined?w0:[w0[0],l.wy,w0[2],w0[3]],A=M.A.map(q=>q.x),B=M.B.map(q=>q.x),jig=still?0:S.bounce/55*.02,bA=M.A.map(q=>clamp(q.v*jig,-20,20)),bB=M.B.map(q=>clamp(q.v*jig,-20,20));
  const area=(q)=>Math.max(1,(q[2]-q[0])*(q[3]-q[1])),grow=cur.mode==='closed'?0:clamp(1-area(A)/area(l.A),0,1)*(cur.mode==='peek'?0:1),kf=Math.max(1,M.F.x+grow*46),R=rad()+grow*24,kl=Math.max(.01,M.E.x)*Math.max(24,rad()),ell=M.E.x>.02||Math.abs(A[0]-B[0])+Math.abs(A[3]-B[3])+Math.abs(A[2]-B[2])+Math.abs(A[1]-B[1])>1;
  const x0=Math.max(w[0],Math.min(A[0],B[0])-kf-22),x1=Math.min(w[2],Math.max(A[2],B[2])+kf+22),y0=Math.max(w[1],Math.min(A[1],B[1])-kf-22),y1=Math.min(w[3],Math.max(A[3],B[3])+kf+22); if(x1-x0<2||y1-y0<2)return'M0 0';
  const C=6,axis=(a,b)=>{const n=Math.ceil((b-a)/C),r=[a];for(let i=0;i<=n;i++)r.push(a+(b-a)*i/n);r.push(b);return r},xs=axis(x0,x1),ys=axis(y0,y1),n=xs.length,m=ys.length,f=new Float32Array(n*m);
  const sm=(a,b,k)=>{const h=k-Math.abs(a-b);return h>0?Math.min(a,b)-h*h/(4*k):Math.min(a,b)};
  const mk=(q,b)=>{const cx=(q[0]+q[2])/2,cy=(q[1]+q[3])/2,hw=Math.max(1,(q[2]-q[0])/2),hh=Math.max(1,(q[3]-q[1])/2),r=Math.max(0,Math.min(R,hw,hh));return(x,y)=>{const u=clamp((x-cx)/hw,-1,1),v=clamp((y-cy)/hh,-1,1),a=1-v*v,c=1-u*u,dx=Math.max(q[0]+b[0]*a-x,x-q[2]-b[2]*a)+r,dy=Math.max(q[1]+b[1]*c-y,y-q[3]-b[3]*c)+r;return Math.hypot(Math.max(dx,0),Math.max(dy,0))+Math.min(Math.max(dx,dy),0)-r}};
  const fa=mk(A,bA),fb=mk(B,bB),block=[dockBox&&!dockOver()&&[dockBox[0]-3,dockBox[1]-3,dockBox[2]+3,dockBox[3]+3],!cur.slid&&notchBox(),l.neck&&[-99,-99,l.neck[0],w0[1]],l.neck&&[l.neck[1],-99,SW+99,w0[1]]].filter(Boolean),kd=kf*(1-clamp(M.G.x,0,1)),line=l.neck&&!(l.gap>0);
  for(let j=0;j<m;j++)for(let i=0;i<n;i++){ const o=j*n+i; if(!i||!j||i===n-1||j===m-1){f[o]=3;continue}
    const x=xs[i],y=ys[j]; let d=fa(x,y); if(ell)d=sm(d,fb(x,y),kl); let e=d;
    if(kd>1&&d<kd)for(const q of[x-w[0],w[2]-x,y-w[1],w[3]-y])if(q<kd)e=Math.min(e,sm(q+.6,d,kd));
    if(line&&d<kf&&y>=w0[1])e=Math.min(e,sm(y-w0[1]+.6,d,kf));
    if(line&&y<w0[1]){const h=w0[1]/2,u=Math.min(h,Math.abs(y-h)),g=h-Math.sqrt(h*h-u*u);e=Math.max(e,l.neck[0]+26-g-x,x-l.neck[1]+26-g)} // 목이 위아래로 둥글게 퍼지게
    for(const q of block)e=Math.max(e,Math.min(x-q[0],q[2]-x,y-q[1],q[3]-y)); f[o]=e||1e-6 }
  // 윤곽선 뽑기(marching squares)
  const T=[[],[3,0],[0,1],[3,1],[1,2],[3,0,1,2],[0,2],[3,2],[2,3],[2,0],[0,1,2,3],[2,1],[1,3],[1,0],[0,3],[]],next=new Map(),pt=new Map();
  const mid=(a,b,va,vb)=>a+(b-a)*va/(va-vb);
  for(let j=0;j<m-1;j++)for(let i=0;i<n-1;i++){const o=j*n+i,a=f[o],b=f[o+1],c=f[o+n+1],d=f[o+n],t=T[(a<0)|(b<0)<<1|(c<0)<<2|(d<0)<<3];
    for(let s=0;s<t.length;s+=2){const id=t.slice(s,s+2).map(e=>{const k=e===0?o*2:e===2?(o+n)*2:e===3?o*2+1:(o+1)*2+1;if(!pt.has(k))pt.set(k,e===0?[mid(xs[i],xs[i+1],a,b),ys[j]]:e===2?[mid(xs[i],xs[i+1],d,c),ys[j+1]]:e===3?[xs[i],mid(ys[j],ys[j+1],a,d)]:[xs[i+1],mid(ys[j],ys[j+1],b,c)]);return k});next.set(id[0],id[1])}}
  let s=''; while(next.size){let k=next.keys().next().value,first=true;while(next.has(k)){const q=pt.get(k),e=next.get(k);s+=(first?'M':'L')+q[0].toFixed(1)+' '+q[1].toFixed(1);first=false;next.delete(k);k=e}s+='Z'}
  return s||'M0 0';
}

/* ── 마우스 판정 ── */
function zoneAt(x,y,down){
  if((down&&S.dragOff)||popup&&S.menuAway)return null; const E=8,cz=S.corner,t=y<E,b=SH-y<E,l=x<E,r=SW-x<E; if(!(t||b||l||r))return null;
  const nL=x<cz,nR=SW-x<cz,nT=y<cz,nB=SH-y<cz,cn=(t||b)&&(nL||nR)?(t?'t':'b')+(nL?'l':'r'):(l||r)&&(nT||nB)?(nT?'t':'b')+(l?'l':'r'):null;
  if(cn&&S.places.includes(cn))return{p:cn,x,y}; const p=t?'t':b?'b':l?'l':'r'; if(!S.places.includes(p))return null;
  const g={p,x,y}; if(S.posMode==='fixed'){const q=solved(g);if(!q)return g;const v=kind(p)==='v';if(v?(y<q.a[1]||y>q.a[3]):(x<q.a[0]||x>q.a[2]))return null}
  return g;
}
const inR=(r,x,y,m)=>x>r[0]-m&&x<r[2]+m&&y>r[1]-m&&y<r[3]+m;
function inside(l,x,y){ if(inR(l.A,x,y,14)||inR(l.B,x,y,14))return true; const a=l.a; // 상자와 화면 끝 사이(메뉴바·Dock)를 지나는 동안에도 유지
  return l.p==='m'?false:l.isl?inR([a[0],0,a[2],a[3]],x,y,0):l.p==='b'?inR([a[0],a[1],a[2],SH],x,y,0):l.p==='l'?inR([0,a[1],a[2],a[3]],x,y,0):l.p==='r'?inR([a[0],a[1],SW,a[3]],x,y,0):false }
const mods={alt:false,ctrl:false,meta:false,shift:false}, seeMods=e=>{mods.alt=e.altKey;mods.ctrl=e.ctrlKey;mods.meta=e.metaKey;mods.shift=e.shiftKey};
const how=()=>{const o=S.open;if(o==='off'||o==='mod')return demoRun||o==='mod'&&mods[S.modKey]?'hover':'none';return o};
let mute=false; // 키나 바깥 누르기로 닫은 뒤, 마우스가 가장자리를 떠날 때까지 다시 열지 않는다
function openPeek(){if(!peek)return;hover=peek;peek=null;clearTimeout(tIn);cur.tg=hover;retarget()}
const BAND=96; // 열린 상자가 마우스를 따라가는 폭
function snapZone(x,y){ // 가장자리 근처의 마우스를 가장 가까운 변 위의 점으로 옮긴다
  const d=[y,SH-y,x,SW-x],i=d.indexOf(Math.min(...d)); if(d[i]>BAND)return null; const z=zoneAt(...[[x,1],[x,SH-1],[1,y],[SW-1,y]][i],false); return z&&{...z,d:Math.max(0,d[i])}}
const reach=([a,b,c,d],p)=>p==='m'?[a,b,c,d]:[p.includes('l')&&a<BAND?0:a,p[0]==='t'&&b<BAND?0:b,p.includes('r')&&c>SW-BAND?SW:c,p[0]==='b'&&d>SH-BAND?SH:d]; // 상자와 화면 끝 사이의 메뉴바·Dock 틈까지 상자로 친다
const span=(l,h)=>h?[Math.min(l.a[0],l.b[0]),Math.max(l.a[2],l.b[2])]:[Math.min(l.a[1],l.b[1]),Math.max(l.a[3],l.b[3])];
function tow(g,l){ // 마우스가 상자 끝을 넘은 만큼만 끌고 간다. 옮길 필요가 없으면 null
  const mid={...g,slide:1},m=solve(mid); if(m.no)return null; if(g.p.length>1||!l||l.p==='m')return l&&l.p===g.p?null:mid;
  const h=g.p==='t'||g.p==='b',k=h?'x':'y',v=g[k],[lo,hi]=span(l,h); if(l.p===g.p&&v>=lo&&v<=hi)return null;
  const[a,b]=span(m,h),n={...mid,[k]:v+(v>(lo+hi)/2?-1:1)*(b-a)/2},s=solve(n); if(s.no)return mid;
  const[c,d]=span(s,h); return v<c-24||v>d+24?mid:n} // 노치처럼 막힌 곳을 건너면 마우스 쪽으로 넘어간다
function closeNow(){clearTimeout(tOut);clearTimeout(tIn);pinned=false;peek=null;mute=!!zoneAt(mouse.x,mouse.y,false);shut()}
function openKey(){ // 단축키: 열려 있으면 닫고, 아니면 정한 방법으로 연다
  if(hover||pinned){closeNow();return} if(edit||S.mode==='line'||popup)return; let z=null;
  if(S.hotAt==='mouse')z={p:'m',...mouse};
  else if(S.hotAt==='fixed'){const p=S.hotPlace,f=S.hotPos/100;z=p.length>1?{p,x:p[1]==='l'?0:SW,y:p[0]==='t'?0:SH}:{p,x:p==='l'?0:p==='r'?SW:SW*f,y:p==='t'?0:p==='b'?SH:SH*f};z.free=1}
  else{const x=clamp(mouse.x,1,SW-1),y=clamp(mouse.y,1,SH-1),d=[y,SH-y,x,SW-x],i=d.indexOf(Math.min(...d)),t=[[x,1],[x,SH-1],[1,y],[SW-1,y]];for(const j of[i,...[0,1,2,3].filter(q=>q!==i)]){const g=zoneAt(...t[j],false);if(g&&!solve({...g,slide:1}).no){z=g;break}}}
  if(z)z={...z,key:1,slide:1}; if(!z||solve(z).no){hint('지금은 열 수 있는 자리가 없습니다');return}
  peek=null;clearTimeout(tIn);hover=z;cur.tg=z;retarget()}
function nearBump(x,y){const l=cur.lay;if(!l||cur.mode!=='peek')return false;const b=bump(l,peek),f=q=>[Math.min(q[0],l.p.includes('l')?0:1e9),Math.min(q[1],l.p[0]==='t'?0:1e9),Math.max(q[2],l.p.includes('r')?SW:0),Math.max(q[3],l.p[0]==='b'?SH:0)];return inR(f(b[0]),x,y,12)||inR(f(b[1]),x,y,12)}
function shut(){tOut=0;hover=null;if(!pinned)view='glance';retarget()}
function move(x,y,down){
  mouse={x,y}; if(edit||S.mode==='line'||popup&&S.menuAway)return; let z=zoneAt(x,y,down);
  if(mute){if(z)return;mute=false}
  if(hover){
    if(hover.key)return; // 단축키로 연 상자는 제자리에 머문다
    const l=cur.lay,over=cur.mode==='open'&&l&&(inR(reach(l.a,l.p),x,y,6)||inR(reach(l.b,l.p),x,y,6));
    if(view==='glance'&&S.glide&&!pinned&&!(down&&S.dragOff)){ // 가장자리를 타고 가면 상자가 이어서 따라간다
      const g=snapZone(x,y),deep=g&&g.p.length>1&&g.p!==l?.p&&Math.min(x,SW-x)<14&&Math.min(y,SH-y)<14;
      if(over&&!deep){clearTimeout(tOut);tOut=0;return} // 상자 위에서는 멈춘다. 그래야 누를 것이 달아나지 않는다
      if(g){clearTimeout(tOut);tOut=0;const n=tow(g,l);if(n){hover=n;cur.tg=n;retarget()}return} }
    if(cur.mode==='open'&&l&&inside(l,x,y)){clearTimeout(tOut);tOut=0}
    else if(S.closeBy==='press'&&!demoRun){}
    else if(!tOut)tOut=setTimeout(shut,S.closeDelay);
    return}
  if(how()==='none')z=null;
  if(z){const n=solve(z); if(n.no){why=n.no;tellWhy(z);if(peek){peek=null;clearTimeout(tIn);retarget()}return}
    if(!peek&&how()==='hover'){tIn=setTimeout(()=>{hover=peek;peek=null;if(!hover)return;cur.tg=hover;retarget()},S.open==='mod'?0:S.delay)} peek=z;retarget()}
  else if(peek){if(how()==='click'&&nearBump(x,y))return;peek=null;clearTimeout(tIn);retarget()}
  else if(cur.mode==='open'&&cur.lay&&cur.lay.p!=='m'&&!pinned&&over0(x,y))hover=aim(cur.lay.p);
  else if(pinned&&cur.tg&&over0(x,y))hover=cur.tg;
}
const over0=(x,y)=>cur.mode==='open'&&cur.lay&&(inR(cur.lay.a,x,y,0)||inR(cur.lay.b,x,y,0));
function tellWhy(z){if(z&&why)hint({'노치':'노치 자리와 겹쳐서 띄우지 않았습니다. 설정의 자리에서 바꿀 수 있습니다','아일랜드':'다이나믹 아일랜드와 겹쳐서 띄우지 않았습니다. 설정의 자리에서 바꿀 수 있습니다','Dock':'Dock과 겹쳐서 띄우지 않았습니다','자리 부족':'놓을 자리가 모자라 띄우지 않았습니다'}[why]||why);why=''}
const loc=e=>{const r=stage.getBoundingClientRect();return[e.clientX-r.left,e.clientY-r.top]};
let demoRun=0;
addEventListener('pointermove',e=>{if(demoRun&&e.isTrusted&&Math.abs(e.movementX)+Math.abs(e.movementY)>2)stopDemo();if(demoRun)return;seeMods(e);const[x,y]=loc(e);if(y<-14){leave();return}move(clamp(x,0,SW),clamp(y,0,SH),e.buttons>0)});
function leave(ms=S.closeDelay){if(peek){peek=null;clearTimeout(tIn);retarget()}if(hover&&!tOut&&!hover.key&&S.closeBy!=='press')tOut=setTimeout(shut,ms)}
document.documentElement.addEventListener('pointerleave',()=>demoRun||leave(1200)); // 브라우저 창 밖으로 잠깐 나갔다 와도 이어지게

addEventListener('pointerdown',e=>{ if(edit||demoRun||e.target.closest('.lab'))return; const[x,y]=loc(e);
  if(peek&&how()==='click'&&!e.target.closest('.win,.menubar button,.dock,.pop')){e.preventDefault();openPeek();return}
  if(hover&&!pinned&&cur.lay&&!over0(x,y))closeNow() }); // 상자가 아닌 곳을 누르면 언제나 닫힌다
const HOT={ctrl:e=>e.ctrlKey&&e.altKey&&e.code==='KeyU',alt:e=>e.altKey&&!e.ctrlKey&&e.code==='Space'&&(os()!=='win'||e.shiftKey),tick:e=>e.ctrlKey&&!e.altKey&&e.code==='Backquote'};
addEventListener('keydown',e=>{seeMods(e);
  if(S.hotOn&&HOT[S.hotkey](e)){e.preventDefault();if(!e.repeat){stopDemoQuiet();openKey()}return}
  if(!edit&&(hover||pinned)&&!e.target.closest?.('input,select,textarea')&&(S.escOn&&e.key==='Escape'||S.delOn&&['Delete','Backspace','Clear'].includes(e.key))){e.preventDefault();stopDemoQuiet();closeNow();return}
  if(S.open==='mod'&&!hover&&!demoRun)move(mouse.x,mouse.y,false)});
addEventListener('keyup',e=>{seeMods(e);if(S.open==='mod'&&!hover&&!demoRun)move(mouse.x,mouse.y,false)});
function stopDemoQuiet(){if(demoRun)stopDemo()}

/* 메뉴·Dock 팝업: 열려 있는 동안 상자는 비켜난다 */
function openPop(el,items,up){const r=el.getBoundingClientRect(),s=stage.getBoundingClientRect(),m=$('pop');if(popup===el){closePop();return}popup=el;hover=peek=null;clearTimeout(tIn);m.innerHTML=items.map(t=>`<button>${t}</button>`).join('');m.hidden=false;
  const d=stage.dataset.dock,x=!up?r.left-s.left-8:d==='left'?r.right-s.left+12:d==='right'?r.left-s.left-m.offsetWidth-12:r.left-s.left+r.width/2-m.offsetWidth/2,y=!up?r.bottom-s.top+4:d==='bottom'||os()==='win'?r.top-s.top-m.offsetHeight-14:r.top-s.top;m.style.transform=`translate(${clamp(x,8,SW-m.offsetWidth-8)}px,${y}px)`;if(S.menuAway)hint('메뉴가 열려 있는 동안에는 상자가 솟지 않습니다');retarget()}
function closePop(){if(!popup)return;popup=null;$('pop').hidden=true;retarget()}
stage.querySelectorAll('.menubar [data-m]').forEach(b=>b.onclick=()=>openPop(b,b.dataset.m.split(',')));
stage.querySelectorAll('.dock i').forEach(b=>b.onclick=()=>openPop(b,['새로운 윈도우','모든 윈도우 보기','옵션','종료'],true));
addEventListener('pointerdown',e=>{if(popup&&!e.target.closest('.menubar [data-m],.dock i'))setTimeout(closePop,0)});

/* ── 자동 시연: 화면 둘레를 따라 돈다 ── */
const wait=ms=>new Promise(r=>setTimeout(r,ms));
function stopDemo(){demoRun=0;clearTimeout(tOut);tOut=0;$('cur').hidden=true;$('demo').textContent='자동 시연';hover=peek=null;clearTimeout(tIn);retarget()}
async function demo(){
  if(demoRun){stopDemo();return} closePop(); const id=demoRun=Math.random();$('demo').textContent='시연 멈추기';hover=peek=null;const c=$('cur');c.hidden=false;
  let x=SW*.4,y=SH*.4;
  const go=async(tx,ty,ms)=>{const sx=x,sy=y,t0=performance.now();for(;;){if(demoRun!==id)return;const t=Math.min(1,(performance.now()-t0)/ms),e=t*t*(3-2*t);x=sx+(tx-sx)*e;y=sy+(ty-sy)*e;c.style.transform=`translate(${x-4}px,${y-2}px)`;move(x,y,false);if(t===1)return;await new Promise(r=>requestAnimationFrame(r))}};
  const T=3,B=SH-3,Lx=3,R=SW-3;
  for(const s of[[SW*.21,T,900,900],[60,T,900,900],[Lx,60,300,700],[Lx,SH*.45,1200,900],[Lx,SH-60,1200,900],[60,B,300,500],[SW*.5,B,1400,1100],[SW-60,B,1300,900],[R,SH*.5,1300,900],[R,60,1100,900],[SW*.5,SH*.45,900,300]]){if(demoRun!==id)return;await go(...s);if(demoRun!==id)return;if(how()==='click'&&peek){await wait(350);openPeek()}await wait(s[3])}
  if(demoRun===id)stopDemo();
}
$('demo').onclick=demo;
function fireToast(){toastAi=null;clearTimeout(tToast);if(edit)return;hover=null;closePop();toastAi=urgent();retarget();tToast=setTimeout(()=>{toastAi=null;retarget()},3200)}
$('toast').onclick=fireToast;

/* 상자 안 단추 */
const paint=()=>{cur.sig='';retarget()};
function act(d){
  if(d==='glance'||d==='detail'){view=d;if(cur.lay&&!hover)hover=cur.tg||aim(cur.lay.p);if(hover&&d==='detail'&&solve(hover).no){view='glance';hint('자세히 보기를 놓을 자리가 모자랍니다');return}paint()}
  else if(d==='pin'){pinned=!pinned;if(pinned)cur.tg=hover||aim(cur.lay.p);paint()}
  else if(d==='settings'){pv=cur.lay.p;openWin()}
  else if(d==='lines'){S.mode=S.mode==='both'?'box':'both';apply()}
  else if(d==='refresh')box.querySelectorAll('.rg g').forEach(g=>g.animate([{opacity:.2},{opacity:1}],{duration:500}));
  else if(d==='analytics')hint('분석 창은 지금 화면을 그대로 이어 씁니다. 이 시안에는 넣지 않았습니다');
}
let tHint;const HINT=$('hint').textContent;function hint(t){$('hint').textContent=t;clearTimeout(tHint);tHint=setTimeout(()=>$('hint').textContent=HINT,4500)}
box.addEventListener('click',e=>{const b=e.target.closest('[data-do]');if(b&&!edit)act(b.dataset.do)});

/* ── 정보 켜고 끄기와 배치 편집 ── */
const TYPES={ring:[1,1,2,2],chart:[1,1,6,3],reset:[1,1,3,2],pace:[1,1,3,2],tokens:[1,1,3,2],tools:[1,1,1,1]};
const hits=(l,x,y,w,h,skip)=>l.w.filter((o,i)=>i!==skip&&x<o[2]+o[4]&&x+w>o[2]&&y<o[3]+o[5]&&y+h>o[3]);
const fits=(l,x,y,w,h)=>x>=0&&y>=0&&x+w<=l.c&&y+h<=l.r;
const has=(k,t,a)=>L[k].w.some(w=>w[0]===t&&w[1]===a);
const mark=()=>{hist.push(JSON.stringify(L));if(hist.length>40)hist.shift()};
function addW(k,t,a){const l=L[k]; if(k==='c'){l.w.push([t,a,t==='chart'?2:1]);return}
  const w=t==='chart'&&k==='h'?2:1,spot=()=>{for(let y=0;y<l.r;y++)for(let x=0;x+w<=l.c;x++)if(!hits(l,x,y,w,1,-1).length)return[x,y]};
  let s=spot();while(!s){if(k==='h'?l.c<12:l.r>=7&&l.c<4)l.c++;else l.r++;s=spot()}l.w.push([t,a,...s,w,1])}
function dropW(k,i){const l=L[k];l.w.splice(i,1);if(k!=='c')trim(l)}
function trim(l){ // 통째로 빈 줄만 없앤다. 남은 항목의 순서는 그대로 둔다
  for(let x=l.c-1;x>=0&&l.c>1;x--)if(!hits(l,x,0,1,l.r,-1).length){l.w.forEach(w=>{if(w[2]>x)w[2]--});l.c--}
  for(let y=l.r-1;y>=0&&l.r>1;y--)if(!hits(l,0,y,l.c,1,-1).length){l.w.forEach(w=>{if(w[3]>y)w[3]--});l.r--}}
const lay=()=>L[kind(edit)], EP={h:'b',v:'r',c:'tl'};
function startEdit(k){hover=peek=null;stopDemo();view='glance';edit=EP[k];hist=[];wasWin=!win.hidden;win.hidden=true;drawEdit();paint()}
function endEdit(){edit=null;$('edit').hidden=true;win.hidden=!wasWin;save();if(wasWin)drawPage();paint()}
function reEdit(){drawEdit();paint();save()}
function drawEdit(){
  const k=kind(edit),l=lay(),ad=(t,a,n)=>`<button class="btn" data-add="${t}:${a}" ${has(k,t,a)?'disabled':''}>${n}</button>`;
  $('edit').hidden=false;$('edit').innerHTML=`<div class="er"><h2>상자 배치 편집</h2><div class="seg">${[['h','위·아래'],['v','왼쪽·오른쪽'],['c','꼭짓점']].map(o=>`<button data-k="${o[0]}" aria-pressed="${k===o[0]}">${o[1]}</button>`).join('')}</div></div>
  <div class="er"><span>고리</span>${Object.keys(AIS).map(a=>ad('ring',a,AIS[a].n)).join('')}</div><div class="er"><span>정보</span>${Object.keys(WN).map(t=>ad(t,'',WN[t])).join('')}</div>
  <div class="er">${k==='c'?`<p>끌어서 순서를 바꾸고, 오른쪽 아래를 눌러 길이를 바꿉니다. ${S.cshape==='rect'?'줄 수는 사각형이 꽉 차도록':'꺾이는 곳은 마우스 위치에 따라'} 저절로 정해집니다</p>`:`<span>칸 수</span>가로 <button class="btn" data-sz="c:-1" aria-label="가로 줄이기">-</button>${l.c}<button class="btn" data-sz="c:1" aria-label="가로 늘리기">+</button> 세로 <button class="btn" data-sz="r:-1" aria-label="세로 줄이기">-</button>${l.r}<button class="btn" data-sz="r:1" aria-label="세로 늘리기">+</button><div style="flex:1"></div>`}<button class="btn" data-e="undo" ${hist.length?'':'disabled'}>되돌리기</button><button class="btn" data-e="base">처음 배치로</button><button class="btn ink" data-e="done">완료</button></div>`;
}
$('edit').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const d=b.dataset,l=lay(),k=kind(edit);
  if(d.k){edit=EP[d.k];drawEdit();paint();return} if(d.e==='done'){endEdit();return} if(d.e==='undo'){L=JSON.parse(hist.pop());reEdit();return}
  if(d.e==='base'){mark();L[k]=clone(LAYOUTS.base[k]);reEdit();return}
  if(d.sz){const[a,n]=d.sz.split(':'),v=l[a]+ +n,min=Math.max(1,...l.w.map(w=>a==='c'?w[2]+w[4]:w[3]+w[5]));if(v<min){hint('놓인 항목이 있어 더 줄일 수 없습니다. 먼저 옮기거나 빼 주세요');return}if(v>(a==='c'?12:8))return;mark();l[a]=v;reEdit();return}
  if(d.add){const[t,a]=d.add.split(':');mark();addW(k,t,a);reEdit()}});
let D=null;
box.addEventListener('pointerdown',e=>{if(!edit||e.target.closest('[data-rm]'))return;const el=e.target.closest('.w');if(!el)return;const i=+el.dataset.i,rs=!!e.target.closest('.rs'),k=kind(edit),q=P.get(el.dataset.key);
  if(rs&&k==='c'){const w=lay().w[i],m=TYPES[w[0]][2];mark();w[2]=w[2]%Math.min(3,m)+1;reEdit();return}
  D={el,i,rs,k,x:e.clientX,y:e.clientY,px:q.x.x,py:q.y.x,w:[...lay().w[i]]};el.setPointerCapture(e.pointerId);el.classList.add('drag');D.drop=document.createElement('div');D.drop.className='drop';D.drop.hidden=true;box.append(D.drop);e.preventDefault();el.focus({preventScroll:true})});
box.addEventListener('pointermove',e=>{if(!D)return;const l=lay(),Y=cur.lay,s=Y.s,dx=(e.clientX-D.x)/s,dy=(e.clientY-D.y)/s,put=(x,y,w,h,ok)=>{D.drop.hidden=false;D.drop.className='drop'+(ok?'':' no');Object.assign(D.drop.style,{width:w+'px',height:h+'px',transform:`translate(${Y.ox+x*s}px,${Y.oy+y*s}px) scale(${s})`})};
  if(!D.rs)D.el.style.transform=`translate(${D.px+dx*s}px,${D.py+dy*s}px) scale(${s})`;
  if(D.k==='c'){const[mx,my]=loc(e);let b=null,bd=1e9;for(const i of Y.items){const d=Math.hypot(Y.ox+(i.x+i.w/2)*s-mx,Y.oy+(i.y+i.h/2)*s-my);if(d<bd){bd=d;b=i}}D.to=b.i;put(b.x,b.y,b.w,b.h,true);return}
  const gx=Math.round(dx/SX),gy=Math.round(dy/SY),[t,,x,y,w,h]=D.w,m=TYPES[t],top=D.k==='h'?HD+4:PT;
  const n=D.rs?[x,y,clamp(w+gx,m[0],m[2]),clamp(h+gy,m[1],m[3])]:[clamp(x+gx,0,l.c-w),clamp(y+gy,0,l.r-h),w,h],o=hits(l,...n,D.i);
  D.swap=!D.rs&&o.length===1&&o[0][4]===w&&o[0][5]===h?o[0]:null;D.ok=fits(l,...n)&&(!o.length||!!D.swap);D.n=n;put(PX+n[0]*SX,top+n[1]*SY,px(n[2]),py(n[3]),D.ok)});
box.addEventListener('pointerup',()=>{if(!D)return;const w=lay().w;
  if(D.k==='c'){if(D.to!==undefined&&D.to!==D.i){mark();const[o]=w.splice(D.i,1);w.splice(D.to,0,o)}}
  else if(D.n&&D.ok&&String(D.n)!==String(D.w.slice(2))){mark();if(D.swap){D.swap[2]=D.w[2];D.swap[3]=D.w[3]}w[D.i].splice(2,4,...D.n)} D=null;reEdit()});
box.addEventListener('pointercancel',()=>{if(D){D=null;reEdit()}});
box.addEventListener('click',e=>{const r=e.target.closest('[data-rm]');if(edit&&r){if(lay().w.length<2){hint('상자에는 항목이 하나는 있어야 합니다');return}mark();dropW(kind(edit),+r.dataset.rm);reEdit()}});
box.addEventListener('keydown',e=>{const el=e.target.closest('.w');if(!edit||!el)return;const i=+el.dataset.i,k=kind(edit),l=lay(),w=l.w[i],key=el.dataset.key,d={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];
  if((e.key==='Delete'||e.key==='Backspace')&&l.w.length>1){mark();dropW(k,i);reEdit();return} if(!d)return;e.preventDefault();
  if(k==='c'){const j=i+(d[0]||-d[1]);if(j>=0&&j<l.w.length){mark();[l.w[i],l.w[j]]=[l.w[j],l.w[i]];reEdit()}}
  else{const x=w[2]+d[0],y=w[3]+d[1];if(fits(l,x,y,w[4],w[5])&&!hits(l,x,y,w[4],w[5],i).length){mark();w[2]=x;w[3]=y;reEdit()}}
  box.querySelector(`[data-key="${key}"]`)?.focus()});
addEventListener('keydown',e=>{if(e.key!=='Escape')return;closePop();if(edit)endEdit();else if(demoRun)stopDemo()});

/* 테두리 선(2.3 모습 요약) */
function drawLines(){
  const s=$('lines'),W=stage.clientWidth,H=stage.clientHeight; s.style.display=S.mode==='box'?'none':''; if(S.mode==='box')return;
  const t=S.thick,seg={claude:[0,t/2,W,0],gemini:[0,H-t/2,W,0],codex:[t/2,0,0,H],grok:[W-t/2,0,0,H]};
  s.innerHTML=Object.entries(seg).map(([a,[x,y,dx,dy]])=>{const v=val(used(a,0))/100;return (S.track?`<path d="M${x} ${y}l${dx} ${dy}" stroke="${AIS[a].c}" stroke-opacity=".25" stroke-width="${t}"/>`:'')+`<path d="M${x} ${y}l${dx*v} ${dy*v}" stroke="${AIS[a].c}" stroke-opacity="${1-S.lineClear/100}" stroke-width="${t}"/>`}).join('');
}

/* 설정 창 */
let q='',hitKey='';
// 기기마다 쓰는 말로 바꾼다. 맥 화면에는 맥 용어만, Windows 화면에는 Windows 용어만 보인다
const WORDS={win:[['⌃ ⌥ U','Ctrl + Alt + U'],['⌥ Space','Alt + Shift + Space'],['⌃ `','Ctrl + `'],['⌥ Option (Alt)','Alt'],['⌃ Control','Ctrl'],['⌘ Command (Win)','Windows 키'],['⇧ Shift','Shift'],['⌥','Alt '],['Dock과 작업 표시줄','작업 표시줄'],['메뉴바·작업 표시줄','작업 표시줄'],['메뉴나 Dock 팝업','시작 메뉴나 알림 창'],['메뉴바에서 이어짐','작업 표시줄에서 이어짐'],['메뉴바처럼','작업 표시줄처럼'],['Dock','작업 표시줄'],['모서리와 노치','모서리'],['메뉴바','트레이']],mac:[['⌥ Option (Alt)','⌥ Option'],['⌘ Command (Win)','⌘ Command'],['Dock과 작업 표시줄','Dock'],['메뉴바·작업 표시줄','메뉴바']]};
const say=h=>WORDS[os()==='win'?'win':'mac'].reduce((t,[a,b])=>t.replaceAll(a,b),h);
function drawSide(){
  let h=`<input id="find" type="search" placeholder="설정 찾기" aria-label="설정 찾기" value="${q.replace(/"/g,'&quot;')}">`;
  if(q.trim()){const r=[];PAGES.forEach(p=>p[1]&&p[3].forEach(([sec,rows])=>rows.forEach(x=>Array.isArray(x)&&x[2]&&(!x[5]||x[5](S,os()))&&(x[2]+' '+(x[3]||'')+' '+p[1]).includes(q.trim())&&r.push([p[0],x[1],x[2],p[1]]))));
    h+=r.slice(0,12).map(x=>`<button class="nav res" data-go="${x[0]}" data-hit="${x[1]}"><span>${x[2]}<small>${x[3]}</small></span></button>`).join('')||'<h3>맞는 설정이 없습니다</h3>'}
  else h+=PAGES.map(p=>p[1]?`<button class="nav ${p[0]===PAGE?'on':''}" data-go="${p[0]}">${p[1]}</button>`:`<h3>${p[0]}</h3>`).join('')+`<div class="st">${AIS[urgent()].n} ${val(used(urgent(),0))}% ${S.fill==='remain'?'남음':'사용'}<small>${AIS[urgent()].items[0][2]} 뒤 초기화</small></div>`;
  $('side').innerHTML=say(h);
}
const PL={t:'위',b:'아래',l:'왼쪽',r:'오른쪽',tl:'왼쪽 위',tr:'오른쪽 위',bl:'왼쪽 아래',br:'오른쪽 아래'};
const special={
  map:()=>`<div class="row"><div class="l" style="flex-basis:100%"><div class="map">${Object.entries(PL).map(([p,n])=>`<button class="${p.length>1?'c '+p:p}" data-place="${p}" aria-pressed="${S.places.includes(p)}">${n}</button>`).join('')}</div></div></div>`,
  info:()=>{const I=[...Object.keys(AIS).map(a=>['ring',a,AIS[a].n+' 고리']),...Object.keys(WN).map(t=>[t,'',WN[t]])],H={chart:'가장 급한 한도의 지난 흐름',reset:'가장 먼저 풀리는 한도',pace:'지금 속도로 다 쓰는 시각',tokens:'로컬 기록 읽기를 허락했을 때',tools:'자세히, 고정, 새로고침, 설정'};
    return `<div class="row"><div class="l">어느 자리의 상자</div><div class="seg">${[['h','위·아래'],['v','왼쪽·오른쪽'],['c','꼭짓점']].map(o=>`<button data-info="${o[0]}" aria-pressed="${infoK===o[0]}">${o[1]}</button>`).join('')}</div></div>`+I.map(([t,a,n])=>`<div class="row"><div class="l">${n}${H[t]?`<small>${H[t]}</small>`:''}</div><button class="sw" role="switch" data-w="${t}:${a}" aria-checked="${has(infoK,t,a)}" aria-label="${n}"></button></div>`).join('')+`<div class="row"><div class="l">놓는 자리와 크기</div><button class="btn ink" data-b="edit:cur">상자에서 직접 옮기기</button></div>`},
  accounts:()=>Object.entries(AIS).map(([a,v])=>`<div class="row"><i class="dot" style="background:${v.c}"></i><div class="l">${v.n}<small>${v.acc} 계정, ${v.plan}${failed(a)?', 읽기 실패':''}</small></div><button class="btn">이름 바꾸기</button><button class="btn">로그아웃</button></div>`).join('')+`<div class="row"><div class="l">계정 추가</div>${AIOPT.map(o=>`<button class="btn">${o[1]}</button>`).join('')}</div>`,
  items:()=>{const C=['상자','선','카드','미니 차트','분석'];return `<table class="tbl"><thead><tr><th>한도</th>${C.map(c=>`<th>${c}</th>`).join('')}</tr></thead><tbody>${order.map(a=>`<tr class="g"><td colspan="6">${AIS[a].n}</td></tr>`+AIS[a].items.map((it,i)=>`<tr><td>${it[0]} <span style="color:var(--muted)">${val(used(a,i))}%</span></td>${C.map((c,j)=>{const k=a+i+j,on=k in show?show[k]:j!==3||!i;return `<td><input type="checkbox" data-show="${k}" ${on?'checked':''} aria-label="${AIS[a].n} ${it[0]} ${c}"></td>`}).join('')}</tr>`).join('')).join('')}</tbody></table>`},
  order:()=>order.map((a,i)=>`<div class="row"><div class="l">${AIS[a].n}</div><button class="btn" data-up="${i}" ${i?'':'disabled'}>위로</button><button class="btn" data-up="${i+1}" ${i<order.length-1?'':'disabled'}>아래로</button></div>`).join(''),
  segs:()=>[['claude','위'],['gemini','아래'],['codex','왼쪽'],['grok','오른쪽']].map(([a,d])=>`<div class="row"><i class="dot" style="background:${AIS[a].c}"></i><div class="l">${AIS[a].n}</div><select class="f" aria-label="${AIS[a].n} 자리">${['위','아래','왼쪽','오른쪽','숨김'].map(o=>`<option ${o===d?'selected':''}>${o}</option>`).join('')}</select><button class="btn">색</button></div>`).join(''),
};
const FORM_ART={slime:'<path d="M22 0q5 0 5 5v9q0 5 5 5h32q5 0 5-5V5q0-5 5-5z" fill="#000"/><circle cx="40" cy="9" r="4" fill="none" stroke="#fff" stroke-width="2"/><circle cx="56" cy="9" r="4" fill="none" stroke="#fff" stroke-width="2"/>',line:'<path d="M1 1h70" stroke="#d97857" stroke-width="3"/><path d="M1 55h84" stroke="#4285f5" stroke-width="3"/><path d="M1 1v18" stroke="#0fa380" stroke-width="3"/><path d="M95 1v42" stroke="#7d8294" stroke-width="3"/>'};
FORM_ART.both=FORM_ART.line+FORM_ART.slime;FORM_ART.press='<path d="M36 0q3 0 4 4t5 4h6q4 0 5-4t4-4z" fill="#000"/><path d="M46 14l0 13 3.5-3 2.5 5 2.5-1.3-2.5-4.7h4.5z" fill="#000"/>';FORM_ART.mod='<path d="M22 0q5 0 5 5v9q0 5 5 5h32q5 0 5-5V5q0-5 5-5z" fill="#000"/>'+'<circle cx="40" cy="9" r="4" fill="none" stroke="#fff" stroke-width="2"/><circle cx="56" cy="9" r="4" fill="none" stroke="#fff" stroke-width="2"/><rect x="38" y="30" width="20" height="17" rx="4" fill="#fff"/><path d="M42.5 35h3l5 7h3.5M50 35h4" fill="none" stroke="#111" stroke-width="1.6"/>';FORM_ART.keys='<path d="M96 12q0 4-4 4H78q-5 0-5 5v14q0 5 5 5h14q4 0 4 4z" fill="#000"/><circle cx="85" cy="28" r="5" fill="none" stroke="#fff" stroke-width="2"/><rect x="14" y="20" width="17" height="17" rx="4" fill="#fff"/><rect x="35" y="20" width="17" height="17" rx="4" fill="#fff"/><path d="M19 30l3.5-4 3.5 4M40 25v4q0 3 3.5 3t3.5-3v-4" fill="none" stroke="#111" stroke-width="1.6"/>';FORM_ART.mouse='<rect x="28" y="22" width="44" height="24" rx="7" fill="#000"/><circle cx="42" cy="34" r="5" fill="none" stroke="#fff" stroke-width="2"/><circle cx="58" cy="34" r="5" fill="none" stroke="#fff" stroke-width="2"/><path d="M46 5l0 13 3.5-3 2.5 5 2.5-1.3-2.5-4.7h4.500z" fill="#111" stroke="#fff" stroke-width="1"/>';FORM_ART.notch='<path d="M36 0h24v6q0 3-3 3H39q-3 0-3-3z" fill="#000"/><path d="M30 0v16h36V0" fill="none" stroke="#777" stroke-dasharray="3 2"/><path d="M0 14q4 0 4 4 0 0 6 0t6 5v14q0 5-6 5H4q0 4-4 4z" fill="#000"/>';
let PTAB='kit',UNDO=null,mine=[]; try{mine=JSON.parse(localStorage.getItem(KEY+'-mine'))||[]}catch{}
const keep=()=>{try{localStorage.setItem(KEY+'-mine',JSON.stringify(mine))}catch{}}, eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const PS={KITS,FORMS,RINGS,COLORS,BOXES,LAYS}, same=p=>Object.entries(p.s||{}).every(([k,v])=>eq(S[k],v))&&(!p.lay||eq(L,LAYOUTS[p.lay]));
const pcard=(g,i,p,art)=>`<button class="pc" data-ps="${g}:${i}" aria-pressed="${same(p)}"><span class="art">${art}</span><b>${p.n}</b><small>${p.d||''}</small></button>`;
const cards=(g,art,dark)=>`<div class="pg${dark?' dark':''}">${PS[g].map((p,i)=>os()==='win'&&p.s?.mat==='glass'?'':pcard(g,i,p,art(p))).join('')}</div>`;
const scr=x=>`<svg viewBox="0 0 96 56" class="scr" preserveAspectRatio="none">${x}</svg>`;
const boxArt=(o,inner)=>{const R=(o.fitR?os()==='win'?12:26:o.radius)*.6,m=mat(o),c=tint(m,o,1);return `<span class="bx ${look(m)}${m!=='solid'||o.blur&&o.clear?' bl':''}" style="background:${c};border-radius:0 0 ${R}px ${R}px"><i style="--f:${o.flare*.45}px;--k:${c}"></i>${inner}</span>`};
const layArt=k=>{const g=LAYOUTS[k].h,u=Math.min(17,104/g.c,60/g.r);return `<svg width="${g.c*u}" height="${g.r*u}" viewBox="0 0 ${g.c*20} ${g.r*20}">${g.w.map(([t,,x,y,w,h])=>t==='ring'?`<circle cx="${(x+w/2)*20}" cy="${(y+h/2)*20}" r="${Math.min(w,h)*10-4}" fill="none" stroke="#fff" stroke-width="${2.5*Math.min(w,h)}"/>`:t==='chart'?`<path d="M${x*20+3} ${y*20+14}l${w*5-2}-6 ${w*5-2} 4 ${w*5-2}-7 ${w*5-2} 5" fill="none" stroke="#fff" stroke-width="2"/>`:`<rect x="${x*20+3}" y="${y*20+3}" width="${w*20-6}" height="${h*20-6}" rx="4" fill="#fff" fill-opacity="${t==='tools'?.25:.5}"/>`).join('')}</svg>`};
const hub={
  kit:['한 벌',()=>cards('KITS',p=>p.s.mode==='line'?scr(FORM_ART.line):(p.s.mode==='both'?'<i class="edge"></i>':'')+boxArt(p.s,['claude','codex'].map(a=>ring(a,42,{...S,...p.s})).join('')))],
  form:['여는 형태',()=>cards('FORMS',p=>scr(FORM_ART[p.a]))],
  ring:['고리 모양',()=>cards('RINGS',p=>ring('claude',54,{...S,...p.s}),1)],
  color:['고리 색',()=>cards('COLORS',p=>['claude','codex'].map(a=>ring(a,46,{...S,...p.s})).join(''),1)],
  box:['상자',()=>cards('BOXES',p=>boxArt(p.s,ring('claude',42)+ring('gemini',42)))],
  lay:['배치',()=>cards('LAYS',p=>layArt(p.lay),1)],
  mine:['내 프리셋',()=>`<div class="card"><div class="row"><div class="l">지금 상태 저장<small>형태, 고리, 색, 상자, 배치를 통째로 저장합니다</small></div><input class="f" id="mineName" maxlength="20" placeholder="이름" aria-label="프리셋 이름"><button class="btn ink" data-mine="save">저장</button></div>${mine.map((m,i)=>`<div class="row"><div class="l">${m.n.replace(/[&<>"]/g,c=>`&#${c.charCodeAt()};`)}<small>${m.t} 저장</small></div><button class="btn" data-mine="load:${i}">불러오기</button><button class="btn" data-mine="del:${i}">삭제</button></div>`).join('')||'<div class="row"><div class="l"><small>아직 저장한 프리셋이 없습니다</small></div></div>'}</div><div class="card"><div class="row"><div class="l">처음 상태로<small>저장한 프리셋은 남습니다</small></div><button class="btn" data-b="reset">초기화</button></div></div>`],
};
special.hub=()=>`<div class="hub"><div class="hubbar"><div class="seg" role="group" aria-label="프리셋 종류">${Object.entries(hub).map(([k,v])=>`<button data-pt="${k}" aria-pressed="${PTAB===k}">${v[0]}</button>`).join('')}</div>${UNDO?`<button class="btn" data-mine="undo">되돌리기</button>`:''}</div>${hub[PTAB][1]()}</div>`;
special.cornerPs=()=>`<div class="pg two">${[['bend','ㄱ자로 꺾기','가로와 세로에 함께 걸치고, 마우스를 따라 꺾이는 곳이 바뀝니다','M0 0H122Q114 0 114 8V22Q114 30 106 30H38Q30 30 30 38V64Q30 72 22 72H8Q0 72 0 80Z',[[15,15],[39,15],[63,15],[87,15],[15,39],[15,58]]],['rect','사각형','꼭짓점에 네모난 상자가 붙고, 정보가 줄을 맞춰 꽉 찹니다','M0 0H112Q104 0 104 8V46Q104 54 96 54H8Q0 54 0 62Z',[[15,15],[39,15],[63,15],[87,15],[15,39],[39,39],[63,39],[87,39]]]].map(([v,n,d,q,c])=>`<button class="pc" data-seg="cshape" data-v="${v}" aria-pressed="${S.cshape===v}"><span class="art"><svg viewBox="0 0 280 80" class="scr" preserveAspectRatio="xMinYMin slice"><path d="${q}" fill="#000"/>${c.map(([x,y])=>`<circle cx="${x}" cy="${y}" r="7" fill="none" stroke="#fff" stroke-width="3"/>`).join('')}</svg></span><b>${n}</b><small>${d}</small></button>`).join('')}</div>`;
// 메뉴바·Dock과 만나는 방법 그림. 100x57 화면
const wayArt=(d,extra)=>`<svg viewBox="0 0 100 57" class="scr" preserveAspectRatio="none">${d}${extra||''}</svg>`,rg=(x,y)=>[0,1,2].map(i=>`<circle cx="${x+i*11}" cy="${y}" r="3.4" fill="none" stroke="#fff" stroke-width="1.6"/>`).join('');
const dk=o=>`<rect x="30" y="46" width="40" height="8" rx="3" fill="#fff" fill-opacity="${o}"/>`,mb=(o,t)=>`<rect width="100" height="7" fill="#1d3550" fill-opacity="${o}"/>${t?'<path d="M5 3.5h8M17 3.5h6M27 3.5h6M37 3.5h6" stroke="#fff" stroke-width="1.8"/>':''}`;
const dockArt={behind:['뒤로 솟기','화면 끝에서 솟아 Dock 뒤를 채우고, 정보는 Dock 위쪽에만 보입니다',()=>'<path d="M14 57q6 0 6-6V31q0-5 5-5h50q5 0 5 5v20q0 6 6 6z" fill="#000"/>'+rg(39,36)+dk(.45)],above:['바깥에 띄우기','Dock을 피해 떨어진 상자로 뜹니다',()=>'<rect x="22" y="24" width="56" height="18" rx="5" fill="#000"/>'+rg(39,33)+dk(.6)],cover:['덮고 솟기','Dock을 가리고 그 자리에 정보를 보입니다',()=>dk(.6)+'<path d="M14 57q6 0 6-6V39q0-5 5-5h50q5 0 5 5v12q0 6 6 6z" fill="#000"/>'+rg(39,46)],side:['옆으로 비키기','Dock 옆 빈자리에서 솟습니다',()=>dk(.6)+'<path d="M0 57V38q0-4 4-4h18q5 0 5 5v12q0 6 3 6z" fill="#000"/><circle cx="8" cy="46" r="3.4" fill="none" stroke="#fff" stroke-width="1.6"/><circle cx="19" cy="46" r="3.4" fill="none" stroke="#fff" stroke-width="1.6"/>'],hide:['띄우지 않기','Dock 자리에서는 열리지 않습니다',()=>dk(.6)]};
const menuArt={cover:['덮고 솟기','화면 맨 위에서 솟습니다. 열려 있는 동안 그 자리의 메뉴바가 가려집니다',()=>mb(.35,1)+'<path d="M2 0q6 0 6 6v11q0 5 5 5h37q5 0 5-5V6q0-6 6-6z" fill="#000"/>'+rg(20,11)],behind:['글자 뒤로 솟기','화면 맨 위에서 솟되 메뉴 글자는 그 위에 남고, 정보는 그 아래에 보입니다',()=>'<path d="M2 0q6 0 6 6v18q0 5 5 5h37q5 0 5-5V6q0-6 6-6z" fill="#000"/>'+rg(20,18)+mb(.35,1)],below:['메뉴바에서 이어지기','메뉴바와 같은 색으로, 메뉴바가 아래로 늘어난 것처럼 솟습니다',()=>mb(.35,1)+'<path d="M2 7q6 0 6 6v10q0 5 5 5h37q5 0 5-5V13q0-6 6-6z" fill="#1d3550" fill-opacity=".6"/>'+rg(20,18)]};
const ways=(k,A,keys)=>`<div class="pg three">${keys.map(v=>`<button class="pc" data-seg="${k}" data-v="${v}" aria-pressed="${S[k]===v}"><span class="art">${wayArt(A[v][2]())}</span><b>${A[v][0]}</b><small>${A[v][1]}</small></button>`).join('')}</div>`;
special.dockPs=()=>ways('dockWay',dockArt,os()==='win'?['behind','above','cover']:Object.keys(dockArt)).replaceAll('Dock',os()==='win'?'작업 표시줄':'Dock');
special.menuPs=()=>os()==='win'?'':ways('menuWay',menuArt,Object.keys(menuArt));
special.matPs=()=>{const w=os()==='win',C=[['solid','검은 슬라임','투명도를 올리면 뒤가 비칩니다'],['bar',w?'작업 표시줄과 같은 색':'메뉴바와 같은 색',w?'작업 표시줄이 늘어난 것처럼 이어집니다':'메뉴바가 늘어난 것처럼 이어집니다'],...(w?[]:[['glass','유리 슬라임','맥의 유리 디자인. 뒤가 흐리게 비치고 가장자리가 빛납니다']])];
  return `<div class="pg three">${C.map(([v,n,d])=>`<button class="pc" data-seg="mat" data-v="${v}" aria-pressed="${mat()===v||v==='glass'&&mat()==='light'}"><span class="art">${boxArt({mat:v,tone:S.tone,clear:0,fitR:true,flare:20},ring('claude',42)+ring('codex',42))}</span><b>${n}</b><small>${d}</small></button>`).join('')}</div>`};
special.layPs=()=>hub.lay[1]();
function usePreset(p){UNDO={S:clone(S),L:clone(L)};Object.assign(S,clone(p.s||p.S||{}));if(p.lay)L=clone(LAYOUTS[p.lay]);if(p.L)L=clone(p.L);view='glance';hover=peek=null;apply()}
function mineDo(v){const[c,i]=v.split(':');
  if(c==='undo'){Object.assign(S,UNDO.S);L=UNDO.L;UNDO=null;hover=peek=null;apply();return}
  if(c==='save'){const n=$('mineName').value.trim();if(!n){hint('프리셋 이름을 적어 주세요');$('mineName').focus();return}const d=new Date();mine.push({n,t:`${d.getMonth()+1}월 ${d.getDate()}일`,S:clone(S),L:clone(L)});keep();hint(`'${n}' 프리셋을 저장했습니다`)}
  if(c==='load'){usePreset(mine[i]);return}
  if(c==='del'){mine.splice(i,1);keep()}
  redraw()}
special.ringPv=()=>{const a=ringPlan('claude').list.length?'claude':'codex',{list}=ringPlan(a);return `<div class="rpv" id="rpv"><div>${ring(a,132)}</div><ul>${list.map((x,i)=>`<li><i style="background:${x.c}"></i>${AIS[a].items[x.i][0]} ${val(x.u)}%<small>${x.main?'메인':'보조'}${list.length>1&&S.ov!=='over'?i===0?', 가장 바깥':i===list.length-1?', 가장 안쪽':', 가운데':''}</small></li>`).join('')}${S.pace?'<li><i style="background:#fff;width:3px"></i>고르게 쓸 때의 지점</li>':''}</ul><div class="sm">${order.map(b=>`<span>${ring(b,54)}<small>${AIS[b].n}</small></span>`).join('')}</div></div>`};
special.swatch=()=>`<div class="row"><div class="l">메인 고리 색</div><div class="sws">${['#ffffff','#4ab4b7','#4a82e8','#409332','#f4b854','#ee6c75','#dab2f4'].map(c=>`<button data-col="${c}" style="background:${c}" aria-label="${c}" aria-pressed="${S.color===c}"></button>`).join('')}<input type="color" data-c="color" value="${S.color}" aria-label="메인 고리 색 직접 고르기"></div></div>`;
special.aiCol=()=>`<div class="row"><div class="l">AI별 메인 색</div><div class="cols">${order.map(a=>`<label><input type="color" data-ac="${a}" value="${baseC(a,{...S,ringColor:'ai'})}">${AIS[a].n}</label>`).join('')}</div></div>`;
special.device=()=>{const d={notch:['노치','노치 크기를 읽어 옵니다. 다이나믹 아일랜드 설정은 숨깁니다'],island:['다이나믹 아일랜드','노치 설정은 숨기고 아래 설정을 켭니다'],mac:['없음','외장 모니터나 노치 없는 Mac입니다. 관련 설정을 숨깁니다'],win:['없음','Windows에서는 관련 설정을 숨깁니다']}[os()];return `<div class="row"><div class="l">이 화면의 카메라 영역<small>${d[1]}</small></div><b class="tag">${d[0]}</b></div>`};
function row(r){
  if(typeof r==='object'&&!Array.isArray(r))return r.if(S)?special[r.x]():'';
  if(!Array.isArray(r))return special[r]();
  if(r[5]&&!r[5](S,os()))return'';
  const[t,k,l,h,o]=r,id='s-'+k; let c='';
  if(t==='sw')c=`<button class="sw" role="switch" aria-checked="${!!S[k]}" data-sw="${k}" aria-label="${l}"></button>`;
  if(t==='seg')c=`<div class="seg" role="group" aria-label="${l}">${o.map(x=>`<button data-seg="${k}" data-v="${x[0]}" aria-pressed="${S[k]===x[0]}">${x[1]}</button>`).join('')}</div>`;
  if(t==='rng')c=`<div class="rng"><input type="range" id="${id}" data-rng="${k}" min="${o[0]}" max="${o[1]}" step="${o[2]}" value="${S[k]}" aria-label="${l}"><output>${S[k]}${o[3]}</output></div>`;
  if(t==='col')c=`<div class="cols">${o.map(x=>`<label><input type="color" data-c="${x[0]}" value="${S[x[0]]}">${x[1]}</label>`).join('')}</div>`;
  if(t==='sel')c=`<select class="f" id="${id}" data-sel="${k}" aria-label="${l}">${o.map(x=>`<option value="${x[0]}" ${S[k]===x[0]?'selected':''}>${x[1]}</option>`).join('')}</select>`;
  if(t==='btn')c=o.map(x=>`<button class="btn ${x[2]||''}" data-b="${x[1]||''}">${x[0]}</button>`).join('');
  return `<div class="row ${hitKey===k?'hit':''}"><div class="l">${l}${h?`<small>${h}</small>`:''}</div>${c}</div>`;
}
function drawPage(){
  const p=PAGES.find(x=>x[0]===PAGE&&x[1]),live=['open','place','look','ring','layout'].includes(PAGE);
  $('page').innerHTML=say(`<h1>${p[1]}</h1><p class="sub">${p[2]}</p>`+(live?`<div class="card">${row(sw('preview','상자를 열어 두고 바꾸기','이 화면을 보는 동안 상자가 열려 있습니다'))}</div>`:'')+p[3].map(([s,rows])=>{const h=rows.map(row).join('');return h?`${s?`<h2>${s}</h2>`:live?'<h2></h2>':''}<div class="card${/^<div class="(pg|rpv|hub)/.test(h)?' bare':''}">${h}</div>`:''}).join(''));
  if(hitKey){$('page').querySelector('.hit')?.scrollIntoView({block:'center'});hitKey=''}
}
function redraw(){ // 고른 값에 따라 보이는 항목이 달라지므로 다시 그리되 스크롤과 초점은 지킨다
  const p=$('page'),y=p.scrollTop,f=document.activeElement,d=f&&p.contains(f)?Object.entries(f.dataset).map(([k,v])=>`[data-${k.replace(/[A-Z]/g,c=>'-'+c.toLowerCase())}="${v}"]`).join(''):''; drawPage();p.scrollTop=y;if(d)p.querySelector(d)?.focus({preventScroll:true})}
function apply(pg=true){
  const dark=S.look==='dark'||S.look==='system'&&matchMedia('(prefers-color-scheme:dark)').matches; stage.dataset.look=dark?'dark':'light';
  const m=mat(),lk=look(m); stage.dataset.mat=lk;stage.dataset.rim=+(m==='glass'||m==='light'); const gl=$('mt').querySelector('[value=glass]');gl.hidden=gl.disabled=os()==='win';$('mt').querySelector('[value=bar]').textContent=os()==='win'?'작업 표시줄과 같은 색':'메뉴바와 같은 색';$('mt').value=m==='light'?'glass':m; $('bg').style.background=tint(m,S);
  $('bg').style.backdropFilter=$('bg').style.webkitBackdropFilter=m==='solid'?(S.blur&&S.clear?'blur(18px)':'none'):m==='bar'&&os()==='win'?'none':lk==='light'?'blur(20px) saturate(1.8) brightness(1.12)':m==='bar'?'blur(16px) saturate(1.3)':'blur(20px) saturate(1.8) brightness(.82)';
  const a=S.iconAi; $('mbRing').innerHTML=`<svg width="16" height="16" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6" fill="none" stroke="#fff6" stroke-width="3"/><circle cx="8" cy="8" r="6" fill="none" stroke="#fff" stroke-width="3" stroke-dasharray="${val(used(a,0))*.377} 40" transform="rotate(-90 8 8)"/></svg>${S.pct?val(used(a,0))+'%':''}`;
  measure(); stage.classList.toggle('guide',!win.hidden&&PAGE==='place'&&S.notch!=='over'); stage.dataset.dockway=S.dockWay;stage.dataset.menuway=S.menuWay;stage.style.setProperty('--ng',S.notchGap+'px');stage.style.setProperty('--iw',S.islW+'px');stage.style.setProperty('--ih',S.islH+'px'); drawLines(); if(pg)redraw(); else{const v=$('rpv');if(v)v.outerHTML=special.ringPv()} drawSide(); if(edit)drawEdit(); paint(); save();
}
$('open').onclick=()=>{stopDemo();openWin()};
function openWin(){win.hidden=false;pinned=false;hover=peek=null;view='glance';apply()}
$('dockApp').onclick=()=>win.hidden?openWin():($('winClose').click());
$('winClose').onclick=()=>{win.hidden=true;apply(false)};
$('side').addEventListener('click',e=>{const b=e.target.closest('[data-go]');if(!b)return;PAGE=b.dataset.go;hitKey=b.dataset.hit||'';if(PAGE==='layout')pv={h:'t',v:'l',c:'tl'}[infoK];drawPage();if(!hitKey)$('page').scrollTop=0;apply(false)});
$('side').addEventListener('input',e=>{if(e.target.id!=='find'||e.isComposing)return;q=e.target.value;drawSide();const f=$('find');f.focus();f.setSelectionRange(q.length,q.length)});
$('side').addEventListener('compositionend',e=>{q=e.target.value;setTimeout(()=>{drawSide();const f=$('find');f.focus();f.setSelectionRange(q.length,q.length)})});
$('page').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const d=b.dataset;
  if(d.sw){S[d.sw]=!S[d.sw];apply()}
  else if(d.ps){const[g,i]=d.ps.split(':');usePreset(PS[g][i])}
  else if(d.pt){PTAB=d.pt;redraw();$('page').scrollTop=0}
  else if(d.mine)mineDo(d.mine)
  else if(d.col){S.color=d.col;S.ringColor='one';apply()}
  else if(d.seg){S[d.seg]=d.v;if(d.seg==='mat'&&os()!=='win'){if(d.v==='bar'&&S.menuWay==='cover')S.menuWay='below';pv='l'}if(d.seg==='cshape')pv='tl';if(d.seg==='menuWay'){pv='t';if(d.v!=='cover')S.mat='bar';else if(S.mat==='bar')S.mat='solid'}if(d.seg==='dockWay')pv=dockSide()||'b';hover=peek=null;apply()}
  else if(d.place){const p=d.place,i=S.places.indexOf(p);if(i<0){S.places.push(p);pv=p}else{S.places.splice(i,1);if(pv===p)pv=S.places[0]||'l'}b.setAttribute('aria-pressed',i<0);hover=null;apply(false)}
  else if(d.info){infoK=d.info;pv={h:'t',v:'l',c:'tl'}[infoK];hover=null;const y=$('page').scrollTop;drawPage();$('page').scrollTop=y;retarget()}
  else if(d.w){const[t,a]=d.w.split(':'),i=L[infoK].w.findIndex(w=>w[0]===t&&w[1]===a);if(i<0)addW(infoK,t,a);else if(L[infoK].w.length<2){hint('상자에는 항목이 하나는 있어야 합니다');return}else dropW(infoK,i);b.setAttribute('aria-checked',i<0);apply(false)}
  else if('up' in d){const i=+d.up;[order[i-1],order[i]]=[order[i],order[i-1]];apply()}
  else if(d.b==='toast')fireToast();
  else if(d.b?.startsWith('edit:'))startEdit(d.b==='edit:cur'?infoK:d.b.slice(5));
  else if(d.b?.startsWith('lay:')){L=clone(LAYOUTS[d.b.slice(4)]);view='glance';apply(false)}
  else if(d.b==='reset'){Object.assign(S,clone(DEF));L=clone(LAYOUTS.base);order=['claude','gemini','codex','grok'];apply()}
  else hint('이 단추는 시안에서 자리만 보여 줍니다')});
$('page').addEventListener('input',e=>{const d=e.target.dataset;if(d.c){S[d.c]=e.target.value;apply(false)}if(d.ac){S.ac={...S.ac,[d.ac]:e.target.value};apply(false)}if(d.rng){S[d.rng]=+e.target.value;const o=e.target.nextElementSibling;o.textContent=e.target.value+o.textContent.replace(/^[\d.-]+/,'');apply(false)}});
$('page').addEventListener('change',e=>{const d=e.target.dataset;if(d.sel){S[d.sel]=e.target.value;apply(false)}if(d.show){show[d.show]=e.target.checked;paint();save()}});
$('os').onchange=()=>{stage.dataset.os=$('os').value;$('dk').disabled=os()==='win';apply()}; $('dk').onchange=()=>{stage.dataset.dock=$('dk').value;apply()}; $('mt').onchange=()=>{S.mat=$('mt').value;if(S.mat==='bar'&&S.menuWay==='cover')S.menuWay='below';apply()}; $('scene').onchange=()=>apply();
let W=null; $('tb').addEventListener('pointerdown',e=>{if(e.target.id==='winClose')return;W=[e.clientX-win.offsetLeft,e.clientY-win.offsetTop];$('tb').setPointerCapture(e.pointerId)});
$('tb').addEventListener('pointermove',e=>{if(!W)return;win.style.marginLeft=0;win.style.left=clamp(e.clientX-W[0],-win.offsetWidth+120,stage.clientWidth-120)+'px';win.style.top=clamp(e.clientY-W[1],0,stage.clientHeight-40)+'px'});
$('tb').addEventListener('pointerup',()=>W=null);$('tb').addEventListener('pointercancel',()=>W=null);
new ResizeObserver(()=>{measure();drawLines();retarget()}).observe(stage);
win.hidden=true; apply();
let touched=false;for(const t of['pointerdown','keydown'])addEventListener(t,()=>touched=true,{once:true,capture:true});
if(!still)setTimeout(()=>{if(!demoRun&&!hover&&!peek&&!touched)demo()},900);
window.__um={S,M,cur,work,get dock(){return dockBox},notchBox,get L(){return L}};
}
