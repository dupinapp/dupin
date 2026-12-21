import { chromium } from 'playwright';
const browser = await chromium.launch();
try {
  const page = await browser.newPage({viewport:{width:1440,height:1000},deviceScaleFactor:1});
  for (const [name,path] of [['docs-linux','/docs/linux/'],['download','/download/']]) {
    await page.goto('http://127.0.0.1:4173'+path);
    await page.getByRole('combobox',{name:'Operating system'}).waitFor();
    await page.getByRole('link',{name:'Download Linux ARM64'}).waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path:'../evidence/'+name+'.png'});
  }
} finally { await browser.close(); }
