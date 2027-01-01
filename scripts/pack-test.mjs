// Exercise the tarball consumers will receive, outside the source tree.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';

const [pkg] = JSON.parse(execFileSync('npm', ['pack', './npm', '--json'], { encoding: 'utf8' }));
assert.equal(pkg.name, 'kkss-common');
const webviewModules = ['menuFolds', 'navigationCube', 'panelNavigation', 'ribbonTools', 'sizeExpr'];
const modules = [...webviewModules, 'runReceipt', 'companionProbe'];
assert.deepEqual(pkg.files.map(f => f.path).sort(), [
  'LICENSE', 'README.md', 'bind.js', 'common.wasm', 'node.d.ts', 'node.js',
  'package.json', 'web.d.ts', 'web.js',
  ...modules.flatMap(name => [`lib/${name}.js`, `lib/${name}.d.ts`]),
].sort());
const cwd = mkdtempSync(join(tmpdir(), 'kkss-consumer-'));
try {
  writeFileSync(join(cwd, 'package.json'), '{"private":true}');
  execFileSync('npm', ['install', '--offline', '--ignore-scripts', '--no-audit', '--no-fund',
    resolve(pkg.filename)], { cwd, stdio: 'inherit' });
  execFileSync(process.execPath, ['--input-type=module', '-e', `
    import assert from 'node:assert/strict';
    import { createRequire } from 'node:module';
    import { readFileSync } from 'node:fs';
    import { signedDoubleAreas } from 'kkss-common';
    import { createCommon } from 'kkss-common/web';
    const require = createRequire(import.meta.url);
    assert.equal(require('kkss-common/node').hypot3(3, 4, 12), 13);
    const api = await createCommon(readFileSync(require.resolve('kkss-common/common.wasm')));
    assert.equal(api.round(-1.5), -1);
    assert.equal(signedDoubleAreas(new Float64Array([0,0,4,0,0,2]), new Uint32Array([0,3]))[0], 8);
    for (const name of ${JSON.stringify(modules)}) {
      assert.deepEqual(Object.keys(await import('kkss-common/' + name)).sort(), Object.keys(require('kkss-common/' + name)).filter(key => key !== '__esModule').sort());
    }
    assert.equal(require('kkss-common/sizeExpr').parseSizeExpr('0.5*h', ['h']).evaluate({ h: 4 }), 2);
  `], { cwd, stdio: 'inherit' });
  // The types must resolve from the installed package, as in the viewers.
  writeFileSync(join(cwd, 'types.ts'), modules.map(name => `import * as ${name} from 'kkss-common/${name}';`).join('\n') + `
    const receipt: runReceipt.ExecutionReceipt | undefined = runReceipt.parseExecutionReceipt('{}', '.');
    const value: number = sizeExpr.parseSizeExpr('1', []).evaluate({});
    const folded: boolean = menuFolds.isUnfolded(document.body);
    export { receipt, value, folded, navigationCube, panelNavigation, ribbonTools, companionProbe };
  `);
  execFileSync(process.execPath, [resolve('node_modules/typescript/bin/tsc'), '--noEmit', '--strict', '--ignoreConfig', '--module', 'ESNext',
    '--moduleResolution', 'Bundler', '--target', 'ES2021', '--lib', 'ES2021,DOM', '--types', '', 'types.ts'], { cwd, stdio: 'inherit' });

  const executablePath = process.env.CHROME_PATH || ['/usr/bin/google-chrome', '/usr/bin/chromium'].find(existsSync);
  const browser = await chromium.launch({ executablePath });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(15000);
    // Serve only the installed files to a browser and a module worker.
    await page.route('**/*', route => {
      const url = new URL(route.request().url());
      if (url.origin !== 'https://common.test') return route.abort();
      const file = url.pathname.slice(1);
      if (!file) return route.fulfill({ contentType: 'text/html', body: '<title>Common</title>' });
      if (file === 'worker.js') return route.fulfill({ contentType: 'text/javascript', body: `
        import { createCommon } from './web.js';
        const api = await createCommon();
        postMessage(api.hypot3(3, 4, 12));
      ` });
      if (!['bind.js', 'web.js', 'common.wasm', ...webviewModules.map(name => `lib/${name}.js`)].includes(file)) return route.fulfill({ status: 404 });
      return route.fulfill({ path: join(cwd, 'node_modules', pkg.name, file) });
    });
    await page.goto('https://common.test/');
    const result = await page.evaluate(async () => {
      const { createCommon } = await import('./web.js');
      const api = await createCommon();
      const [area] = api.signedDoubleAreas(new Float64Array([0,0,4,0,4,2,0,2]), new Uint32Array([0,4]));
      const missing = await createCommon('./absent.wasm').then(() => false, e => e.message.includes('404'));
      const length = await new Promise((resolve, reject) => {
        const worker = new Worker('./worker.js', { type: 'module' });
        worker.onmessage = event => resolve(event.data);
        worker.onerror = event => reject(Error(event.message));
      });
      return { area, length, missing };
    });
    assert.deepEqual(result, { area: 16, length: 13, missing: true });
    // The webview modules load without a bundler and work on a real page.
    const folds = await page.evaluate(async names => {
      const loaded = await Promise.all(names.map(name => import(`./lib/${name}.js`)));
      const menu = () => {
        document.body.innerHTML = '<div id="menu"><details class="tb-fold" data-fold="a"><summary>A</summary><button>x</button></details></div>';
        loaded[0].rememberFolds(document.querySelector('#menu'), 'folds');
        return document.querySelector('details');
      };
      const first = menu();
      const button = first.querySelector('button');
      const shut = loaded[0].isUnfolded(button);
      const toggled = new Promise(resolve => first.addEventListener('toggle', resolve, { once: true }));
      first.open = true;
      await toggled;
      return { shut, open: loaded[0].isUnfolded(button), remembered: menu().open };
    }, webviewModules);
    assert.deepEqual(folds, { shut: false, open: true, remembered: true });
  } finally {
    await browser.close();
  }
  console.log(pkg.filename, pkg.size, 'bytes, verified in Node, Chromium and a module worker');
} finally {
  rmSync(cwd, { force: true, recursive: true });
}
