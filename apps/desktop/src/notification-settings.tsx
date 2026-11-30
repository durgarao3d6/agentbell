import { invoke, isTauri } from '@tauri-apps/api/core';
import { useEffect, useState, type FormEvent } from 'react';

type Settings = {
  input: boolean;
  errors: boolean;
  stops: boolean;
  quiet_hours: [number, number] | null;
};

function formatTime(minutes: number): string {
  const hours = Math.floor(minutes / 60).toString().padStart(2, '0');
  return hours + ':' + (minutes % 60).toString().padStart(2, '0');
}

function readTime(time: string): number {
  const [hours, minutes] = time.split(':').map(Number);
  return hours * 60 + minutes;
}

export function NotificationSettings() {
  const [settings, setSettings] = useState<Settings>();
  const [message, setMessage] = useState('');
  const [saving, setSaving] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const native = isTauri();

  useEffect(() => {
    if (!native) return;
    let active = true;
    invoke<Settings>('load_notification_settings').then(
      value => { if (active) { setSettings(value); setMessage(''); } },
      () => { if (active) setMessage('Could not load notification preferences.'); },
    );
    return () => { active = false; };
  }, [native, attempt]);

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!settings || saving) return;
    const fields = new FormData(event.currentTarget);
    const quietHours: Settings['quiet_hours'] = settings.quiet_hours
      ? [readTime(String(fields.get('quiet-start'))), readTime(String(fields.get('quiet-end')))]
      : null;
    if (quietHours && quietHours[0] === quietHours[1]) {
      setMessage('Choose different start and end times.');
      return;
    }
    setMessage('');
    setSaving(true);
    try {
      const saved = {...settings, quiet_hours: quietHours};
      await invoke('save_notification_settings', {settings: saved});
      setSettings(saved);
      setMessage('Preferences saved.');
    } catch {
      setMessage('Could not save notification preferences.');
    } finally {
      setSaving(false);
    }
  }

  if (!native) return null;
  return <details>
    <summary>Notification preferences</summary>
    <p>Delivery is disabled while live monitoring is unverified. Saved preferences will apply when delivery is available.</p>
    {settings ? <form onSubmit={save}>
      <fieldset disabled={saving}>
        <legend>Notify about</legend>
        <div><label><input type="checkbox" checked={settings.input} onChange={e=>setSettings({...settings, input:e.target.checked})} /> Input requested</label></div>
        <div><label><input type="checkbox" checked={settings.errors} onChange={e=>setSettings({...settings, errors:e.target.checked})} /> Error reported</label></div>
        <div><label><input type="checkbox" checked={settings.stops} onChange={e=>setSettings({...settings, stops:e.target.checked})} /> Stop observed</label></div>
      </fieldset>
      <fieldset disabled={saving}>
        <legend>Quiet hours</legend>
        <label><input type="checkbox" checked={settings.quiet_hours !== null}
          onChange={e=>setSettings({...settings, quiet_hours:e.target.checked ? [1320, 420] : null})} /> Use local quiet hours</label>
        {settings.quiet_hours && <div>
          <label>Start <input name="quiet-start" type="time" required defaultValue={formatTime(settings.quiet_hours[0])} /></label>{' '}
          <label>End <input name="quiet-end" type="time" required defaultValue={formatTime(settings.quiet_hours[1])} /></label>
        </div>}
      </fieldset>
      <button type="submit" disabled={saving}>{saving ? 'Saving…' : 'Save preferences'}</button>
    </form> : message ? <button type="button" onClick={()=>{setMessage(''); setAttempt(previous => previous + 1);}}>Retry</button> : <p>Loading preferences…</p>}
    <p role="status">{message}</p>
  </details>;
}
