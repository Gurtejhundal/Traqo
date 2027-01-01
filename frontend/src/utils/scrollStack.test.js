import test from 'node:test'
import assert from 'node:assert/strict'
import { stackCardStyle, computeStackTarget } from './scrollStack.js'

test('stackCardStyle collapses progressively at 0 and expands cleanly at 1', () => {
    const c0 = stackCardStyle(0, 0, 6)
    const c1 = stackCardStyle(1, 0, 6)
    const c2 = stackCardStyle(2, 0, 6)
    const c5 = stackCardStyle(5, 0, 6)

    assert.equal(c0.y, 0)
    assert.equal(c0.scale, 1)
    assert.ok(c1.y < 0 && c1.scale < c0.scale && c1.opacity < c0.opacity)
    assert.ok(c2.y < c1.y && c2.scale < c1.scale && c2.opacity < c1.opacity)
    assert.equal(c5.opacity, 0)
    assert.ok(c0.zIndex > c1.zIndex && c1.zIndex > c2.zIndex)

    for (let i = 0; i < 6; i++) {
        const expanded = stackCardStyle(i, 1, 6)
        assert.equal(expanded.y, 0)
        assert.equal(expanded.scale, 1)
        assert.equal(expanded.opacity, 1)
    }

    assert.equal(computeStackTarget(-20, 0, 240), 0)
    assert.equal(computeStackTarget(120, 0, 240), 0.5)
    assert.equal(computeStackTarget(400, 0, 240), 1)
})
