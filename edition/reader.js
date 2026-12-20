'use strict';
const $ = id => document.getElementById(id);
const pages = JSON.parse($('data').textContent);
const trails = JSON.parse($('lines').textContent);
const chapters = [...new Set(pages.map(a => a.chapter))];
const encode = s => String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const icon = name => `<svg aria-hidden="true"><use href="#i-${name}"/></svg>`;
const pad = (n,size=2) => String(n).padStart(size, '0');
const entry = n => pages[n-1];
const compact = matchMedia('(max-width: 970px)');
const decoder = new TextDecoder();
const all = pages.map(a=>a.number);
let current, wasm, program, alt=false, filter='fullBook', view='pair', needle='', route=-1, scale=1, dark=matchMedia('(prefers-color-scheme: dark)').matches;
let pins = new Set();
try { pins = new Set(JSON.parse(localStorage.getItem('labor-law-rs:bookmarks')||'[]').filter(n=>entry(n))); } catch (_) {}
const readHash = () => /^#\d{1,3}$/.test(location.hash) && entry(+location.hash.slice(1)) || entry(38);
const link = a => `<a href="#${a.number}" ${a===current?'aria-current="page"':''}><i>${pad(a.number)}</i>${encode(a.name)}${pins.has(a.number)?icon('pin'):a.choices.length?icon('fork'):''}</a>`;
const setPressed = (id,value) => $(id).setAttribute('aria-pressed',String(value));
function matches(a, query) {
  const parts = [a.ordinal,a.heading,a.name,a.label,a.text,a.note,...a.output];
  return query.split(/\s+/).every(word=>{
    if(word.startsWith('rust:')) return word.length>5 && a.code.includes(word.slice(5));
    if(word.startsWith('text:')) return word.length>5 && a.text.includes(word.slice(5));
    if(/^第?\d+条?$/.test(word)) return a.number===Number(word.match(/\d+/)[0]);
    if(/^第?[一二三四五六七八九十百零]+条?$/.test(word)) return a.label.slice(1,-1)===word.replace(/^第|条$/g,'');
    return parts.some(s=>s.includes(word));
  });
}
function directory(focusCurrent=false) {
  const q=$('search').value.trim();
  const grouped=filter==='fullBook'&&!q;
  ['fullBook','forks','saved'].forEach(id=>setPressed(id,id===filter));
  $('listNote').hidden=grouped;
  if(!grouped) {
    const hits=pages.filter(a=>(filter==='fullBook'||(filter==='forks'?a.choices.length:pins.has(a.number)))&&(!q||matches(a,q)));
    $('listNote').textContent=`${hits.length} 条`;
    const empty=filter==='saved'&&!q?'还没有书签。按 B 收下这一页。':'没有匹配的条文。试试“小满”或“38”。';
    $('toc').innerHTML=hits.map(link).join('') || `<p class="noHits">${empty}</p>`;
  }else {
    $('toc').innerHTML=chapters.map(i=>{
      const group=pages.filter(a=>a.chapter===i);
      return `<details ${current.chapter===i?'open':''}><summary><i>${pad(i)}</i>${encode(group[0].heading)}${icon('arrow')}</summary>${group.map(link).join('')}</details>`;
    }).join('');
  }
  if(focusCurrent) $('toc').querySelector('[aria-current]')?.scrollIntoView({block:'nearest'});
  else $('toc').scrollTop=0;
}
function menu(open){
  document.body.classList.toggle('showMenu',open&&compact.matches);
  document.body.classList.toggle('folded',!open&&!compact.matches);
  $('openMenu').setAttribute('aria-expanded',String(open));
  $('main').inert=open&&compact.matches;
  if(open) $('toc').querySelector('[aria-current]')?.scrollIntoView({block:'nearest'});
}
function pin(){
  const n=current.number;
  if(pins.has(n))pins.delete(n);else pins.add(n);
  try{localStorage.setItem('labor-law-rs:bookmarks',JSON.stringify([...pins]));}catch(_){}
  pinned();directory(true);
}
function pinned(){
  const yes=pins.has(current.number);
  const label=yes?'移除书签':'保存书签';
  $('pin').title=label+' (B)';
  $('pin').setAttribute('aria-label',label);
  setPressed('pin',yes);
}
function go(n) {
  if(!entry(n))return;
  if(compact.matches)menu(false);
  if(current?.number===n){render();return;}
  location.hash=String(n);
}
function invoke(number,other){
  if(!wasm)return entry(number).output[+other];
  const packed=wasm.read_page(number,+other);
  if(!packed)throw new Error('页码无效');
  const offset=Number(packed&0xffffffffn);
  const length=Number(packed>>32n);
  return decoder.decode(new Uint8Array(wasm.memory.buffer,offset,length));
}
function highlight(code,mark=''){
  const tokens=/\/\/[^\n]*|"(?:[^"\\]|\\.)*"|\b(?:pub|fn|let|mut|struct|enum|match|use|if|else|return|true|false|for|while|in|as|impl|const|move|mod|type)\b|\b(?:u\d+|i\d+|bool|str|String|usize|Vec|None|Some|Ok|Err|Result|Option|Self|self)\b|\b\d+\b|[\p{L}_][\p{L}\d_]*!?(?=\()/gu;
  return code.split('\n').map((line,i)=>{
    let html='',index=0;
    for(const token of line.matchAll(tokens)){
      const t=token[0];
      const kind=t.startsWith('//')?'comment':t.startsWith('"')?'string':/^\d/.test(t)?'number':/^(?:u\d|i\d|str$|bool|usize|self|[A-Z])/.test(t)?'type':line[token.index+t.length]==='('?'func':'keyword';
      html+=encode(line.slice(index,token.index))+`<span class="${kind}">${encode(t)}</span>`;
      index=token.index+t.length;
    }
    return `<span class="line${mark&&line.includes(mark)?' match':''}" data-line="${i+1}">${html+encode(line.slice(index))}</span>`;
  }).join('');
}
function run(animate=false){
  const a=current;
  const call=`${a.name}(${a.choices.length?String(alt):''})`;
  program=`${a.code}\n\nfn main() {\n    println!("{}", ${call});\n}\n`;
  $('call').textContent=call;
  $('choices').querySelectorAll('button').forEach((button,i)=>button.setAttribute('aria-pressed',String(i===+alt)));
  try { $('output').textContent=invoke(a.number,alt); }
  catch(_){ wasm=null; $('output').textContent=a.output[+alt]; }
  $('runtime').textContent=wasm?'Rust · WASM':'Rust · 预先运行';
  $('run').hidden=!wasm;
  if(animate){$('output').classList.remove('settle');void $('output').offsetWidth;$('output').classList.add('settle');}
}
function sequence(){
  if(route!==-1)return trails[route][1];
  if(view==='read')return chapters;
  return all;
}
function pageNumber(n){return view==='read'&&route===-1?pages.find(a=>a.chapter===n)?.number:n;}
function where(){
  const seq=sequence();
  const idx=seq.indexOf(view==='read'&&route===-1?current.chapter:current.number);
  return {seq,idx,prev:pageNumber(seq[idx-1]),next:pageNumber(seq[idx+1])};
}
function updatePager(){
  const {seq,idx,prev,next}=where();
  const title=n=>view==='read'&&route===-1?entry(n).ordinal:entry(n).name;
  $('prevName').textContent=prev?title(prev):'开篇';
  $('nextName').textContent=next?title(next):'末页';
  $('prev').disabled=!prev;$('next').disabled=!next;
  $('progress').innerHTML=`<b>${pad(idx+1,seq.length>99?3:2)}</b><i style="--progress:${100*(idx+1)/seq.length}%"><em></em></i>${pad(seq.length)}`;
}
function continuous(){
  const list=route===-1?pages.filter(a=>a.chapter===current.chapter):trails[route][1].map(entry);
  $('reading').innerHTML=list.map(a=>`<section class="story" id="story-${a.number}"><h2><span>${a.label}</span>${a.name}</h2><div class="prose">${encode(a.output[0])}</div><div class="back"><button class="plain" data-page="${a.number}">${icon('code')}对照这一条</button>${a.choices.length?`<button class="plain" data-switch="${a.number}" aria-pressed="false">${icon('fork')}${encode(a.choices[1])}</button>`:''}</div></section>`).join('');
}
function tabs(){
  ['pair','read','law'].forEach(id=>setPressed(id+'Tab',view===id));
  $('pair').hidden=view!=='pair';$('reading').hidden=view!=='read';$('law').hidden=view==='read';
  $('pin').hidden=view==='read';
  $('title').textContent=view==='read'?(route===-1?current.heading:trails[route][0]):current.name;
  $('breadcrumb').innerHTML=view==='read'?`<b>${route===-1?current.ordinal:'阅读线索'}</b>`:`<b>${current.label}</b><i>/</i><span>${current.ordinal}　${current.heading}</span>`;
  $('title').classList.toggle('long',$('title').textContent.length>=6);
  document.title=`${$('title').textContent} · 劳动法.rs`;
  if(view==='read')continuous();
  document.querySelector('footer').hidden=view==='read'&&route!==-1;
  updatePager();
}
function render(){
  current=readHash();alt=false;
  if(route!==-1&&!trails[route][1].includes(current.number))route=-1;
  $('trail').hidden=route===-1;
  if(route!==-1) $('trail').innerHTML=`${icon('route')}${trails[route][0]}　${trails[route][1].map(n=>`<button data-jump="${n}" ${n===current.number?'aria-current="page"':''}>${n}</button>`).join('')}<button id="stopTrail">退出线索 ×</button>`;
  const a=current;
  for(const id of ['label','margin','note'])$(id).textContent=a[id];
  $('text').innerHTML=a.text.split('\n').map(p=>{
    const item=p.match(/^（[一二三四五六七八九十]+）/);
    return item?`<p class="clause"><span>${item[0]}</span>${encode(p.slice(item[0].length))}</p>`:`<p>${encode(p)}</p>`;
  }).join('');
  $('sideNote').hidden=!a.margin&&!a.links.length;
  $('links').innerHTML=a.links.map(([name,url])=>`<a href="${encode(url)}" target="_blank" rel="noopener noreferrer">${encode(name)} ↗</a>`).join('');
  $('proof').hidden=!a.proof;$('proof').open=false;
  if(a.proof){
    const [q,from,to,code,why]=a.proof;
    $('question').textContent=q;
    $('diff').innerHTML=`<code>− ${encode(from)}</code><code>+ ${encode(to)}</code>`;
    $('error').textContent=`rustc · ${code}（已在本地验证）`;
    $('why').textContent=why;
  }
  $('filename').textContent=`${a.heading}.rs`;
  $('choices').hidden=!a.choices.length;
  $('choices').innerHTML=a.choices.map((choice,i)=>`<button data-option="${i}">${encode(choice)}</button>`).join('');
  $('snippet').innerHTML=highlight(a.code,needle);
  $('search').value='';
  if(compact.matches)menu(false);
  directory(true);pinned();tabs();run();
  window.scrollTo(0,0);
}
function theme(){
  document.documentElement.dataset.theme=dark?'dark':'light';
  $('theme').innerHTML=icon(dark?'sun':'moon');
  $('theme').setAttribute('aria-label',dark?'切换浅色模式':'切换深色模式');
}
function size(delta){scale=Math.max(.85,Math.min(1.4,scale+delta));document.documentElement.style.setProperty('--scale',scale);}
function hit(a){
  const q=$('search').value.trim();
  needle=q.startsWith('rust:')?q.slice(5).split(/\s/)[0]:'';
  if(needle)view='pair';else if(q.startsWith('text:'))view='law';
  if(!needle && view==='read')view='pair';
  $('search').blur();go(+a.hash.slice(1));
}
for(const id of ['fullBook','forks','saved']) $(id).onclick=()=>{filter=id;$('search').value='';directory(true)};
for(const id of ['pair','read','law']) $(id+'Tab').onclick=()=>{view=id;tabs()};
$('theme').onclick=()=>{dark=!dark;theme()};
$('aboutButton').onclick=()=>$('about').showModal();
$('routeBtn').onclick=()=>$('routes').showModal();
$('routesList').innerHTML=trails.map(([name,ids],i)=>`<button data-route="${i}"><i>${pad(i+1)}</i>${encode(name)}<small>${ids.length} 条</small>${icon('arrow')}</button>`).join('');
$('routesList').onclick=e=>{
  const button=e.target.closest('[data-route]');if(!button)return;
  route=+button.dataset.route;
  $('routes').close();filter='fullBook';view='pair';needle='';go(trails[route][1][0]);
};
$('trail').onclick=e=>{
  if(e.target.id==='stopTrail'){route=-1;render();}
  else if(e.target.dataset.jump){view='pair';go(+e.target.dataset.jump);}
};
$('reading').onclick=e=>{
  const page=e.target.closest('[data-page]'),button=e.target.closest('[data-switch]');
  if(page){view='pair';go(+page.dataset.page);}
  if(button){
    const a=entry(+button.dataset.switch),other=button.getAttribute('aria-pressed')!=='true';
    button.setAttribute('aria-pressed',String(other));
    button.innerHTML=icon('fork')+encode(a.choices[1-Number(other)]);
    button.closest('.story').querySelector('.prose').textContent=invoke(a.number,other);
  }
};
$('bookmarks').onclick=()=>{menu(true);$('saved').click()};
$('pin').onclick=pin;
$('bigger').onclick=()=>size(.1);$('smaller').onclick=()=>size(-.1);
$('prev').onclick=()=>go(where().prev);$('next').onclick=()=>go(where().next);
$('openMenu').onclick=()=>{const open=$('openMenu').getAttribute('aria-expanded')!=='true';menu(open)};
$('closeMenu').onclick=$('shade').onclick=()=>{menu(false);$('openMenu').focus()};
$('home').onclick=e=>{e.preventDefault();route=-1;view='pair';filter='fullBook';needle='';go(1)};
$('toc').onclick=e=>{
  const a=e.target.closest('a');
  if(a&&!e.metaKey&&!e.ctrlKey){e.preventDefault();hit(a);}
};
$('search').oninput=()=>directory();
$('search').onkeydown=e=>{
  if(e.key==='Enter'&&!e.isComposing){const a=$('toc').querySelector('a');if(a)hit(a);}
};
$('choices').onclick=e=>{if(e.target.dataset.option!==undefined){alt=!!Number(e.target.dataset.option);run(true)}};
$('run').onclick=()=>run(true);
$('expand').onclick=()=>{$('biggerCode').innerHTML=highlight(program,needle);$('codeZoom').showModal()};
$('proofLinks').innerHTML=pages.filter(a=>a.proof).map(a=>`<a href="#${a.number}">${a.label}</a>`).join('、');
$('proofLinks').onclick=e=>{if(e.target.matches('a')){e.preventDefault();$('about').close();view='pair';route=-1;go(+e.target.hash.slice(1))}};
$('save').onclick=()=>download(program,`article_${pad(current.number,3)}.rs`);
$('saveProof').onclick=()=>{
  const [q,from,to,code]=current.proof;
  download(`// ${q}\n// 这张校样故意改错一行，预期 rustc 报 ${code}。\n`+program.replace(from,to),`proof_${pad(current.number,3)}.rs`);
};
function download(source,filename){
  const a=document.createElement('a');
  a.href=URL.createObjectURL(new Blob([source],{type:'text/plain;charset=utf-8'}));
  a.download=filename;
  a.click();setTimeout(()=>URL.revokeObjectURL(a.href),2000);
};
$('copy').onclick=async()=>{
  try {await navigator.clipboard.writeText(program);$('copy').textContent='已复制';}
  catch (_) {
    const text=document.createElement('textarea');text.value=program;text.setAttribute('readonly','');
    document.body.append(text);text.select();
    const ok=document.execCommand('copy');text.remove();
    if(ok)$('copy').textContent='已复制';else $('save').click();
  }
  setTimeout(()=>{$('copy').innerHTML=icon('copy')+'复制'},1800);
};
document.addEventListener('keydown',e=>{
  if(e.ctrlKey||e.altKey||e.metaKey||e.isComposing||document.querySelector('dialog[open]'))return;
  if(e.key==='Escape'){
    e.preventDefault();
    if($('search').value){$('search').value='';directory(true);}
    else{$('search').blur();if(compact.matches)menu(false);}
    return;
  }
  if(e.target.matches('input,select,textarea,pre'))return;
  if(e.key==='/'){e.preventDefault();menu(true);filter='fullBook';directory(true);$('search').focus();$('search').select();}
  if(e.key.toLowerCase()==='b'&&view!=='read')pin();
  if(view==='read'&&route!==-1)return;
  if(e.key==='ArrowLeft')go(where().prev);
  if(e.key==='ArrowRight')go(where().next);
});
window.addEventListener('hashchange',render);
compact.addEventListener('change',()=>menu(!compact.matches));
theme();
try{
  const bytes=Uint8Array.from(atob($('wasm').textContent),c=>c.charCodeAt(0));
  wasm=new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
}catch(_){wasm=null;}
menu(!compact.matches);render();
