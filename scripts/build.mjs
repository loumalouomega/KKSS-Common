import { execFileSync } from 'node:child_process';
import { copyFileSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';

const cargo = (...args) => execFileSync('cargo', args, { encoding: 'utf8' });
const metadata = JSON.parse(cargo('metadata', '--locked', '--no-deps', '--format-version', '1'));
const pkg = JSON.parse(readFileSync('npm/package.json', 'utf8'));
if (pkg.version !== metadata.packages[0].version) throw Error('Rust and npm versions differ');
const target = 'wasm32-unknown-unknown';
// The library target is an rlib for the Rust consumers; only this build makes it a Wasm module.
cargo('rustc', '--locked', '--release', '--target', target, '--features', 'wasm-api', '--crate-type', 'cdylib');
copyFileSync(join(metadata.target_directory, target, 'release/kkss_common.wasm'), 'npm/common.wasm');
copyFileSync('LICENSE', 'npm/LICENSE');
// The TypeScript modules the viewers share. They need no Wasm.
rmSync('npm/lib', { recursive: true, force: true });
execFileSync(process.execPath, ['node_modules/typescript/bin/tsc', '-p', '.'], { stdio: 'inherit' });
