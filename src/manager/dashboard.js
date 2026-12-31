'use strict';


let d,en=false,openNav=false,section='home',enabled=false,slots=0,step=0;
const bridge=chrome.webview,send=a=>bridge.postMessage(String(a)),orca=true,name='OrcaBridge';
const $=q=>document.querySelector(q), root=$('#root'), dlg=$('dialog');
const t=(a,b)=>en?b:a, sys=matchMedia('(prefers-color-scheme:light)');
const esc=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const paths={
 home:'M3 10 12 3 21 10V21H15V14H9V21H3Z',grid:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
 layer:'M2 7 12 2 22 7 12 12Z M2 12 12 17 22 12 M2 17 12 22 22 17',menu:'M3 5h18 M3 12h18 M3 19h18',
 gear:'M10 2h4l.6 3.2 2 .8 2.7-1.6 2.2 3.4-2.1 2.2v4l2.1 2.2-2.2 3.4-2.7-1.6-2 .8L14 22h-4l-.6-3.2-2-.8-2.7 1.6-2.2-3.4L4.6 14v-4L2.5 7.8l2.2-3.4L7.4 6l2-.8Z M15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0',
 help:'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0 M9 9a3 3 0 1 1 4.4 2.7Q12 12.5 12 14 M12 17h.1',
 search:'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0 M16 16l5 5',close:'M5 5l14 14M19 5 5 19',plus:'M4 12h16 M12 4v16',minus:'M4 12h16',right:'M9 5l7 7-7 7',back:'M15 5l-7 7 7 7',expand:'M3 9V3h6 M15 3h6v6M21 15v6h-6 M9 21H3v-6',
 play:'M6 3 21 12 6 21Z',pause:'M7 5v14 M17 5v14',stop:'M5 5h14v14H5Z',dots:'M5 12h.2M12 12h.2M19 12h.2', history:'M3 10a9 9 0 1 1 1 7 M3 4v6h6 M12 7v5l4 2',web:'M2 4h20v16H2Z M2 9h20M6 6.5h.2 M9 6.5h.2',branch:'M5 3v12 M8 18a3 3 0 1 1-6 0 3 3 0 1 1 6 0 M8 17q10 0 10-9 M21 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0',compare:'M3 4h18v16H3zM12 2v20M6 12h3M15 12h3',monitor:'M2 4h20v13H2Z M12 17v4 M7 21h10',check:'M4 12l5 5 11-11',open:'M11 5H4v15h15v-7 M12 12l9-9 M14 3h7v7',code:'M7 7 2 12 7 17 M17 7l5 5-5 5 M14 4l-4 16',refresh:'M20 9a8.6 8.6 0 1 0 0 7 M20 3v6h-6',cube:'M12 2 22 7v10l-10 5-10-5V7Z M2 7l10 5 10-5 M12 12v10 M7 4.5l10 5',guide:'M2 4q6-2 10 2 4-4 10-2v15q-6-2-10 2-4-4-10-2Z M12 6v15',tool:'M14 4a6 6 0 0 0-3 7l-8 8a2 2 0 0 0 3 3l8-8a6 6 0 0 0 7-8l-4 4-3-1-1-3 4-4Z',spool:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0 M6 12q0-5 6-6 M18 12q0 5-6 6',plug:'M6 8h12v4a6 6 0 0 1-12 0Z M9 3v5 M15 3v5 M12 18v4 M4 8h16',nozzle:'M6 3h12v5H6z M5 10h14v5l-5 4h-4l-5-4Z M12 19v3',info:'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0 M12 11v6 M12 7v.3',moon:'M20 15a9.5 9.5 0 0 1-11-12A9.6 9.6 0 1 0 20 15',sun:'M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 1v2 M12 21v2 M1 12h2 M21 12h2 M4 4l2 2M18 18l2 2M4 20l2-2M18 6l2-2',printer:'M6 9V3h12v6M6 17H2V9h20v8h-4 M6 14h12v7H6Z M18 11h1',folder:'M2 5h8l2 3h10v12H2Z M2 11h20'
}
const I=(k,z=18)=>k?`<svg aria-hidden="true" width="${z}" height="${z}" viewBox="0 0 24 24" fill="${['stop','play'].includes(k)?'currentColor':'none'}" stroke="currentColor" stroke-width="${['dots','pause'].includes(k)?3.4:1.75}" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[k]}"/></svg>`:''
let serial=0;
function logo(o,z=40){
const id='logo'+serial++
return `<svg width="${z}" height="${z}" viewBox="0 0 96 96" aria-hidden="true"><defs><linearGradient id="${id}" x2=".28" y2="1"><stop stop-color="${o?'#ffe2ee':'#ffe6b4'}"/><stop offset="1" stop-color="${o?'#ff8fb7':'#ff9b67'}"/></linearGradient></defs>
<rect x="2" y="2" width="92" height="92" rx="23" fill="url(#${id})"/><path d="M12 28Q13 11 31 10H61" fill="none" stroke="#fff" opacity=".53" stroke-width="3" stroke-linecap="round"/>
${o?`<path fill="#252036" d="M10 66q10-11 20-10 5-12 17-21-2-8-12-14 17-1 25 8 15-6 21 0 11 13-27 26 6 8 16 6-15 13-25-2-9 1-13 6 0 10-14 15l4-12Z"/><path fill="#fff9fc" d="M27 67Q46 48 52 48 63 49 83 36 79 48 53 55L45 59Q39 59 27 67M57 39q6-10 14-7-2 7-14 7"/><path d="M46 51q1 14 22 10-21 16-28-6Z" fill="#252036"/><circle cx="74" cy="36" r="1.7" fill="#fff"/><path d="M35 74Q44 67 55 73T83 69 M43 81Q49 78 57 81" fill="none" stroke="#883654" stroke-width="3.7" stroke-linecap="round"/>`:`<g stroke="#362334" stroke-width="4" stroke-linejoin="round"><rect x="15" y="21" width="60" height="49" rx="8" fill="#fff6e3"/><path d="M16 33H74"/><path d="M26 50 84 26 64 79 50 62 37 73 38 55Z" fill="#dc5b33"/><path d="M26 50 84 26 42 57 37 73 38 55Z" fill="#fff9ec"/><path d="M84 26 47 58 64 79Z" fill="#ffad6e"/></g><circle cx="24" cy="27.5" r="2" fill="#362334"/><circle cx="31" cy="27.5" r="2" fill="#362334"/>`}
<path fill="white" d="M${o?'23 28':'78 8'}l2.6 7 7 2.6-7 2.4-2.6 7-2.5-7-7-2.4 7-2.6Z"/></svg>`}
function art(w,h,body,align='xMidYMid slice'){return `<svg class="art" viewBox="0 0 ${w} ${h}" preserveAspectRatio="${align}" aria-hidden="true">${body}</svg>`}
const times=(n,f)=>Array.from({length:n},(_,i)=>f(i)).join('')
function printer(){
const id='p'+serial++;
return art(560,260,`<defs><pattern id="${id}" width="40" height="22" patternUnits="userSpaceOnUse"><path d="M0 0 40 22M40 0 0 22" stroke="#f8a5cd" opacity=".16" stroke-width=".7"/></pattern><linearGradient id="${id}a" x2="1" y2=".3"><stop stop-color="#657282"/><stop offset=".55" stop-color="#242b38"/><stop offset="1" stop-color="#373c50"/></linearGradient><linearGradient id="${id}b" x2=".3" y2="1"><stop stop-color="#131a26"/><stop offset=".65" stop-color="#2a293c"/><stop offset="1" stop-color="#90506d"/></linearGradient></defs>
<path d="M175 260 561 50V260Z" fill="url(#${id})"/><path d="M265 207 440 250 550 190" fill="none" stroke="#f7aecf" stroke-dasharray="3 5" opacity=".7"/>
<ellipse cx="399" cy="219" rx="120" ry="17" fill="#040912" opacity=".4"/>
<g stroke-linejoin="round" stroke="#0c121c" stroke-width="2">
<path d="M293 54 434 72 434 237 293 206Z" fill="url(#${id}a)"/><path d="M434 72 524 37V194L434 237Z" fill="#202738"/><path d="M293 54 370 22 524 37 434 72Z" fill="#78808e" stroke="#9698a3" stroke-width="1.3"/><path d="M309 52 371 27 506 40 432 65Z" fill="#1d2332"/><path d="M333 50 376 32 480 42 427 61Z" fill="#383f52"/>
<path d="M452 85 510 61V184L452 211Z" fill="#191f2c" stroke="#343e4e"/><path d="M448 92V210M514 63V183" stroke="#4c5369" stroke-width="1"/>
${times(9,i=>`<path d="M469 ${105+i*4}l22-10" stroke="#495269" stroke-width="1.6"/>`)}
<path d="M302 81 423 98V222L302 197Z" fill="url(#${id}b)" stroke="#0e101d" stroke-width="5"/><path d="M314 91V183 M408 103V201" stroke="#9695ac" stroke-width="3"/><path d="M306 94 418 110" stroke="#ffc2d7" stroke-width="3"/><path d="M307 177 356 155 419 169 418 194 383 205 307 189Z" fill="#242332"/><path d="M307 177 357 157 417 169 379 191Z" fill="#896074" stroke="#ffa4c3" stroke-width="1.7"/>
${times(24,i=>`<ellipse cx="365" cy="${176-i*1.72}" rx="${18+6*Math.cos(i*.19)}" ry="6" fill="${i===23?'#693251':'#e579a3'}" stroke="#ffbad0" stroke-width=".9"/>`)}
<path d="M308 108 418 123" stroke="#0d131e" stroke-width="8"/><path d="M348 105 382 110 382 129 348 124Z" fill="#60667a"/><path d="M358 126 365 135 373 128" fill="#ffc48b"/><path d="M307 85 338 90 417 192 417 214 394 210Z" fill="#bacafd" opacity=".09" stroke="none"/>
<path d="M298 56 342 62 342 83 298 77Z" fill="#101620"/><path d="M303 61 329 64 329 76 303 73Z" fill="#75b9bc"/><circle cx="335" cy="71" r="3" fill="#656d81"/><path d="M303 199 420 224M435 75 521 41" stroke="#818599" stroke-width="1.3"/><circle cx="410" cy="84" r="2.7" fill="#63efc4" stroke="none"/>
</g>`,'xMaxYMid meet')
}
function reel(i){let c=['#ff92ab','#65d7c6','#a2b7ff','#fbc677'][i%4];
return `<svg viewBox="0 0 58 58" class="reel"><g transform="rotate(-18 29 29)"><ellipse cx="34" cy="29" rx="20" ry="25" fill="#0a1120" stroke="#788595"/><rect x="22" y="7" width="15" height="44" fill="${c}"/>${times(6,j=>`<ellipse cx="${36-j*2}" cy="29" rx="15" ry="21" fill="${c}" stroke="#0003"/>`)}<ellipse cx="23" cy="29" rx="19" ry="25" fill="#252d3b" stroke="#8993a6"/>${times(5,j=>`<path d="M15 13 Q23 6 31 13L27 19Q23 16 19 19Z" fill="${c}" transform="translate(5 0) scale(.79 1) rotate(${72*j} 23 29)"/>`)}<ellipse cx="23" cy="29" rx="6" ry="8" fill="#0c121d" stroke="#778495"/></g></svg>`}

const B=(a,l,k='',c='')=>`<button data-a="${a}" class="btn ${c}">${I(k,17)}${l}</button>`
const T=(a,l,k,c='')=>`<button data-a="${a}" class="tool ${c}" title="${l}" aria-label="${l}">${I(k,19)}</button>`
const L=(a,l,k='right')=>`<button data-a="${a}" class="link">${l}${I(k,15)}</button>`
const sw=(a,l,v)=>`<button role="switch" aria-label="${l}" aria-checked="${v}" data-a="${a}" class="sw"></button>`
const heading=(h,p='',actions='')=>`<div class="title"><div><h1>${h}</h1>${p?`<p>${p}</p>`:''}</div><div class="controls">${actions}</div></div>`
const state=(s,k='running')=>`<span class="state ${k}"><i class="dot"></i>${s}</span>`
const item=(h,p,end,ic='',i=0)=>`<div class="item"><div class="flex grow">${ic?`<span class="device c${i}">${I(ic,22)}</span>`:''}<div><h3>${h}</h3><div class="dim sm">${p}</div></div></div>${end}</div>`
const panel=(title,icon,inside,right='')=>`<div class="panel"><div class="head"><h2 class="flex">${I(icon,20)}${title}</h2>${right}</div>${inside}</div>`
function nav(){return [...(orca?[['home',t('Přehled','Overview')],['guide',t('Průvodce','Setup guide')],['spool',t('Virtuální AMS','Virtual AMS')],['tool',t('Údržba','Maintenance')]]:[['grid',t('Projekty','Projects')],['web',t('Náhled webu','Site preview')],['history',t('Časová osa','Timeline')],['compare',t('Porovnání','Comparison')]]),['gear',t('Nastavení','Settings')],['help',t('Nápověda','Help')]]}
function steps(){return [
 [t('Předvolby','Preferences'),t('Vyber jazyk a chování po zavření správce.','Choose a language and how the manager closes.')],
 [t('Potřebné aplikace','Required apps'),t('Zkontroluj OrcaSlicer a Bambu Connect. Bambu Studio je volitelné.','Check OrcaSlicer and Bambu Connect. Bambu Studio is optional.')],
 [t('Profil tiskárny','Printer profile'),t('V Orce povol Bambu Lab P1S s tryskou 0,4 mm. Nech dokončit probíhající tisk.','Enable Bambu Lab P1S with a 0.4 mm nozzle in Orca. Wait for any print to finish.')],
 [t('Instalace doplňku','Plugin installation'),t('Po dokončení tisku zavři Orcu a pomocný program. Zkontroluj verzi doplňku.','After printing, close Orca and the helper. Review the plugin version.')],
 [t('Oprávnění v OrcaSliceru','OrcaSlicer permissions'),t('V nabídce Doplňky otevři OrcaBridge a zkontroluj požadovaná oprávnění.','Open OrcaBridge under Plugins and check the requested permissions.')],
 [t('Kontrola v Bambu Connect','Review in Bambu Connect'),t('Ověř tiskárnu, plát, trysku a skutečný filament. Při zkoušce skonči před odesláním.','Verify the printer, plate, nozzle and real filament. End a dry run before Send.')]]}
const cut=(btn,when)=>when?btn.replace('<button ','<button disabled '):btn;
const note=s=>`<div class="notice">${I('info',16)}<span>${s}</span></div>`;
const tools=s=>`<div class="tools wrap">${s}</div>`;
const found=v=>state(v?t('Nalezeno','Found'):t('Nenalezeno','Missing'),v?'running':'stopped');
const verify=()=>B('refresh',t('Znovu ověřit','Check again'),'refresh','adj');
function components(download=false){
 const control=(v,key)=>download?L(key,v?t('Web výrobce','Website'):t('Stáhnout','Download'),'open'):found(v);
 return item('OrcaSlicer',t('Místní konfigurace','Local configuration'),control(d.config,'orcaUrl'),'cube')+
 item('Bambu Connect',t('Kontrola před tiskem','Review before printing'),control(d.connect,'connectUrl'),'printer',1)+
 (download?'':item(t('Přenosový modul','Transfer helper'),t('Pouze při přenosu','Only during transfer'),found(d.helper),'layer',2))+
 item('Bambu Studio',t('Volitelná aplikace','Optional application'),L('studioUrl',t('Web výrobce','Website'),'open'),'grid');
}
function plugin(){
 return panel(t('Doplněk','Plugin'),'plug',
 item(t('Verze v Orce','Installed plugin'),esc(d.plugin||'–'),d.complete?sw('toggle','OrcaBridge',enabled):found(d.complete))+
 item(t('Balíček','Package'),esc(d.package?.version||'–'),tools(B('choose',t('Vybrat ZIP','Choose ZIP'),'folder')+cut(B('install',esc(d.caption),'plus','main'),!d.package||d.error)))+
 item(t('Profil P1S','P1S preset'),'OrcaBridge P1S 0.4',found(d.preset))+item(t('Přenosový modul','Transfer helper'),'OrcaBridge.exe',found(d.helper))+
 note(t('Změny doplňku jsou možné až po zavření Orcy a přenosového modulu.','Close Orca and the transfer helper before changing the plugin.')));
}
function guide(){
 const current=steps()[step];
 const blocked=[false,!d.config||!d.connect,!!d.error,!enabled,!enabled||!d.connect,!enabled||!d.connect][step];
 return `<section class="panel guide"><div class="head"><h2 class="flex">${I('guide',20)}${t('Průvodce nastavením','Setup guide')}</h2><span class="dim">${t('Krok','Step')} ${step+1} / 6</span></div>
 <div class="progress">${times(6,i=>`<span class="${i<step?'done':i===step?'current':''}"></span>`)}</div><div><h3>${current[0]}</h3><p>${current[1]}</p></div>
 <div class="split">${section==='guide'?cut(L('prev',t('Zpět','Back'),'back'),!step):L('first',t('Od začátku','Start over'),'refresh')}${cut(B(section==='guide'?'next':'go:guide',section==='guide'&&step===5?t('Dokončit','Finish'):t('Pokračovat','Continue'),'right','main'),section==='guide'&&blocked)}</div></section>`;
}
function spools(){
 const home=section==='home';
 return `<section class="panel amsbox"><div class="head"><h2 class="flex">${I('spool',20)}${t('Virtuální AMS','Virtual AMS')}</h2>${home?L('go:spool',t('Upravit','Edit'),'gear'):''}</div>
 <div class="spools">${times(Math.min(slots,home?4:16),i=>`<div class="spool">${reel(i)}<span><b>${String.fromCharCode(65+Math.floor(i/4))}${1+i%4}</b><small>${t('Libovolný','Any')}</small></span></div>`)}</div>
 ${note(t('Barvy jsou ilustrační. Skutečné cívky zkontrolujte v Bambu Connect.','Colors are illustrative. Verify the actual spools in Bambu Connect.'))}
 <div class="foot"><span>${t('Počet pozic','Slot count')} · <b class="accent">${slots||t('Externí cívka','External spool')}</b></span>
 ${home?L('go:spool',t('Nastavit','Configure'),'spool'):tools(cut(T('slots:'+(slots-1),t('Odebrat','Remove'),'minus'),slots===0)+cut(T('slots:'+(slots+1),t('Přidat','Add'),'plus'),slots>=16))}</div></section>`;
}
function overview(){
 return heading(t('Přehled propojení','Connection overview'),t('Místní nastavení pro OrcaSlicer a Bambu Connect','Local settings for OrcaSlicer and Bambu Connect'),verify())+`<div class="orcagrid">
 <section class="panel machine"><div class="artbox">${printer()}<div><div class="eyebrow">${t('Virtuální profil','Virtual profile')}</div><h2>Bambu Lab<br>P1S</h2><div class="spec"><div class="flex">${I('nozzle',16)}${t('Tryska 0,4 mm','0.4 mm nozzle')}</div><div class="flex">${I('cube',16)}256 × 256 × 256 mm</div></div></div></div>${item(t('Doplněk OrcaBridge','OrcaBridge plugin'),d.complete?esc(d.plugin):t('Chybí součásti','Missing components'),d.complete?sw('toggle','OrcaBridge',enabled):B('go:guide',t('Nastavit','Set up'),'guide','main'))}</section>
 <section class="panel checklist"><div class="head"><h2 class="flex">${I('plug',20)}${t('Součásti propojení','Components')}</h2>${L('go:tool',t('Údržba','Maintenance'),'tool')}</div>${components()}</section>
 ${spools()+guide()}</div>`;
}
function preferences(){
 return panel(t('Vzhled a spuštění','Appearance and startup'),'gear',item(t('Jazyk','Language'),'',B('lang',en?'Čeština':'English','web'))+
 item(t('Motiv','Theme'),'',`<div class="seg">${[t('Systém','System'),t('Světlý','Light'),t('Tmavý','Dark')].map((s,i)=>`<button data-a="theme:${i}" class="${d.theme===i?'on':''}">${s}</button>`).join('')}</div>`)+
 item(t('Ikona u hodin','Tray icon'),t('Po zavření okna správce zůstane na pozadí.','Keep the manager running after its window closes.'),sw('tray',t('Lišta','Tray'),d.desktop.tray))+
 item(t('Spouštět s Windows','Start with Windows'),d.desktop.tray?t('Skrytě po přihlášení','Hidden at sign-in'):t('Otevře okno správce','Open the manager window'),sw('login',t('Spuštění','Startup'),d.login)));
}
function content(){
 if(d.confirm){
  const copy={install:[d.caption,esc(d.plugin||'–')+' → '+esc(d.package?.version)+'<p>'+esc(d.package?.source)+'</p><p>SHA-256 · '+esc(d.package?.digest)+'</p>'+t('Změní se doplněk a přenosový modul. Doplní se chybějící profil P1S. Kontrolní součet neověřuje autora. Použijte jen důvěryhodný balíček.','Updates the plugin and helper, adding a missing P1S preset. Checksums do not verify the author. Use only a trusted package.')],
    enable:[t('Povolit','Enable'),steps()[4][1]],disable:[t('Vypnout','Disable'),t('Změna se projeví při spuštění Orcy.','Takes effect on the next launch of Orca.')],
    remove:[t('Odinstalovat','Uninstall'),t('Odebere doplněk, oprávnění, profil OrcaBridge P1S 0.4 a přenosový modul. Správce, nastavení i desky zůstanou.','Removes the plugin, permissions, OrcaBridge P1S 0.4 and transfer helper. Keeps the manager, settings and plates.')]}[d.confirm];
  return heading(esc(copy[0])+' OrcaBridge?')+panel(t('Potvrzení změn','Confirm changes'),'tool',`<div class="inset">${copy[1]}</div>`+note(t('Zálohy','Backups')+' · '+esc(d.backups))+`<div class="foot">${B('cancel',t('Zrušit','Cancel'),'close')}${d.busy?verify():B('confirm',esc(copy[0]),'check','main')}</div>`);
 }
 if(section==='home')return overview();
 const title=heading(nav().find(a=>a[0]===section)[1],'OrcaBridge · '+esc(d.version),verify());
 if(section==='guide')return title+guide()+[
 ()=>preferences(),
 ()=>panel(t('Potřebné aplikace','Required apps'),'plug',components(true)+note(t('Po instalaci obě aplikace jednou spusťte a znovu ověřte stav.','Launch both apps once after installation, then check again.'))),
 ()=>panel(t('Místní účet','Local account'),'cube',note(t('V Orce přidejte P1S 0,4 mm, vyberte účet a uložte nastavení. Kontroluje se umístění předvolby.','Add P1S 0.4 mm in Orca, select your account and save. This check covers the preset location.'))+d.accounts.map((n,i)=>item(esc(n),'',B('account:'+i,t('Vybrat','Choose'),'check'))).join('')),
 ()=>plugin(),
 ()=>spools()+note(t('Po restartu Orcy povolte doplněk. Vyberte OrcaBridge P1S 0.4. Nastavení přímo v Orce má přednost.','Restart Orca, approve the plugin and select OrcaBridge P1S 0.4. Orca overrides the slot count.')),
 ()=>note(t('Vyberte desku v Orce, spusťte přenos a zkontrolujte import. Odeslání vždy potvrzujete ručně v Bambu Connectu.','Choose the plate in Orca, start handoff and review the import. Always confirm Send manually in Bambu Connect.'))][step]();
 if(section==='spool')return title+spools()+panel(t('Předání desky','Plate handoff'),'plug',item(t('Předvyplnit cívku AMS','Preselect AMS tray'),t('Volba Pouze import v Orce má přednost. Tisk potvrzujete ručně.','Import only in Orca takes priority. Confirm printing manually.'),sw('auto','AMS',d.auto)));
 if(section==='gear')return title+preferences()+panel(t('Samostatná aplikace','Standalone application'),'layer',item(t('Načítat nové desky','Load new plates'),t('Soubory se samy neodesílají.','Files are never sent automatically.'),sw('follow',t('Desky','Plates'),d.follow))+item(t('Zdroj desek','Plate source'),esc(d.folder||t('Mezipaměť Orcy','Orca cache')),tools(B('folder',t('Složka','Folder'),'folder')+B('reset','Orca','refresh'))));
 if(section==='tool')return title+plugin()+panel(t('Soubory a zálohy','Files and backups'),'folder',item(t('Místní soubory','Local files'),esc(d.backups),tools(B('files',t('Složka','Folder'),'folder')+B('backup',t('Zálohy','Backups'),'history')))+item(t('Odebrat doplněk','Remove plugin'),'',cut(B('remove',t('Odinstalovat','Uninstall'),'close'),!d.any)));
 return title+panel(t('Jak postupovat','How it works'),'help',steps().map(([h,p],i)=>item((i+1)+' · '+h,p,'')).join('')+`<div class="foot">${L('first',t('Spustit průvodce','Start setup'),'right')}</div>`);
}
function style(){document.documentElement.classList.toggle('light',d.theme===1||d.theme===0&&sys.matches)}
sys.addEventListener('change',()=>{if(d)style()});
function render(next){
 const old=$('main'),scroll=old&&next.page===d?.page&&next.confirm===d.confirm?old.scrollTop:0;
 const focus=document.activeElement?.dataset.a;
 d=next;en=!d.cs;section=d.page;enabled=d.enabled&&d.complete;slots=d.slots;step=d.desktop.step;serial=0;
 style();document.documentElement.lang=en?'en':'cs';
 const pages=nav(), n=0;
 root.innerHTML=`<div class="workspace ${openNav?'open':''}">
  <div class="logo"><button data-a="menu" title="${t('Navigace','Navigation')}">${logo(orca,40)}<span class="word">${name}</span></button></div>
 <div class="bar"><span class="word">${name}</span><button class="cmd" data-a="search" aria-label="${t('Hledat','Search')}">${I('search')}<span class="grow clip">${orca?t('Hledat nastavení nebo nástroj','Find settings or tools'):t('Hledat projekt nebo funkci','Find projects or tools')}</span><kbd>Ctrl K</kbd></button><div class="flex health"><i class="dot" style="color:var(${(orca?enabled:n)?'--good':'--muted'})"></i>${orca?(enabled?t('Doplněk zapnutý','Plugin enabled'):t('Doplněk vypnutý','Plugin disabled')):t('Běžící weby','Running sites')+' · '+n}</div></div>
 <nav>${T('menu',t('Rozbalit nebo sbalit navigaci','Expand or collapse navigation'),'menu').replace('class="tool ','class="')}${pages.map(([k,label],i)=>`${i===4?'<div class="grow"></div>':i===2?'<hr>':''}<button data-a="go:${k}" title="${label}" aria-label="${label}" class="${section==k?'on':''}">${I(k,21)}<span>${label}</span></button>`).join('')}</nav>
 <main><div class="stack">${d.error?note(esc(d.error)):''}${content()}${d.busy?note(t('Orca nebo přenos běží, případně nelze ověřit jejich stav. Změny instalace jsou pozastavené.','Orca or the helper is active, or their state is unknown. Installation changes are on hold.')):''}${d.notice?note(esc(d.notice)):''}</div></main></div>`;
 $('main').scrollTop=scroll;
 if(focus)root.querySelector('[data-a="'+CSS.escape(focus)+'"]')?.focus({preventScroll:true});
}
function search(){
 dlg.innerHTML=`<div class="stack"><input type="search" placeholder="${t('Hledat funkce','Find tools')}"><div class="results"></div></div>`;
 const field=dlg.querySelector('input'),key=s=>s.toLowerCase().normalize('NFD').replace(/\p{M}/gu,'');
 field.oninput=()=>{$('.results').innerHTML=nav().filter(([,n])=>key(n).includes(key(field.value))).map(([k,n])=>L('go:'+k,n,k)).join('')};
 field.oninput();dlg.showModal();field.focus();
}
document.addEventListener('click',e=>{
 const a=e.target.closest('button[data-a]')?.dataset.a;if(!a)return;
 dlg.close();
 if(a==='menu'){openNav=!openNav;$('.workspace').classList.toggle('open',openNav);return}
 if(a==='search')return search();
 if(a.startsWith('go:')&&innerWidth<771)openNav=false;
 send(a.replace(/^go:/,''));
});
document.addEventListener('keydown',e=>{
 if(e.ctrlKey&&e.key.toLowerCase()==='k'){e.preventDefault();search()}
 if(e.key==='Escape'&&!dlg.open&&d.confirm)send('cancel');
 if(e.key==='F5'){e.preventDefault();send('refresh')}
 if(e.key==='Enter'&&e.target.matches('dialog input'))$('.results button')?.click()
});
bridge.addEventListener('message',e=>{try{render(e.data)}catch(err){console.error(err);send('failed')}});
send('ready');
