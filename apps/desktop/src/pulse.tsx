import { useEffect, useRef, useState } from 'react';
import { sessionKey, statusLabel, type Session } from './sessions';

function priority(status: string): number {
  switch(status) {
    case 'waiting': return 0;
    case 'error_reported': return 1;
    case 'stop_observed': return 2;
    default: return 3;
  }
}

export function attentionSessions(sessions: readonly Session[], query: string): Session[] {
  const term = query.trim().toLowerCase();
  return sessions.filter(s=>priority(s.last_observed_status)<3 &&
    [s.agent,s.source,s.id,statusLabel(s.last_observed_status)].join(' ').toLowerCase().includes(term))
    .sort((a,b)=>priority(a.last_observed_status)-priority(b.last_observed_status) ||
      b.sequence.length-a.sequence.length || b.sequence.localeCompare(a.sequence) ||
      sessionKey(a).localeCompare(sessionKey(b))).slice(0,100);
}

interface Props {
  sessions: readonly Session[];
  stale: boolean;
  available: boolean;
  onClose: ()=>void;
  onSelect: (key:string)=>void;
}

export function Pulse({sessions,stale,available,onClose,onSelect}: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const [query,setQuery] = useState('');
  const items = attentionSessions(sessions,query);
  useEffect(()=>{
    const node = dialog.current;
    node?.showModal();
    search.current?.focus();
    return ()=>{if(node?.open) node.close();};
  },[]);
  function close() {
    dialog.current?.close();
    onClose();
  }

  function select(key: string) {
    dialog.current?.close();
    onSelect(key);
  }

  return <dialog ref={dialog} className="pulse" aria-labelledby="pulse-title"
    onCancel={e=>{e.preventDefault();close();}}>
    <div className="section-heading"><h2 id="pulse-title">Pulse</h2><button onClick={close}>Close · Esc</button></div>
    <p className="muted">Recorded attention signals, not verified live activity.</p>
    {stale && <p role="status">Snapshot unavailable; observations may be stale.</p>}
    <label className="search">Find attention signals<input ref={search} value={query}
      onChange={e=>setQuery(e.target.value)} placeholder="Search agent, client or session"
      onKeyDown={e=>{if(e.key==='Enter' && items[0]) {e.preventDefault();select(sessionKey(items[0]));}}}/></label>
    <p className="muted" role="status">{available ? items.length+' shown (maximum 100)' : 'No snapshot available'}</p>
    {available && items.length===0 && <p className="empty">No matching recorded attention signals.</p>}
    <ul className="sessions">{items.map(s=><li key={sessionKey(s)}><button className="session"
      onClick={()=>select(sessionKey(s))}>
      <span className="agent">{s.agent}<small>{s.source} · {s.id}</small></span>
      <span className={'signal '+(s.last_observed_status==='waiting'?'attention':'')}>{statusLabel(s.last_observed_status)}</span>
    </button></li>)}</ul>
  </dialog>;
}
