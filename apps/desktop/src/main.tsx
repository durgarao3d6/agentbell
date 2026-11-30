import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { Glance } from './glance';
import { Workspace } from './workspace';
import './styles.css';

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root');
const isGlance = isTauri() && getCurrentWindow().label === 'glance';
createRoot(root).render(<StrictMode>{isGlance ? <Glance /> : <Workspace />}</StrictMode>);
