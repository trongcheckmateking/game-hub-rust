// Run the actual hosted bundle under a repository subpath with no external services.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const path = require('node:path');
const { chromium } = require('playwright-core');

async function main() {
  const prefix = '/game-hub-rust/';
  const mime = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.wasm': 'application/wasm' };
  const root = path.resolve('dist/site');
  const server = http.createServer(async (req, res) => {
    const pathname = new URL(req.url, 'http://localhost').pathname;
    const file = path.resolve(root, pathname.slice(prefix.length) || 'index.html');
    if (!pathname.startsWith(prefix) || !file.startsWith(root + path.sep)) {
      res.writeHead(404).end();
      return;
    }
    try {
      const bytes = await fs.readFile(file);
      res.writeHead(200, { 'Content-Type': mime[path.extname(file)] || 'application/octet-stream' });
      res.end(bytes);
    } catch { res.writeHead(404).end(); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  let browser;
  try {
    browser = await chromium.launch({
      executablePath: process.env.CHROME_BIN || '/usr/bin/google-chrome',
      args: ['--no-sandbox', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
    });
    const origin = 'http://127.0.0.1:' + server.address().port;
    for (const mode of ['packed', 'older-browser', 'missing-packed']) {
      const ctx = await browser.newContext({viewport: {width: 1120, height: 820}});
      try {
        if (mode === 'older-browser') await ctx.addInitScript(() => { window.DecompressionStream = undefined; });
        if (mode === 'missing-packed') await ctx.route('**/game-hub.gzip.bin', r => r.fulfill({status: 404}));
        const page = await ctx.newPage();
        const httpRequests = [], errors = [];
        page.on('request', req => { if (/^https?:/.test(req.url())) httpRequests.push(req.url()); });
        page.on('pageerror', e => errors.push(e.message));
        await page.goto(origin + prefix);
        await page.locator('#start').click();
        const scene = name => page.waitForFunction(s => document.body.dataset.scene === s, name, {timeout: 30000});
        await scene('hub');
        assert.ok(httpRequests.every(url => url.startsWith(origin + prefix)));
        assert.equal(httpRequests.filter(url => url.endsWith('game-hub.wasm')).length, mode === 'packed' ? 0 : 1);
        assert.equal(httpRequests.filter(url => url.endsWith('game-hub.gzip.bin')).length, mode === 'older-browser' ? 0 : 1);
        if (mode === 'packed') {
          const initialRequests = httpRequests.length;
          await ctx.setOffline(true);
          async function click(x, y) {
            const r = await page.locator('#glcanvas').boundingBox();
            const scale = Math.min(r.width / 1120, r.height / 720);
            await page.mouse.click(r.x + (r.width - 1120 * scale) / 2 + x * scale,
              r.y + (r.height - 720 * scale) / 2 + y * scale, {delay: 100});
            await page.waitForTimeout(130);
          }
          await click(274,196); await click(202,354); await scene('tutorial');
          assert.equal(await page.locator('#glcanvas').getAttribute('data-game'), 'stones');
          await click(153,621); await scene('playing');
          await page.locator('#pause').click(); await scene('paused');
          await click(500,312); await scene('playing');
          // Each player takes one stone per turn. The 21st move reaches the end screen.
          for (let i = 0; i < 21; i++) {
            const key = ['KeyF','Enter','KeyU'][i % 3];
            await page.keyboard.down(key); await page.waitForTimeout(100);
            await page.keyboard.up(key); await page.waitForTimeout(100);
          }
          await scene('end');
          const scores = await page.evaluate(() => JSON.parse(localStorage.getItem('game-hub.save.v1')).highscores);
          assert.equal(scores['stones:3'], 7);
          await click(500,312); await scene('playing');
          assert.equal(httpRequests.length, initialRequests, 'HTTP requests while playing offline');
        }
        assert.deepEqual(errors, []);
        console.log('hosted:', mode, 'passed');
      } finally { await ctx.close(); }
    }
  } finally {
    if (browser) await browser.close();
    await new Promise(resolve => server.close(resolve));
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
