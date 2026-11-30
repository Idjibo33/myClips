import test from 'node:test';
import assert from 'node:assert/strict';
import {capturePlan, MAX_CAPTURE_BYTES, fitsCaptureBudget} from '../extension/capture-policy.js';

test('prefers supported image over alternate plain text', () => {
    assert.deepEqual(capturePlan(['text/plain', 'image/png']), {source: 'image/png', mime: 'image/png'});
});
test('accepts XWayland UTF8_STRING and UTF-8 plain text', () => {
    assert.deepEqual(capturePlan(['UTF8_STRING']), {source: 'UTF8_STRING', mime: 'text/plain'});
    assert.deepEqual(capturePlan(['text/plain;charset=utf-8']), {source: 'text/plain;charset=utf-8', mime: 'text/plain'});
});
test('does not read marked secrets or unsupported formats', () => {
    assert.equal(capturePlan(['text/plain', 'x-kde-passwordManagerHint']), null);
    assert.equal(capturePlan(['text/html']), null);
});
test('bounds individual and queued capture data', () => {
    assert.equal(fitsCaptureBudget(1, MAX_CAPTURE_BYTES - 1), true);
    assert.equal(fitsCaptureBudget(2, MAX_CAPTURE_BYTES - 1), false);
    assert.equal(fitsCaptureBudget(MAX_CAPTURE_BYTES + 1, 0), false);
    assert.equal(fitsCaptureBudget(-1, 0), false);
});
test('never stores a truncated read when an earlier queued capture completes', () => {
    assert.equal(fitsCaptureBudget(51, 0, 50), false);
    assert.equal(fitsCaptureBudget(50, 0, 50), true);
});
