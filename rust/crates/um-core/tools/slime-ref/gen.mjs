// 시안 원문을 DOM 스텁과 함께 실행해 기준값을 만든다.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
const here=path.dirname(fileURLToPath(import.meta.url));
const root=path.resolve(here,'../../../../..');
const node={dataset:{os:'notch',dock:'none',look:'dark'},style:{},classList:{toggle(){},add(){}},querySelectorAll:()=>[],hidden:true};
const sandbox={document:{getElementById:()=>node},matchMedia:()=>({matches:false}),localStorage:{getItem:()=>null},requestAnimationFrame:()=>0,performance:{now:()=>sandbox.clock||0},setTimeout:()=>0,clearTimeout(){}};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(path.join(root,'docs','design-mockups','v3','settings.js'),'utf8'),sandbox);
const src=fs.readFileSync(path.join(root,'docs','design-mockups','v3','app.js'),'utf8');
const prefix=src.slice(0,src.indexOf("addEventListener('pointermove'"));
vm.runInContext(prefix+`
 globalThis.ref={layouts(){return Object.fromEntries(Object.entries(LAYOUTS).map(([name,l])=>[name,Object.fromEntries(Object.entries(l).map(([k,g])=>[k,{c:g.c||0,r:g.r||0,w:g.w.map(o=>({t:o[0],ai:o[1],x:k==='c'?0:o[2],y:k==='c'?0:o[3],w:k==='c'?o[2]:o[4],h:k==='c'?1:o[5]}))}]))]))},run(c){Object.assign(S,DEF,c.cfg);L=clone(LAYOUTS[c.lay||'base']);SW=c.w;SH=c.h;stage.dataset.os=c.os;stage.dataset.dock=c.ds||'none';dockBox=c.dock||null;view=c.view||'glance';return solve(c.tg,c.toast?'toast':undefined)},
 outline(l){cur.lay=l;cur.mode='open';cur.slid=false;snap(M.A,l.A);snap(M.B,l.B);for(const [q,x] of [[M.E,l.ell],[M.F,S.flare],[M.O,1],[M.G,+(l.gap>0)]]){q.x=q.t=x;q.v=0}return outline()},
 motion(l,phase='open',peekTg=null,tg=null){globalThis.clock=0;cur.mode='closed';cur.lay=null;cur.slid=false;hover=phase==='open'?tg:null;peek=peekTg;for(const q of all()){q.x=q.v=q.t=0}P.clear();retarget();for(let i=0;i<40;i++){globalThis.clock=(i+1)*1000/60;tick(globalThis.clock)}return [...all(),...Array.from(P.values()).flatMap(q=>[q.x,q.y])].map(q=>[q.x,q.v,q.t])},
 sequence(steps){globalThis.clock=0;cur.mode='closed';cur.lay=null;cur.slid=false;for(const q of all()){q.x=q.v=q.t=0}P.clear();let values=[];for(const step of steps){const l=globalThis.ref.run(step.c);hover=step.phase==='open'?step.c.tg:null;peek=step.phase==='peek'?step.c.tg:null;toastAi=null;retarget();for(let i=0;i<40;i++){globalThis.clock+=1000/60;tick(globalThis.clock)}values.push({springs:all().map(q=>[q.x,q.v,q.t]),items:Array.from(P.entries()).map(([key,q])=>[key,[q.x.x,q.x.v,q.x.t],[q.y.x,q.y.v,q.y.t]]),slid:cur.slid});}return values}
 };\n}`,sandbox);
const ref=sandbox.ref;
const out={layouts:ref.layouts(),cases:[],outlines:[],motions:[],sequences:[]};
const places=['t','b','l','r','tl','tr','bl','br','m'];
const screens=[[1512,982,'notch'],[2048,1280,'mac'],[1280,800,'mac']];
let seq=0;
function add(c){const l=ref.run(c);const entry={...c,result:l.no?{no:l.no}:{p:l.p,k:l.k,ell:l.ell,a:l.a,b:l.b,ea:l.A,eb:l.B,fa:l.fA,fb:l.fB,s:l.s,ox:l.ox,oy:l.oy,gap:l.gap,isl:l.isl,neck:l.neck,wy:l.wy,items:l.items.map(i=>[i.key,i.cw||0,i.ch||0,i.x,i.y,i.w,i.h,i.i??null])}};out.cases.push(entry);return l;}
for(const [w,h,os]of screens)for(const p of places)for(const ringSize of ['m','s','xs'])for(const cshape of ['bend','rect'])for(const menuWay of ['cover','behind','below']){
 const f=[.06,.25,.5,.78,.95][seq++%5];const x=p.includes('l')?2:p.includes('r')?w-2:w*f,y=p[0]==='t'?2:p[0]==='b'?h-2:h*f;
 add({w,h,os,cfg:{ringSize,cshape,menuWay,dockWay:'cover'},tg:{p,x,y}});
}
for(const [w,h,os]of screens)for(const p of places)for(const ringSize of ['m','s','xs'])for(const menuWay of ['cover','behind','below'])add({w,h,os,cfg:{ringSize,menuWay,dockWay:'behind'},tg:{p,x:p.includes('l')?2:p.includes('r')?w-2:w/2,y:p[0]==='t'?2:p[0]==='b'?h-2:h/2}});
for(const [w,h,os]of screens)for(const p of places)for(const dockWay of ['above','side','hide','cover'])for(const ds of ['bottom','left','right']){
 const dock=ds==='bottom'?[w/2-190,h-64,w/2+190,h-8]:ds==='left'?[8,h/2-160,72,h/2+160]:[w-72,h/2-160,w-8,h/2+160];
 add({w,h,os,ds,dock,cfg:{dockWay},tg:{p,x:p.includes('l')?2:p.includes('r')?w-2:w/2,y:p[0]==='t'?2:p[0]==='b'?h-2:h/2}});
}
for(const os of ['notch','island','win'])for(const p of places)for(const view of ['glance','detail']){
 add({w:1512,h:982,os,view,cfg:{dockWay:'cover',notch:seq++%2?'over':'hide',isl:['swallow','side','hide'][seq%3],islEdge:seq%2?'attach':'float',mat:seq%3?'solid':'bar',menuWay:['cover','behind','below'][seq%3]},tg:{p,x:p.includes('l')?1:p.includes('r')?1511:756,y:p[0]==='t'?1:p[0]==='b'?981:491}});
}
for(const [w,h,os] of screens)for(const p of places)for(const f of [.1,.5,.9])add({w,h,os,cfg:{dockWay:'cover',posMode:seq++%2?'fixed':'cursor',pos:f*100,notch:seq%2?'side':'hide'},tg:{p,x:w*f,y:h*f,slide:seq%3===0,free:seq%4===0}});
for(const lay of Object.keys(out.layouts))for(const p of places)for(const view of ['glance','detail'])add({w:1280,h:800,os:'notch',lay,view,cfg:{dockWay:'cover',cshape:seq++%2?'bend':'rect',ringSize:['m','s','xs'][seq%3]},tg:{p,x:p.includes('l')?1:p.includes('r')?1279:640,y:p[0]==='t'?1:p[0]==='b'?799:400}});
for(const menuWay of ['cover','behind','below'])for(const islEdge of ['attach','float'])for(const mat of ['solid','bar']){const c={w:1512,h:982,os:'island',cfg:{dockWay:'cover',menuWay,islEdge,mat},tg:{p:'t',x:756,y:1}};const l=add(c);const svg=ref.outline(l);out.outlines.push({case:out.cases.length-1,polygons:svg.split('Z').map(s=>Array.from(s.matchAll(/(-?[\d.]+) (-?[\d.]+)/g),m=>[+m[1],+m[2]])).filter(a=>a.length>=3)});}
for(const p of places)for(const toast of [false,true]){const c={w:1512,h:982,os:'notch',cfg:{dockWay:'cover'},toast,tg:{p,x:p.includes('l')?1:p.includes('r')?1511:756,y:p[0]==='t'?1:p[0]==='b'?981:491}};const l=add(c);if(!l.no){const svg=ref.outline(l);const polygons=svg.split('Z').map(s=>Array.from(s.matchAll(/(-?[\d.]+) (-?[\d.]+)/g),m=>[+m[1],+m[2]])).filter(a=>a.length>=3);out.outlines.push({case:out.cases.length-1,polygons});}}
// 용수철의 시작 자리와 40프레임 뒤 값을 함께 보관한다.
for(const p of ['t','b','l','r','tl','br','m'])for(const bounce of [0,55,100]){const c={w:1512,h:982,os:'mac',cfg:{dockWay:'cover',bounce},tg:{p,x:p.includes('l')?1:p.includes('r')?1511:756,y:p[0]==='t'?1:p[0]==='b'?981:491,free:true}};const l=add(c);out.motions.push({case:out.cases.length-1,phase:'open',values:ref.motion(l,'open',null,c.tg)});}
for(const p of ['t','l','tl','br']){const c={w:1512,h:982,os:'mac',cfg:{dockWay:'cover'},tg:{p,x:p.includes('l')?1:p.includes('r')?1511:756,y:p[0]==='t'?1:p[0]==='b'?981:491,free:true}};let steps=[{c,phase:'peek'},{c,phase:'open'},{c:{...c,tg:{...c.tg,x:c.tg.x+110,y:c.tg.y+110}},phase:'open'},{c,phase:'closed'},{c,phase:'peek'},{c,phase:'open'},{c,phase:'closed'}];out.sequences.push({steps,values:ref.sequence(steps)});}
const dest=path.resolve(here,'../../tests/data/slime_ref.json');fs.writeFileSync(dest,JSON.stringify(out));console.log(`${out.cases.length} cases, ${out.outlines.length} outlines, ${out.motions.length} motions, ${fs.statSync(dest).size} bytes`);
if(fs.statSync(dest).size>1024*1024)throw Error('기준값 파일이 1MB를 넘습니다');
