// Icône source 1024 px (plein cadre pour Windows) à partir de public/favicon.svg : node scripts/icones.mjs
// puis npx tauri icon scripts/icone-1024.png
import { chromium } from '@playwright/test';
import fs from 'node:fs';
const svg = fs.readFileSync('public/favicon.svg', 'utf8');
const b = await chromium.launch({ args: ['--mute-audio'] });
const p = await b.newPage({ viewport: { width: 1024, height: 1024 } });
await p.setContent(`<style>body{margin:0}svg{width:1024px;height:1024px;display:block}</style>${svg}`);
await p.screenshot({ path: 'scripts/icone-1024.png', omitBackground: true });
await b.close();
