import test from 'node:test'
import assert from 'node:assert/strict'
import { diffDigits } from './rollingDigits.js'

test('diffDigits rolls only changed digits and tracks carry direction', () => {
    const inc = diffDigits(128, 129)
    assert.deepEqual(inc.map(d => d.changed), [false, false, true])
    assert.equal(inc[2].prev, '8')
    assert.equal(inc[2].next, '9')
    assert.equal(inc[2].dir, 1)

    const carry = diffDigits(99, 100)
    assert.equal(carry.length, 3)
    assert.deepEqual(carry.map(d => d.next), ['1', '0', '0'])
    assert.equal(carry[0].prev, '')
    assert.equal(carry[0].changed, true)
    assert.equal(carry[0].dir, 1)

    const dec = diffDigits(10, 9)
    assert.equal(dec[0].dir, -1)
    assert.equal(dec[1].next, '9')
})
