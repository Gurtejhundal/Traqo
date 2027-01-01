import test from 'node:test'
import assert from 'node:assert/strict'
import { createPillState, stepPill, nearestItemIndex } from './magneticPill.js'

test('dual-edge pill elongates in travel direction and settles cleanly', () => {
    const start = createPillState(0, 80)
    const target = { ...start, targetLeft: 100, targetRight: 180 }

    // After a couple frames moving right, right (leading) edge travels further than left (trailing).
    let state = target
    for (let i = 0; i < 4; i++) state = stepPill(state, 0.016).next
    assert.ok(state.right - state.left > 80, 'expected rightward elongation')

    // Reverse mid-flight and confirm momentum stays smooth & settles to the new target.
    state = { ...state, targetLeft: 0, targetRight: 80 }
    let settled = false
    for (let i = 0; i < 180; i++) {
        const res = stepPill(state, 0.016)
        state = res.next
        if (res.settled) { settled = true; break }
    }
    assert.equal(settled, true)
    assert.equal(state.left, 0)
    assert.equal(state.right, 80)

    assert.equal(nearestItemIndex(15, [40, 140, 240]), 0)
    assert.equal(nearestItemIndex(155, [40, 140, 240]), 1)
    assert.equal(nearestItemIndex(999, [40, 140, 240]), 2)
})
