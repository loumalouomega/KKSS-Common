import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const dist = new URL('../doc/.vitepress/dist/', import.meta.url);

it.each([
  ['index', 'Shared geometry and numerical tools'],
  ['getting-started', 'Run the Vitest suite'],
  ['compatibility', 'Boundary selection'],
  ['releasing', 'Publishing to npm'],
  ['port-study', 'First shared Rust and Wasm kernels'],
])('renders %s with the project base path', (page, heading) => {
  const html = readFileSync(new URL(page + '.html', dist), 'utf8');
  expect(html).toContain(heading);
  expect(html).toContain('/KKSS-Common/logo.png');
  expect(html).not.toContain('<!--@include:');
});

it('ships the same logo as the repository README', () => {
  const logo = readFileSync(new URL('logo.png', dist));
  expect(logo.equals(readFileSync(new URL('../doc/public/logo.png', import.meta.url)))).toBe(true);
});
