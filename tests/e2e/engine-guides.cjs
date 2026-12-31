// Optional local evidence for the version matrix. No external requests.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const path = require('node:path');
const deps = path.resolve(__dirname, '../../dist/f2-web/node_modules');

(async () => {
  const browser = await chromium.launch({channel: 'chrome'});
  try {
    for (const [engine, version] of [['phaser', '3.90.0'], ['kaplay', '3001.0.19']]) {
      const pkg = path.join(deps, engine);
      assert.equal(require(path.join(pkg, 'package.json')).version, version);
      const page = await browser.newPage();
      const errors = [];
      page.on('pageerror', e => errors.push(e.message));
      await page.route('**/*', route => route.abort());
      await page.setContent('<html><body></body></html>');
      await page.addScriptTag({path: path.join(pkg, 'dist', engine + '.js')});
      await page.evaluate(engine => {
        const bus = new EventTarget();
        const stats = window.stats = {starts: 0, exits: 0, hits: 0};
        function bind() {
          const hit = () => stats.hits++;
          bus.addEventListener('hit', hit);
          stats.starts++;
          bus.dispatchEvent(new Event('hit'));
          return () => {
            stats.exits++;
            bus.removeEventListener('hit', hit);
          };
        }
        if (engine === 'phaser') {
          new Phaser.Game({type: Phaser.CANVAS, width: 160, height: 90,
            audio: {noAudio: true}, scene: {create() {
              this.events.once(Phaser.Scenes.Events.SHUTDOWN, bind());
              if (stats.starts < 3) this.time.delayedCall(10, () => this.scene.restart());
            }}});
        } else {
          const k = kaplay({global: false, width: 160, height: 90, loadingScreen: false});
          k.scene('test', () => {
            k.onSceneLeave(bind());
            if (stats.starts < 3) k.wait(0.02, () => k.go('test'));
          });
          k.go('test');
        }
      }, engine);
      await page.waitForFunction(() => window.stats.starts >= 3, null, {timeout: 8000});
      assert.deepEqual(await page.evaluate(() => window.stats), {starts: 3, exits: 2, hits: 3});
      assert.deepEqual(errors, []);
      console.log(engine, version, browser.version(), 'two restarts, one handler per event');
      await page.close();
    }
  } finally {
    await browser.close();
  }
})().catch(e => {console.error(e); process.exitCode = 1;});
