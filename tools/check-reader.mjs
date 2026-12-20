// 用 Node 自带的 WebAssembly 核对离线读本，不下载依赖。
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const html = readFileSync(new URL('../dist/劳动法.html', import.meta.url), 'utf8');
const section = id => html.split(`id="${id}">`)[1].split('</script>')[0];
const book = JSON.parse(section('data'));
const trails = JSON.parse(section('lines'));
const module = new WebAssembly.Module(Buffer.from(section('wasm'),'base64'));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const { memory, read_page } = new WebAssembly.Instance(module).exports;
const decode = new TextDecoder('utf-8', { fatal: true });
assert.equal(book.length, 107);
assert.equal(trails.length, 8);
let runs = 0;
for (const [i, page] of book.entries()) {
  assert.equal(page.number, i+1);
  assert.equal(page.output.length, page.choices.length || 1);
  assert.ok(page.code.startsWith('pub fn '+page.name+'('));
  for (const [j, expected] of page.output.entries()) {
    const value = read_page(page.number,j);
    const text = decode.decode(new Uint8Array(memory.buffer, Number(value&0xffffffffn), Number(value>>32n)));
    assert.equal(text,expected,`${page.label} ${page.name} (${j})`);
    runs++;
  }
}
assert.equal(runs,168);
for (const pair of [[0,0],[108,0],[38,2]]) assert.equal(read_page(...pair),0n);
console.log(`已核对 ${book.length} 条、${runs} 份 WebAssembly 输出。`);
