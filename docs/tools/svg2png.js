// node docs/tools/svg2png.js in.svg out.png size   (renders with the preinstalled Chromium)
const { chromium } = require('playwright');
const fs = require('fs');
(async () => {
  const [src, out, size] = process.argv.slice(2);
  const n = parseInt(size || '512', 10);
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: n, height: n } });
  const svg = fs.readFileSync(src, 'utf8').replace('<svg ', `<svg style="width:${n}px;height:${n}px;display:block" `);
  await p.setContent(`<html><body style="margin:0;background:transparent">${svg}</body></html>`);
  await p.screenshot({ path: out, omitBackground: true });
  await b.close();
})();
