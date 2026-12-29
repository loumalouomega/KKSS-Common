// Run only the named pure functions at the reviewed commits. No checkout,
// generated viewer, npm install or external dependencies required.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { stripTypeScriptTypes } from 'node:module';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

if (!process.argv[2]) throw Error('Usage: node study/probe.mjs /path/to/KKSS');
const root = resolve(process.argv[2]);
const rev = '71cde79c5550e42083a8d6205fbc538603c34568';
function show(repo, key) {
  return execFileSync('git', ['-C', resolve(root, repo), 'show', key], { encoding: 'utf8' });
}
const pins = { '.': rev };
for (const name of ['cad', 'mesh', 'problemtypes']) {
  pins[name] = execFileSync('git', ['-C', root, 'rev-parse', rev + ':' + name], { encoding: 'utf8' }).trim();
}

// These declarations end with an unindented brace in the pinned files.
// Import just the declaration so private helpers can be probed without
// starting Electron, loading a solver or executing top-level module code.
async function helper(repo, file, name) {
  const source = show(repo, pins[repo] + ':' + file);
  const start = new RegExp('^(?:export )?function ' + name + '[(]', 'm').exec(source);
  assert.ok(start, file + ' ' + name);
  const end = source.indexOf('\n}', start.index);
  assert.ok(end > start.index);
  const declaration = source.slice(start.index, end + 2).replace(/^export /, '');
  const js = stripTypeScriptTypes('export ' + declaration);
  return (await import('data:text/javascript,' + encodeURIComponent(js)))[name];
}

const area = [
  ['KKSS field differences', 2, await helper('.', 'app/main/services/workflows/fieldDifferences.ts', 'polygonSignedArea2')],
  ['KKSS interface', 2, await helper('.', 'app/main/services/workflows/nonmatchingInterface.ts', 'polygonSignedArea2')],
  ['CAD CSG', 1, await helper('cad', 'src/csgModel.ts', 'signedArea2')],
  ['CAD nesting', 1, await helper('cad', 'src/loopNesting.ts', 'signedArea2d')],
  ['Mesh section', 1, await helper('mesh', 'src/sections/profile.ts', 'signed')],
  ['Problemtypes section', 1, await helper('problemtypes', 'src/problemtype/sections/profile.ts', 'signed')],
];
const box = [[0, 0], [4, 0], [4, 2], [0, 2]];
const concave = [[0, 0], [4, 0], [4, 2], [2, 1], [0, 2]];
const bow = [[0, 0], [4, 2], [0, 2], [4, 0]];
const cases = [[box, 8], [box.toReversed(), -8], [[...box, box[0]], 8],
  [concave, 6], [bow, 0], [[[0, 0], [2, 2], [3, 3]], 0],
  [box.map(([x, y]) => [x - 37, y + 42]), 8]];
for (const [label, factor, fn] of area) {
  for (const [ring, expected] of cases) assert.equal(fn(ring), factor * expected, label);
  console.log(label, cases.length, 'passed, returns', factor + 'A');
}

const cad = await helper('cad', 'src/loopNesting.ts', 'pointInPolygon');
const lasso = await helper('mesh', 'src/parser/selectionCore.ts', 'pointInPolygon');
const mesh = await helper('mesh', 'src/sections/analysis.ts', 'inside');
const pt = await helper('problemtypes', 'src/problemtype/sections/analysis.ts', 'inside');
const classify = (ring, p) => [cad(p, ring), mesh(p, ring), pt(p, ring),
  lasso(...p, ring.map(([x, y]) => ({ x, y })))];
for (const [ring, point, expected] of [[box, [1, 1], true], [box, [5, 1], false],
  [concave, [2, 1.5], false], [concave.toReversed(), [2, 0.5], true],
  [bow, [2, 0.25], true], [bow, [0.25, 1], false]]) {
  assert.deepEqual(classify(ring, point), Array(4).fill(expected));
}
console.log('Boundary observations on [0,4] x [0,2]: CAD, Mesh section, Problemtypes, Mesh lasso');
for (const p of [[0, 1], [4, 1], [2, 0], [2, 2], [4, 2]]) console.log(p, classify(box, p));
assert.deepEqual(classify(box, [4, 1]), [false, false, false, true]);

// Candidate first-release oracle. Strings preserve exceptional values in JSON.
const encode = x => Object.is(x, -0) ? '-0' : String(x);
const vectors = [];
function record(op, ...args) {
  vectors.push({ op, args: args.map(encode), result: encode(Math[op](...args)) });
}
for (const x of [-Infinity, -1.5, -0.5, -0.25, -0, 0, 0.49999999999999994, 0.5, 2 ** 52 + 1, Infinity, NaN]) record('round', x);
for (const op of ['min', 'max']) {
  for (const pair of [[0, -0], [-0, 0], [NaN, 1], [1, NaN], [Infinity, -Infinity], [-2, 4]]) record(op, ...pair);
}
for (const triple of [[0, -0, 0], [3, 4, 12], [1e300, 1e300, 0], [1e-300, 0, 0],
  [NaN, Infinity, 0], [NaN, 1, 2], [1, 1e-8, 1e-8], [1, 1.1e-8, 1.1e-8]]) record('hypot', ...triple);
const golden = new URL('./numeric-vectors.json', import.meta.url);
assert.deepEqual(vectors, JSON.parse(readFileSync(golden, 'utf8')));
console.log(vectors.length, 'numeric vectors verified with', process.version, 'V8', process.versions.v8);
for (const x of [0.49999999999999994, -0.5, 2 ** 52 + 1]) {
  console.log('round', x, 'JS', encode(Math.round(x)), 'add-half then floor', encode(Math.floor(x + 0.5)));
}
for (const [x, y, z] of [[1, 1.1e-8, 1.1e-8], [1e300, 1e300, 0], [1e-300, 0, 0]]) {
  console.log('norm', [x, y, z], 'JS', Math.hypot(x, y, z), 'direct', Math.sqrt(x*x + y*y + z*z));
}
