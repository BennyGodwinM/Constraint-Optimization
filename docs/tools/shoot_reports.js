// Screenshot HTML reports for the guide with the preinstalled Chromium.
//   node docs/tools/shoot_reports.js <report.html> <out-prefix> [<report.html> <out-prefix> ...]
// Writes <out-prefix>-top.png (first screen) and <out-prefix>-full.png (whole page).
const { chromium } = require('playwright');
(async () => {
  const args = process.argv.slice(2);
  const browser = await chromium.launch();
  for (let i = 0; i + 1 < args.length; i += 2) {
    const page = await browser.newPage({ viewport: { width: 1200, height: 800 }, deviceScaleFactor: 1 });
    await page.goto('file://' + args[i]);
    await page.waitForTimeout(500);
    await page.screenshot({ path: args[i + 1] + '-top.png' });
    await page.screenshot({ path: args[i + 1] + '-full.png', fullPage: true });
    console.log('  ' + args[i + 1].split('/').pop() + '-{top,full}.png');
    await page.close();
  }
  await browser.close();
})();
