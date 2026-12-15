// Planche des icônes candidates : node scripts/planche-icones.mjs
import fs from 'node:fs';
import { chromium } from "@playwright/test";
const dir = 'docs/identite';
const svgs = fs.readdirSync(dir).filter(f => f.endsWith('.svg')).sort();
const carte = f => `<figure><div class="g">${fs.readFileSync(`${dir}/${f}`, 'utf8')}</div><div class="p">${fs.readFileSync(`${dir}/${f}`, 'utf8')}</div><figcaption>${f.replace('.svg', '').replace(/^(\d+)-/, 'n° $1 · ').replace(/-/g, ' ')}</figcaption></figure>`;
const html = `<style>body{margin:0;padding:32px;font:500 14px Inter,system-ui;background:#fff;color:#111}
.l{display:grid;grid-template-columns:repeat(5,180px);gap:28px}figure{margin:0;text-align:center}
.g svg{width:128px;height:128px}.p{display:flex;justify-content:center;gap:10px;margin-top:8px}.p svg{width:28px;height:28px}
figcaption{margin-top:8px}.s{background:#0a0a0a;color:#fafafa}</style>
<div class="l">${svgs.map(carte).join('')}</div>`;
const b = await chromium.launch({ args: ['--mute-audio'] });
const p = await b.newPage({ viewport: { width: 1080, height: 600 }, deviceScaleFactor: 2 });
await p.setContent(html);
await p.screenshot({ path: `${dir}/planche-icones.png`, fullPage: true });
await b.close();
