// 설정 창에 놓일 항목. 2.3.2의 13개 탭 항목을 새 구조로 옮긴 목록이다.
// row: [종류, 키, 이름, 도움말, 옵션]
const AIS = {
  claude:  {n:'Claude', acc:'개인', plan:'Max', c:'#d97857', items:[['5시간',38,'2시간 14분'],['주간',55,'3일 6시간'],['Fable 주간',50,'3일 6시간']]},
  gemini:  {n:'Gemini', acc:'기본', plan:'AI Pro', c:'#4285f5', items:[['5시간',4,'4시간 40분'],['주간',7,'5일 2시간'],['Claude·GPT 주간',12,'5일 2시간']]},
  codex:   {n:'Codex', acc:'기본', plan:'Plus', c:'#0fa380', items:[['5시간',78,'48분'],['주간',46,'2일 9시간']]},
  grok:    {n:'Grok', acc:'기본', plan:'SuperGrok', c:'#9ea3b3', items:[['5시간',22,'1시간 5분'],['주간',31,'4일 1시간']]},
  claude2: {n:'Claude 회사', acc:'회사', plan:'Pro', c:'#e5a893', items:[['5시간',12,'3시간 30분'],['주간',20,'6일 1시간']]},
};
const DEF = {
  places:['t','b','l','r','tl','tr','bl','br'], posMode:'cursor', pos:50, glide:true, corner:220, cshape:'bend', notch:'side', notchGap:8, dockWay:'behind', menuWay:'cover', menuAway:true, rings:'both', under:'name', ringSize:'m', delay:120, closeDelay:250, full:true, dragOff:true, preview:true,
  clear:0, mat:'solid', tone:'auto', fitR:true, blur:true, ringColor:'one', fill:'remain', center:'num', open:'hover', closeBy:'leave', hotkey:'ctrl', hotOn:true, hotAt:'fixed', hotPlace:'r', hotPos:50, modKey:'alt', escOn:true, delOn:true, isl:'swallow', islEdge:'attach', islW:128, islH:22,
  color:'#ffffff', ac:{}, main:'5h', mainPos:'out', ov:'sep', shape:'full', th:5, thSub:60, cap:'round', dir:'cw', rtrack:true, pace:false, subMode:'dark', subAmt:45, sub1:'#4ab4b7', sub2:'#4a82e8', warn:true, warnSub:true, w75:'#ffab2e', w90:'#ff5a4f', flare:20, radius:28, bounce:55, header:true,
  mode:'box', thick:3, lineClear:0, track:true, fade:true, split:false, noOverlap:false, hideLaunch:false,
  notify:true, th75:true, th90:true, th95:true, rise:true, osNote:true,
  look:'light', lang:'ko', every:'5', autoUpdate:true, keep:true, auto:true,
  iconAi:'claude', mbHover:true, click:'card', pct:false, chartH:'24', chartHover:true, c5:true, cw:true, creset:true, ccount:true, cpace:false, cupd:false, cchart:true,
  hover:true, emph:true, textEmph:true, follow:true, dispOn:true, menuLine:false, dockLine:false, linkR:true, cr:22, notchWrap:true, expAuto:false,
};
const sw=(k,l,h,w)=>['sw',k,l,h,,w], seg=(k,l,h,o,w)=>['seg',k,l,h,o,w], rng=(k,l,h,o,w)=>['rng',k,l,h,o,w], sel=(k,l,h,o,w)=>['sel',k,l,h,o,w], col=(k,l,h,o,w)=>['col',k,l,h,o,w], btn=(k,l,h,o)=>['btn',k,l,h,o];
const AIOPT=[['claude','Claude'],['gemini','Gemini'],['codex','Codex'],['grok','Grok']];
// 프리셋: 고르면 아래 값만 바뀐다. 나머지 설정과 배치는 그대로 둔다
const ALL=['t','b','l','r','tl','tr','bl','br'];
const FM=(mode,open,closeBy,o)=>({mode,open,closeBy,hotOn:true,hotAt:'fixed',...o});
const FORMS=[
  {n:'점액 상자',d:'대면 바로 솟습니다',a:'slime',s:FM('box','hover','leave')},
  {n:'누르는 점액 상자',d:'돌기를 눌러야 열립니다',a:'press',s:FM('box','click','press')},
  {n:'키를 누른 채 대기',d:'⌥를 누르고 대야 솟습니다',a:'mod',s:FM('box','mod','leave',{modKey:'alt'})},
  {n:'단축키만',d:'정한 자리에서 솟습니다',a:'keys',s:FM('box','off','press')},
  {n:'마우스 옆 상자',d:'단축키로 마우스 옆에',a:'mouse',s:FM('box','off','press',{hotAt:'mouse'})},
  {n:'기존 테두리 선',d:'2.3과 같은 모습',a:'line',s:{mode:'line'}},
  {n:'선과 상자 함께',d:'선은 늘, 상자는 댈 때',a:'both',s:FM('both','hover','leave')},
  {n:'선과 단축키',d:'선은 늘, 상자는 단축키로',a:'both',s:FM('both','off','press')},
];
const RB={rings:'both',main:'5h',mainPos:'out',ov:'sep',shape:'full',th:5,thSub:60,cap:'round',dir:'cw',rtrack:true,pace:false,center:'num'};
const RINGS=[
  {n:'기본',d:'메인이 바깥',s:RB},{n:'안쪽 메인',d:'메인이 안쪽',s:{...RB,mainPos:'in',th:6,thSub:50}},
  {n:'겹친 고리',d:'한 줄에 포개기',s:{...RB,ov:'over',th:8,thSub:40}},{n:'붙인 고리',d:'틈 없이 나란히',s:{...RB,ov:'touch',thSub:100}},
  {n:'얇은 두 줄',d:'가볍게 보기',s:{...RB,th:2.5,thSub:100}},{n:'굵은 한 줄',d:'5시간만',s:{...RB,rings:'5h',th:8}},
  {n:'주간 먼저',d:'주간이 메인',s:{...RB,main:'wk'}},{n:'주간만',d:'한 줄로 단순하게',s:{...RB,rings:'wk',th:6}},
  {n:'세 겹',d:'모델별 한도까지',s:{...RB,rings:'all',th:4,thSub:90}},{n:'세 겹 붙임',d:'메인이 안쪽',s:{...RB,rings:'all',ov:'touch',mainPos:'in',th:4,thSub:90}},
  {n:'계기판',d:'아래가 열린 모양',s:{...RB,shape:'gauge',th:6}},{n:'토막',d:'열두 칸으로 나눔',s:{...RB,shape:'seg',th:6}},
  {n:'시간 먼저',d:'가운데에 초기화까지',s:{...RB,th:4,center:'time'}},{n:'속도 눈금',d:'고르게 쓸 때의 지점',s:{...RB,th:6,pace:true}},
  {n:'빈 구간 없이',d:'남은 만큼만 그리기',s:{...RB,th:6,rtrack:false}},{n:'반듯한 끝',d:'끝을 자른 모양',s:{...RB,th:6,thSub:70,cap:'butt'}},
];
const CB={ringColor:'one',subMode:'dark',subAmt:45,warn:true,w75:'#ffab2e',w90:'#ff5a4f'}, CL={...CB,subMode:'light'}, CC={...CB,subMode:'custom'};
const COLORS=[
  {n:'흰색',d:'가장 차분함',s:{...CB,color:'#ffffff'}},{n:'청록',d:'보조는 연하게',s:{...CL,color:'#4ab4b7'}},{n:'파랑',d:'보조는 연하게',s:{...CL,color:'#4a82e8'}},{n:'초록',d:'보조는 연하게',s:{...CL,color:'#409332'}},
  {n:'하늘',d:'보조는 진하게',s:{...CB,color:'#8ec5f0'}},{n:'연두',d:'보조는 진하게',s:{...CB,color:'#a9cf6a'}},{n:'분홍',d:'보조는 진하게',s:{...CB,color:'#f0a3c0'}},{n:'연보라',d:'보조는 진하게',s:{...CB,color:'#dab2f4'}},
  {n:'산호',d:'보조는 진하게',s:{...CB,color:'#ee6c75'}},{n:'모래',d:'보조는 진하게',s:{...CB,color:'#e3cfa6'}},{n:'같은 흰색',d:'보조도 같은 색',s:{...CB,color:'#ffffff',subMode:'same'}},{n:'청록과 파랑',d:'고리마다 다른 색',s:{...CC,color:'#4ab4b7',sub1:'#4a82e8',sub2:'#dab2f4'}},
  {n:'하늘과 분홍',d:'고리마다 다른 색',s:{...CC,color:'#8ec5f0',sub1:'#f0a3c0',sub2:'#e3cfa6'}},{n:'연두와 모래',d:'고리마다 다른 색',s:{...CC,color:'#a9cf6a',sub1:'#e3cfa6',sub2:'#4ab4b7'}},{n:'색약 배려',d:'빨강과 초록을 피함',s:{...CB,color:'#56b4e9',w75:'#f0e442',w90:'#d55e00'}},{n:'AI별 색',d:'2.3에서 쓰던 색',s:{...CB,ringColor:'ai'}},
];
const BOXES=[
  {n:'기본',d:'검정, 살짝 출렁',s:{fitR:true,mat:'solid',clear:0,blur:true,radius:28,flare:20,bounce:55}},{n:'말랑한 점액',d:'크게 부풀고 출렁',s:{fitR:false,mat:'solid',clear:0,blur:true,radius:34,flare:36,bounce:90}},
  {n:'차분하게',d:'출렁임 없이',s:{fitR:false,mat:'solid',clear:0,blur:true,radius:22,flare:14,bounce:0}},{n:'반듯한 판',d:'각진 모서리',s:{fitR:false,mat:'solid',clear:0,blur:true,radius:10,flare:0,bounce:15}},
  {n:'어두운 유리',d:'맥 유리, 흰 글자',s:{fitR:true,mat:'glass',tone:'dark',clear:0,blur:true,radius:28,flare:20,bounce:55}},{n:'밝은 유리',d:'맥 유리, 검은 글자',s:{fitR:true,mat:'glass',tone:'light',clear:0,blur:true,radius:28,flare:20,bounce:55}},
  {n:'메뉴바에서 이어짐',d:'메뉴바·작업 표시줄 색',s:{fitR:true,mat:'bar',menuWay:'below',clear:0,blur:true,radius:24,flare:22,bounce:45}},{n:'둥근 유리',d:'비치고 말랑하게',s:{fitR:false,mat:'glass',tone:'dark',clear:15,blur:true,radius:38,flare:30,bounce:80}},
];
const LAYS=[
  {n:'기본',d:'고리, 추이, 단추',lay:'base'},{n:'고리만',d:'가장 작은 상자',lay:'rings'},{n:'고리와 단추',d:'새로고침과 설정까지',lay:'tools'},{n:'초기화 중심',d:'언제 풀리는지 먼저',lay:'time'},
  {n:'집중',d:'Claude를 크게',lay:'focus'},{n:'두 개만',d:'Claude와 Codex',lay:'two'},{n:'기록 중심',d:'추이와 토큰',lay:'trend'},{n:'모두 보기',d:'모든 정보를 두 줄로',lay:'all'},
];
const pick=(A,n)=>A.find(x=>x.n===n).s, kit=(n,d,f,g,c,b,lay)=>({n,d,lay,s:{menuWay:'cover',...pick(FORMS,f),...pick(RINGS,g),...pick(COLORS,c),...pick(BOXES,b)}});
const KITS=[
  kit('기본','흰 고리와 검은 점액 상자','점액 상자','기본','흰색','기본','base'),
  kit('기존 테두리 선','2.3에서 쓰던 모습 그대로','기존 테두리 선','기본','AI별 색','기본','base'),
  kit('선과 상자','선은 늘 보이고 상자는 댈 때','선과 상자 함께','기본','AI별 색','기본','base'),
  kit('눌러서 열기','실수로 열리지 않게','누르는 점액 상자','기본','흰색','차분하게','tools'),
  kit('작게','고리만, 가장 작은 상자','점액 상자','굵은 한 줄','흰색','기본','rings'),
  kit('어두운 유리','뒤가 비치는 하늘색','점액 상자','얇은 두 줄','하늘','어두운 유리','time'),
  kit('말랑하게','크게 출렁이는 분홍','점액 상자','겹친 고리','분홍','말랑한 점액','rings'),
  kit('계기판','자동차 계기판처럼','점액 상자','계기판','청록','차분하게','tools'),
  kit('한도 관리','속도 눈금과 초기화 시각','점액 상자','속도 눈금','모래','차분하게','time'),
  kit('Claude 집중','Claude를 크게, 세 겹으로','점액 상자','세 겹','산호','기본','focus'),
  kit('모두 보기','정보를 빠짐없이','점액 상자','세 겹','청록과 파랑','반듯한 판','all'),
  kit('맑은 유리','밝은 유리에 검은 글자','점액 상자','기본','흰색','밝은 유리','base'),
  kit('메뉴바처럼','메뉴바·작업 표시줄과 같은 색','점액 상자','얇은 두 줄','흰색','메뉴바에서 이어짐','tools'),
  kit('마우스 옆에','단축키로 띄우는 유리 상자','마우스 옆 상자','기본','하늘','어두운 유리','base'),
  kit('키 누르고 대기','⌥를 누른 채 댈 때만','키를 누른 채 대기','기본','흰색','기본','tools'),
  kit('색약 배려','색 대신 토막과 숫자로도 구분','점액 상자','토막','색약 배려','기본','base'),
];
const many=S=>S.rings==='both'||S.rings==='all', boxOn=S=>S.mode!=='line';
const PAGES = [
 ['presets','프리셋','한 벌을 고른 뒤 부분만 바꿔 섞을 수 있습니다. 자세한 값은 왼쪽 메뉴에서 다듬습니다',[
   ['',['hub']]]],
 ['솟는 상자'],
 ['open','여는 방법','마우스와 단축키로 여는 방법, 닫는 방법을 정합니다',[
   ['마우스로 열기',[seg('open','가장자리에 마우스를 대면','',[['hover','바로 열기'],['click','돌기를 눌러 열기'],['mod','키를 누른 채일 때만'],['off','열지 않기']]),
     sel('modKey','누르고 있을 키','이 키를 누른 채 가장자리에 대야 상자가 솟습니다',[['alt','⌥ Option (Alt)'],['ctrl','⌃ Control'],['meta','⌘ Command (Win)'],['shift','⇧ Shift']],S=>S.open==='mod'),
     rng('delay','열리기까지','스쳐 지나갈 때 열리지 않게 기다리는 시간',[0,600,20,'ms'],S=>S.open==='hover'),
     sw('glide','가장자리를 따라 이동','마우스가 상자 끝을 넘어가면 따라갑니다. 상자 위에서는 멈춰 있어 누르기 쉽습니다',S=>S.open!=='off')]],
   ['단축키로 열기',[sw('hotOn','단축키 사용','한 번 누르면 열리고 다시 누르면 닫힙니다'),
     sel('hotkey','단축키','',[['ctrl','⌃ ⌥ U'],['alt','⌥ Space'],['tick','⌃ `']],S=>S.hotOn),
     seg('hotAt','열리는 곳','',[['fixed','정한 자리'],['mouse','마우스 옆'],['near','가까운 가장자리']],S=>S.hotOn),
     sel('hotPlace','정한 자리','',[['t','위'],['b','아래'],['l','왼쪽'],['r','오른쪽'],['tl','왼쪽 위 꼭짓점'],['tr','오른쪽 위 꼭짓점'],['bl','왼쪽 아래 꼭짓점'],['br','오른쪽 아래 꼭짓점']],S=>S.hotOn&&S.hotAt==='fixed'),
     rng('hotPos','가장자리 안에서의 위치','왼쪽·위 0%, 오른쪽·아래 100%',[5,95,1,'%'],S=>S.hotOn&&S.hotAt==='fixed'&&S.hotPlace.length<2)]],
   ['닫기',[seg('closeBy','마우스가 벗어나면','어느 쪽이든 상자 바깥을 누르면 닫힙니다. 단축키로 연 상자는 벗어나도 남습니다',[['leave','닫기'],['press','그대로 두기']]),rng('closeDelay','닫히기까지','',[0,1500,50,'ms'],S=>S.closeBy==='leave'),
     sw('escOn','Esc로 닫기','마우스로 연 상자도 닫힙니다'),sw('delOn','Delete·Backspace로 닫기','글을 쓰는 동안 자주 닫히면 끄세요')]],
   ['열지 않을 때',[sw('dragOff','창을 끌고 있을 때'),sw('full','전체 화면 앱을 쓸 때'),sw('menuAway','메뉴나 Dock 팝업이 열려 있을 때')]]]],
 ['place','자리','어디에서 솟고 무엇을 피할지 고릅니다',[
   ['솟는 자리',['map',seg('posMode','가장자리 안에서의 위치','마우스를 댄 곳을 고르면 그 지점을 가운데로 솟습니다',[['cursor','마우스를 댄 곳'],['fixed','정한 곳']]),rng('pos','정한 위치','왼쪽·위 0%, 오른쪽·아래 100%',[5,95,1,'%'],S=>S.posMode==='fixed'),rng('corner','꼭짓점으로 보는 거리','화면 꼭짓점에서 이 거리 안이면 꼭짓점 상자로 바뀝니다',[80,400,10,'pt'])]],
   ['꼭짓점 상자 모양',['cornerPs']],
   ['카메라 영역',['device',
     seg('notch','노치 자리와 겹치면','',[['side','옆으로 비키기'],['hide','띄우지 않기'],['over','감싸서 솟기']],(S,o)=>o==='notch'),rng('notchGap','노치 둘레 여유','노치 앱이 넓게 펼쳐지면 그만큼 키우세요. 화면에 점선으로 보입니다',[0,240,4,'pt'],(S,o)=>o==='notch'&&S.notch!=='over'),
     seg('isl','다이나믹 아일랜드와 겹치면','',[['swallow','삼켜서 솟기'],['side','옆으로 비키기'],['hide','띄우지 않기']],(S,o)=>o==='island'&&S.mat!=='bar'),
     seg('islEdge','화면 위쪽 모서리와','',[['attach','붙이기'],['float','띄우기']],(S,o)=>o==='island'&&S.isl==='swallow'&&S.mat!=='bar'),
     rng('islW','아일랜드 폭','자동으로 읽은 값이 맞지 않을 때만 바꿉니다',[90,260,2,'pt'],(S,o)=>o==='island'),rng('islH','아일랜드 높이','',[16,30,1,'pt'],(S,o)=>o==='island')]],
   ['메뉴바',['menuPs']],
   ['Dock과 작업 표시줄',['dockPs']]]],
 ['look','상자 모양','바꾸면 열려 있는 상자에 바로 반영됩니다',[
   ['재질',['matPs']],
   ['배경',[seg('tone','유리 밝기','',[['auto','기기 테마에 맞춤'],['dark','어둡게'],['light','밝게']],(S,o)=>S.mat==='glass'&&o!=='win'),rng('clear','투명도','올릴수록 뒤가 더 비칩니다. 0%가 재질마다 가장 진한 상태입니다',[0,60,1,'%'],S=>S.mat!=='bar'),sw('blur','비치는 배경 흐리게','투명도를 올려도 글자가 잘 읽힙니다',S=>S.mat==='solid'&&S.clear>0),sw('fitR','모서리를 기기에 맞추기','이 기기의 창 모서리와 같은 둥글기를 씁니다'),rng('radius','모서리 둥글기','',[8,40,1,'pt'],S=>!S.fitR),rng('flare','솟는 자락','화면 가장자리와 이어지는 곡선의 크기',[0,40,1,'pt'])]],
   ['움직임',[rng('bounce','출렁임','0이면 출렁이지 않고 매끈하게 열립니다',[0,100,5,'%']),sw('header','위·아래 상자에 윗줄 단추 보이기','한눈에·자세히 전환, 고정, 설정')]]]],
 ['ring','고리','한도를 보여 주는 원형 그래프를 꾸밉니다',[
   ['',['ringPv']],
   ['크기',[seg('ringSize','고리 크기','고리를 줄이면 상자도 함께 작아집니다',[['m','기본'],['s','작게'],['xs','아주 작게']])]],
   ['담을 한도',[seg('rings','고리','',[['5h','5시간'],['wk','주간'],['both','둘 다'],['all','모델별까지']]),seg('main','메인 고리','가운데 숫자도 이 한도를 따릅니다',[['5h','5시간'],['wk','주간']],many),seg('fill','채우는 기준','',[['remain','남은 양'],['used','쓴 양']]),sw('pace','고르게 쓸 때의 지점 표시','눈금보다 많이 남았으면 여유가 있습니다')]],
   ['겹치는 방법',[seg('ov','고리 사이','',[['sep','띄우기'],['touch','붙이기'],['over','포개기']],many),seg('mainPos','메인 고리의 자리','',[['out','바깥쪽'],['in','안쪽']],S=>many(S)&&S.ov!=='over'),rng('thSub','보조 고리 두께','메인 고리에 견준 비율',[20,120,5,'%'],many)]],
   ['모양',[seg('shape','형태','',[['full','동그라미'],['gauge','계기판'],['seg','토막']]),rng('th','메인 고리 두께','',[2,10,.5,'pt']),seg('cap','끝 모양','',[['round','둥글게'],['butt','반듯하게']],S=>S.shape!=='seg'),seg('dir','도는 방향','',[['cw','시계 방향'],['ccw','반대 방향']]),sw('rtrack','빈 구간 흐리게 보이기')]],
   ['색',[seg('ringColor','메인 색을 정하는 방법','',[['one','한 가지 색'],['ai','AI마다 다르게']]),{x:'swatch',if:o=>o.ringColor==='one'},{x:'aiCol',if:o=>o.ringColor==='ai'},
     seg('subMode','보조 고리 색','메인 색에서 자동으로 만들거나 직접 고릅니다',[['light','연하게'],['dark','진하게'],['same','같은 색'],['custom','직접']],many),rng('subAmt','메인과의 차이','',[10,80,5,'%'],S=>many(S)&&(S.subMode==='light'||S.subMode==='dark')),col('subc','보조 고리 색 직접 고르기','',[['sub1','첫째'],['sub2','둘째']],S=>many(S)&&S.subMode==='custom')]],
   ['한도가 가까울 때',[sw('warn','색으로 알리기','쓴 양이 기준을 넘으면 고리 색을 바꿉니다'),col('wc','알림 색','',[['w75','75%부터'],['w90','90%부터']],S=>S.warn),sw('warnSub','보조 고리에도 적용','',S=>S.warn&&many(S))]],
   ['글자',[seg('center','가운데 글자','',[['num','숫자'],['time','초기화까지'],['none','없음']]),seg('under','고리 아래 글자','마우스를 올리면 나머지가 보입니다',[['name','이름'],['time','초기화까지'],['none','없음']])]]]],
 ['layout','정보와 배치','상자에 무엇을 보일지, 어디에 놓을지 고릅니다. 자리마다 따로 저장됩니다',[
   ['보일 정보',['info']],
   ['바로 쓰는 배치',['layPs']]]],
 ['테두리 선'],
 ['line','선 모양','2.3의 테두리 선을 이어 씁니다',[
   ['',[seg('mode','화면에 보이는 것','',[['box','상자만'],['both','둘 다'],['line','선만']])]],
   ['선',[rng('thick','두께','',[1,12,1,'pt']),rng('lineClear','투명도','',[0,90,5,'%']),sw('track','빈 구간도 흐리게 보이기'),sw('fade','선 끝을 흐리게'),sw('split','겹치면 두께를 나눠 보이기'),sw('hideLaunch','앱을 켤 때 선 숨기기')]],
   ['선에 마우스를 올릴 때',[sw('hover','사용량 정보 보이기','상자가 켜진 가장자리에서는 상자가 대신 열립니다'),sw('emph','그 선을 맨 앞으로'),sw('textEmph','그 줄의 글자를 크게'),sw('follow','선이 놓인 곳에서만 반응')]]]],
 ['lineLayout','선 배치','화면마다 따로 저장됩니다',[
   ['화면',[sel('disp','편집할 화면','',[['1','내장 화면 (주 화면)'],['2','16MQ70']]),sw('dispOn','이 화면에 선 보이기'),btn('cp','','',[['화면 번호 보기'],['다른 화면에 복사']])]],
   ['AI별 자리',['segs',sw('noOverlap','한 자리에 AI 하나만')]],
   ['화면 나누기',[sw('menuLine','메뉴바 아래 선','',(S,o)=>o!=='win'),sw('dockLine','Dock 경계 선'),btn('drag','경계 위치','',[['화면에서 끌어 맞추기']])]],
   ['모서리와 노치',[rng('cr','모서리 곡률','영역별 값은 펼쳐서 조절합니다',[0,60,1,'pt']),sw('linkR','맞닿은 모서리 함께 바꾸기'),sw('notchWrap','노치를 따라 돌기','',(S,o)=>o==='notch'),[...btn('nd','노치 크기','폭 186, 높이 33',[['자동 감지']]).slice(0,5),(S,o)=>o==='notch']]]]],
 ['사용량'],
 ['accounts','계정','AI마다 최대 5개 계정을 연결합니다',[
   ['계정',['accounts']],
   ['로그인',[sw('keep','로그인 유지','앱을 다시 켜도 로그인 상태를 지킵니다'),sw('auto','컴퓨터를 켤 때 자동 실행')]]]],
 ['items','세부 항목','한도마다 어디에 보일지 고릅니다. 2.3의 바·메뉴·미니차트·분석에 상자가 더해졌습니다',[['',['items']]]],
 ['notify','알림','한도를 다 쓰기 전에 알려 줍니다',[
   ['',[sw('notify','사용량 알림'),sw('rise','상자가 스스로 솟아 알리기','3초 보여 주고 가라앉습니다'),sw('osNote','시스템 알림도 보내기'),btn('toast','알림 모습 확인','',[['보기','toast']])]],
   ['알리는 기준',[sw('th75','75% 썼을 때','고리 색은 고리 화면에서 고릅니다'),sw('th90','90% 썼을 때'),sw('th95','95% 썼을 때')]]]],
 ['앱'],
 ['menubar','메뉴바','아이콘과 클릭했을 때 열리는 정보 카드',[
   ['아이콘',[sel('iconAi','고리가 가리키는 AI','',AIOPT),sw('pct','옆에 % 함께 보이기'),sw('mbHover','마우스를 올리면 정보 보이기'),seg('click','왼쪽 클릭','오른쪽 클릭은 나머지 하나를 엽니다',[['card','정보 카드'],['menu','메뉴']])]],
   ['정보 카드에 넣을 것',[sw('c5','5시간 한도'),sw('cw','주간 한도'),sw('creset','초기화 시각'),sw('ccount','초기화까지 남은 시간'),sw('cpace','사용 속도'),sw('cupd','마지막 갱신 시각'),sw('cchart','미니 차트'),sel('chartH','차트 범위','',[['6','6시간'],['12','12시간'],['24','24시간'],['72','3일']]),sw('chartHover','차트에 마우스를 올리면 값 보이기')]]]],
 ['export','내보내기','사용 기록을 CSV와 JSON으로 저장합니다',[
   ['지금 내보내기',[sel('er','기간','',[['7','최근 7일'],['30','최근 30일'],['a','전체']]),btn('x','','',[['내보내기','','ink'],['폴더 열기']])]],
   ['자동 저장',[sw('expAuto','정기적으로 저장'),sel('ep','주기','',[['d','매일'],['w','매주'],['m','매월']]),sel('et','시각','',[['09','09:00'],['18','18:00']]),btn('ef','저장 폴더','아직 정하지 않음',[['고르기']])]]]],
 ['general','일반','',[
   ['화면',[seg('look','테마','',[['system','시스템'],['light','밝게'],['dark','어둡게']]),sel('lang','언어','',[['ko','한국어'],['en','English'],['ja','日本語']])]],
   ['AI 순서',['order']],
   ['갱신',[sel('every','사용량을 읽는 주기','',[['1','1분'],['5','5분'],['10','10분'],['30','30분'],['c','직접 입력']])]],
   ['업데이트',[btn('u','버전 2.3.2','Homebrew 설치본은 명령 복사로 업데이트합니다',[['업데이트 확인'],['명령 복사']]),sw('autoUpdate','새 버전 자동 확인')]]]],
 ['support','문의와 후원','',[
   ['',[btn('m','버그와 의견 보내기','',[['메일 쓰기'],['주소 복사']]),btn('g','개발 후원','GitHub Sponsors 또는 카카오페이. Store판에는 나오지 않습니다',[['Sponsors 열기'],['카카오페이 QR']])]]]],
];
// h·v: [종류, AI, x, y, 가로 칸, 세로 칸]  c(꼭짓점): [종류, AI, 길이] 순서대로 꺾여 이어진다
const R4=['claude','gemini','codex','grok'];
const LAYOUTS = {
  base:{h:{c:6,r:1,w:[...R4.map((a,i)=>['ring',a,i,0,1,1]),['chart','',4,0,2,1]]},
        v:{c:1,r:6,w:[...R4.map((a,i)=>['ring',a,0,i,1,1]),['reset','',0,4,1,1],['tools','',0,5,1,1]]},
        c:{w:[...R4.map(a=>['ring',a,1]),['chart','',2],['reset','',1],['tools','',1]]}},
  rings:{h:{c:4,r:1,w:R4.map((a,i)=>['ring',a,i,0,1,1])}, v:{c:1,r:4,w:R4.map((a,i)=>['ring',a,0,i,1,1])}, c:{w:R4.map(a=>['ring',a,1])}},
  focus:{h:{c:6,r:2,w:[['ring','claude',0,0,2,2],['ring','gemini',2,0,1,1],['ring','codex',2,1,1,1],['ring','grok',3,0,1,1],['tools','',3,1,1,1],['chart','',4,0,2,1],['reset','',4,1,2,1]]},
        v:{c:2,r:4,w:[['ring','claude',0,0,2,2],['ring','codex',0,2,1,1],['ring','gemini',1,2,1,1],['ring','grok',0,3,1,1],['tools','',1,3,1,1]]},
        c:{w:[['ring','claude',2],['ring','gemini',1],['ring','codex',1],['ring','grok',1],['reset','',1],['tools','',1]]}},
  tools:{h:{c:5,r:1,w:[...R4.map((a,i)=>['ring',a,i,0,1,1]),['tools','',4,0,1,1]]}, v:{c:1,r:5,w:[...R4.map((a,i)=>['ring',a,0,i,1,1]),['tools','',0,4,1,1]]}, c:{w:[...R4.map(a=>['ring',a,1]),['tools','',1]]}},
  time:{h:{c:6,r:1,w:[...R4.map((a,i)=>['ring',a,i,0,1,1]),['reset','',4,0,1,1],['pace','',5,0,1,1]]}, v:{c:1,r:6,w:[...R4.map((a,i)=>['ring',a,0,i,1,1]),['reset','',0,4,1,1],['pace','',0,5,1,1]]}, c:{w:[...R4.map(a=>['ring',a,1]),['reset','',1],['pace','',1]]}},
  two:{h:{c:4,r:1,w:[['ring','claude',0,0,1,1],['ring','codex',1,0,1,1],['reset','',2,0,1,1],['tools','',3,0,1,1]]}, v:{c:1,r:4,w:[['ring','claude',0,0,1,1],['ring','codex',0,1,1,1],['reset','',0,2,1,1],['tools','',0,3,1,1]]}, c:{w:[['ring','claude',1],['ring','codex',1],['reset','',1],['tools','',1]]}},
  trend:{h:{c:5,r:2,w:[['ring','claude',0,0,1,1],['ring','gemini',1,0,1,1],['ring','codex',0,1,1,1],['ring','grok',1,1,1,1],['chart','',2,0,3,1],['tokens','',2,1,1,1],['pace','',3,1,1,1],['tools','',4,1,1,1]]}, v:{c:2,r:4,w:[['ring','claude',0,0,1,1],['ring','gemini',1,0,1,1],['ring','codex',0,1,1,1],['ring','grok',1,1,1,1],['chart','',0,2,2,1],['tokens','',0,3,1,1],['pace','',1,3,1,1]]}, c:{w:[...R4.map(a=>['ring',a,1]),['chart','',2],['tokens','',1]]}},
  all:{h:{c:5,r:2,w:[...['claude','gemini','codex','grok','claude2'].map((a,i)=>['ring',a,i,0,1,1]),['chart','',0,1,1,1],['reset','',1,1,1,1],['pace','',2,1,1,1],['tokens','',3,1,1,1],['tools','',4,1,1,1]]}, v:{c:2,r:5,w:[...['claude','gemini','codex','grok','claude2'].map((a,i)=>['ring',a,0,i,1,1]),['chart','',1,0,1,1],['reset','',1,1,1,1],['pace','',1,2,1,1],['tokens','',1,3,1,1],['tools','',1,4,1,1]]}, c:{w:[...['claude','gemini','codex','grok','claude2'].map(a=>['ring',a,1]),['reset','',1],['tools','',1]]}},
};
