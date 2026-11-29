import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export function Glance() {
  const [counts,setCounts] = useState<[number,number,number] | null>(null);
  const [stale,setStale] = useState(false);
  useEffect(()=>{
    let active = true;
    let pending = false;
    async function refresh() {
      if (!active || pending || document.visibilityState !== 'visible') return;
      pending = true;
      try {
        const result = await invoke<[number,number,number]>('glance_summary');
        if(active) {setCounts(result);setStale(false);}
      } catch {if(active) setStale(true);}
      finally {pending=false;}
    }
    void refresh();
    const timer = window.setInterval(()=>void refresh(),5000);
    document.addEventListener('visibilitychange',refresh);
    return ()=>{active=false;window.clearInterval(timer);document.removeEventListener('visibilitychange',refresh);};
  },[]);
  return <main className="glance">
    <h1>AgentBell · Glance</h1>
    <div className="glance-counts">{['Input','Errors','Stops'].map((label,i)=>
      <span key={label}><strong>{counts?.[i] ?? '—'}</strong>{label}</span>)}</div>
    <p role="status">{stale?'Snapshot unavailable · counts may be stale':'Recorded signals · live monitoring not verified'}</p>
  </main>;
}
