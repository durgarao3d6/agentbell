import { invoke } from '@tauri-apps/api/core';

export interface Session {
  id: string;
  agent: string;
  source: string;
  last_observed_status: string;
  sequence: string;
}
export interface Snapshot {
  live_monitoring_verified: boolean;
  sessions: Session[];
}
export const sessionKey = (s: Session): string => JSON.stringify([s.agent,s.source,s.id]);
const labels: Record<string,string> = {
  discovered:'Discovered', running:'Activity observed', waiting:'Input requested',
  stop_observed:'Stop observed', error_reported:'Error reported', ended:'Ended'
};
export const statusLabel = (status: string): string => Object.hasOwn(labels,status) ? labels[status] : 'Unknown signal';

export async function loadSnapshot(): Promise<Snapshot> {
  return invoke<Snapshot>('dashboard_snapshot');
}
