import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { Glance } from './glance';
import { Workspace } from './workspace';
import './styles.css';

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root');
createRoot(root).render(<StrictMode>{location.hash === '#glance' ? <Glance /> : <Workspace />}</StrictMode>);
