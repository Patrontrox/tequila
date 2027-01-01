import test from 'node:test'
import assert from 'node:assert/strict'
import { isFullPathsOn } from '../src/full-paths.js'

test('all active full path tracing profiles conflict with VIPT', () => {
  for (const value of ['low', 'normal', 'high', 'max', 'on']) {
    assert.equal(isFullPathsOn(value), true, value)
  }
  for (const value of ['off', 'default', undefined, '', 'unknown']) {
    assert.equal(isFullPathsOn(value), false, String(value))
  }
})
