import test from 'node:test';
import assert from 'node:assert/strict';
import { catalog, product } from './catalog.js';

test('SKU lookup respects the active department', () => {
  assert.equal(catalog('#000005',1,10000).at(0),4);
  assert.equal(catalog('5',2,10000).length,0);
  assert.equal(catalog('0',0,10000).length,0);
  assert.equal(catalog('missing',0,10000).length,0);
});

test('filtered results keep unique IDs across batches', () => {
  const rows = catalog('Apple',0,20000);
  assert.equal(rows.at(9999),99990);
  assert.equal(rows.at(10000),100004);
  assert.equal(product(rows.at(10000))[0],'Pink Lady apple');
});
