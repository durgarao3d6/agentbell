import {useEffect,useRef,useState} from 'react';
import {createRoot} from 'react-dom/client';
import './style.css';
type Chapter={id:string;title:string;html:string;search:string};
const groups=[
{title:'Programming',desc:'Types, memory & ownership',match:'crates/domain',color:'lilac',symbol:'01'},
{title:'Data systems',desc:'Storage & consistency',match:'crates/persistence|crates/ingestion',color:'sage',symbol:'02'},
{title:'Architecture',desc:'Patterns & boundaries',match:'crates/adapters|crates/application|crates/dashboard',color:'peach',symbol:'03'},
{title:'Security',desc:'Cryptography & trust',match:'crates/protocol|crates/model-security',color:'rose',symbol:'04'},
{title:'Systems',desc:'Processes & communication',match:'crates/transport',color:'blue',symbol:'05'},
{title:'Frontend',desc:'Design & interaction',match:'apps/desktop',color:'gold',symbol:'06'}];
function read<T,>(key:string,fallback:T):T{try{return JSON.parse(localStorage.getItem(key)??'null')??fallback}catch{return fallback}}
function save(key:string,value:unknown){try{localStorage.setItem(key,JSON.stringify(value))}catch{}}
function matches(c:Chapter,g:typeof groups[number]){return g.match.split('|').some(p=>c.id.includes(p))}
function hash(){try{return decodeURIComponent(location.hash.slice(1))}catch{return ''}}
function App(){
 const main=useRef<HTMLElement>(null);
 const [chapters,setChapters]=useState<Chapter[]>([]),[error,setError]=useState(false),[route,setRoute]=useState(hash),[query,setQuery]=useState(''),[studied,setStudied]=useState<string[]>(()=>{const v=read<unknown>('academy-studied',[]);return Array.isArray(v)?v.filter((x):x is string=>typeof x==='string'):[]}),[theme,setTheme]=useState(()=>read('academy-theme','system'));
 useEffect(()=>{fetch(import.meta.env.BASE_URL+'chapters.json').then(r=>{if(!r.ok)throw Error();return r.json()}).then(setChapters).catch(()=>setError(true));const change=()=>setRoute(hash());window.addEventListener('hashchange',change);return()=>window.removeEventListener('hashchange',change)},[]);
 useEffect(()=>{document.documentElement.dataset.theme=theme;save('academy-theme',theme)},[theme]);
 const current=chapters.find(c=>c.id===route),group=groups.find(g=>g.color===route),visible=chapters.filter(c=>(!group||matches(c,group))&&(!query||c.search.includes(query.toLowerCase())||c.id.includes(query.toLowerCase()))),count=chapters.filter(c=>studied.includes(c.id)).length;
 const page = current?.id ?? group?.color ?? '';
 useEffect(() => {
   if (!page && document.activeElement?.id === 'search') return;
   if (page) main.current?.focus({preventScroll: true});
   window.scrollTo(0, 0);
 }, [page]);
 const href=(id:string)=>'#'+encodeURIComponent(id);
 const toggle=()=>{if(!current)return;const next=studied.includes(current.id)?studied.filter(x=>x!==current.id):[...studied,current.id];setStudied(next);save('academy-studied',next)};
 const index=chapters.indexOf(current!);
 return <><button className="skip-link" onClick={()=>main.current?.focus()}>Skip to content</button><header><a className="brand" href="#"><span className="mark">A</span> AgentBell <small>Academy</small></a><div className="header-right"><span>{count} / {chapters.length} studied</span><button onClick={()=>setTheme(theme==='system'?'light':theme==='light'?'dark':'system')}>Theme: {theme}</button></div></header>
 <div className="layout"><aside><label htmlFor="search">Find a chapter</label><input id="search" type="search" value={query} onChange={e=>{setQuery(e.target.value);if(current)location.hash=''}} placeholder="Search concepts…"/><nav aria-label="Curriculum"><a href="#">Overview</a>{groups.map(g=><a key={g.color} href={href(g.color)} aria-current={group===g?'page':undefined}>{g.title}</a>)}<div className="nav-label">Chapters</div>{visible.map(c=><a key={c.id} href={href(c.id)} aria-current={current===c?'page':undefined}>{studied.includes(c.id)?'✓ ':''}{c.title}</a>)}</nav></aside>
 <main ref={main} tabIndex={-1}>{error?<p role="alert">Curriculum unavailable. Reload to retry.</p>:current?<><div className="eyebrow">{current.id}</div><article dangerouslySetInnerHTML={{__html:current.html}}/><div className="actions"><a href={index>0?href(chapters[index-1].id):'#'}>Previous</a><button onClick={toggle}>{studied.includes(current.id)?'Studied ✓ — undo':'Mark as studied'}</button><a href={index<chapters.length-1?href(chapters[index+1].id):'#'}>Next</a></div></>:<><section className="hero"><div className="eyebrow">THE ENGINEERING CURRICULUM</div><h1>Learn deeply.<br/>Build better.</h1><p>From foundational concepts to independent engineering.</p><div className="orbit" aria-hidden="true"/><div className="hero-note" aria-hidden="true">Explore · Understand · Build</div></section><section className="progress"><div><strong>Your learning journey</strong><p>{count} of {chapters.length} chapters studied</p></div><progress value={count} max={chapters.length||1}/></section><h2>{group?group.title:'Explore the curriculum'}</h2>{!group&&!query&&<div className="cards">{groups.map(g=><a key={g.color} className={'topic '+g.color} href={href(g.color)}><div className="art" aria-hidden="true"><span>{g.symbol}</span><i/><b/></div><div className="topic-copy"><h3>{g.title}</h3><p>{g.desc}</p><small>{chapters.filter(c=>matches(c,g)).length} guides <span>↗</span></small></div></a>)}</div>}<h2>{query?'Search results':'Chapter library'}</h2><div className="library">{visible.map(c=><a key={c.id} href={href(c.id)}>{c.title}<span>{studied.includes(c.id)?'✓':'↗'}</span></a>)}</div></>}</main></div></>
}
createRoot(document.getElementById('root')!).render(<App/>);
