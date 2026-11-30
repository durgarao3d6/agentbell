import { useEffect, useRef, useState } from 'react';
import { NotificationSettings } from './notification-settings';
import { Pulse } from './pulse';
import { loadSnapshot, sessionKey, statusLabel, type Snapshot } from './sessions';

export function Workspace() {
  const [snapshot,setSnapshot] = useState<Snapshot | null>(null);
  const [query,setQuery] = useState('');
  const [selected,setSelected] = useState('');
  const [busy,setBusy] = useState(false);
  const [error,setError] = useState(false);
  const [pulseOpen,setPulseOpen] = useState(false);
  const pulseButton = useRef<HTMLButtonElement>(null);
  const pending = useRef(false);
  const search = useRef<HTMLInputElement>(null);

  async function refresh() {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    try { setSnapshot(await loadSnapshot()); setError(false); }
    catch { setError(true); }
    finally { pending.current = false; setBusy(false); }
  }

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => {
      if (document.visibilityState === 'visible') void refresh();
    }, 5000);
    function onVisibility() {
      if (document.visibilityState === 'visible') void refresh();
    }
    document.addEventListener('visibilitychange', onVisibility);
    function shortcut(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault(); setPulseOpen(true); return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
        if (!document.querySelector('dialog[open]')) { event.preventDefault(); search.current?.focus(); }
      }
    }
    window.addEventListener('keydown',shortcut);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', onVisibility);
      window.removeEventListener('keydown',shortcut);
    };
  }, []);

  const sessions = snapshot?.sessions ?? [];
  const filtered = sessions.filter(s => [s.agent,s.source,s.id,statusLabel(s.last_observed_status)]
    .join(' ').toLowerCase().includes(query.trim().toLowerCase()));
  const current = filtered.find(s => sessionKey(s) === selected) ?? filtered[0];

  return <main className="workspace">
    <header className="toolbar">
      <h1><span className="brand-mark" aria-hidden="true">A</span> AgentBell<span> / Workspace</span></h1>
      <div className="toolbar-actions"><button ref={pulseButton} onClick={()=>setPulseOpen(true)}>Pulse <kbd>Ctrl K</kbd></button><button onClick={() => void refresh()} disabled={busy}>{busy ? 'Refreshing…' : 'Refresh'}</button></div>
    </header>
    <div className="connection" role="status">
      {error ? 'Snapshot unavailable. Previously loaded observations may be stale.' :
        snapshot?.live_monitoring_verified ? 'Monitoring verified' : 'Live monitoring not verified'}
    </div>
    <div className="overview" aria-label="Recorded session summary">
      <div className="metric"><span>Recorded sessions</span><strong>{snapshot ? sessions.length : '—'}</strong></div>
      <div className="metric"><span>Last signal: input requested</span><strong>{snapshot ? sessions.filter(s=>s.last_observed_status==='waiting').length : '—'}</strong></div>
      <div className="metric"><span>Last signal: stop observed</span><strong>{snapshot ? sessions.filter(s=>s.last_observed_status==='stop_observed').length : '—'}</strong></div>
    </div>
    <div className="panes">
      <section className="session-pane" aria-label="Sessions">
        <div className="section-heading"><h2>Sessions</h2><span>{filtered.length}</span></div>
        <label className="search">Find a session <input ref={search} value={query} onChange={e=>setQuery(e.target.value)} placeholder="Agent, client or identifier" /></label>
        {filtered.length === 0 && <p className="empty">{busy ? 'Loading observations…' : error ? 'Refresh to retry the local connection.' : query ? 'No matching sessions.' : 'No recorded sessions yet.'}</p>}
        <ul className="sessions">{filtered.map(s => <li key={sessionKey(s)}>
          <button className="session" aria-pressed={current === s} onClick={()=>setSelected(sessionKey(s))}>
            <span className="agent">{s.agent}<small>{s.source}</small></span>
            <span className={'signal '+(s.last_observed_status === 'waiting' ? 'attention' : '')}>{statusLabel(s.last_observed_status)}</span>
          </button>
        </li>)}</ul>
      </section>
      <section className="inspector" aria-label="Session inspector">
        <h2>Inspector</h2>
        {current ? <><h3>{current.agent}</h3><p>{statusLabel(current.last_observed_status)}</p>
          <dl><dt>Client</dt><dd>{current.source}</dd><dt>Session identifier</dt><dd className="mono">{current.id}</dd><dt>Journal sequence</dt><dd className="mono">{current.sequence}</dd></dl>
          <p className="muted">Historical observation, not proof of current activity or task success.</p></> :
          <p className="empty">Select a recorded session to inspect its latest signal.</p>}
      </section>
    </div>
    <NotificationSettings />
    {pulseOpen && <Pulse sessions={sessions} stale={error} available={snapshot !== null} onClose={()=>{setPulseOpen(false); pulseButton.current?.focus();}} onSelect={key=>{setQuery(''); setSelected(key); setPulseOpen(false); pulseButton.current?.focus();}} />}
    <footer>Local session history · Refreshes every 5s while visible <span>Voice disabled</span></footer>
  </main>;
}
