import test from 'node:test'
import assert from 'node:assert/strict'
import { schedule, localDay } from './schedule.js'

test('today follows local dates, with a one-day preview and three-day review', () => {
    const today = localDay(new Date(2026, 11, 28, 0, 1))
    const entries = [29,24,25,26,27,28].map(n => [n,[{ scheduled_date: '2026-12-' + n, is_done: n === 26, carry_reviewed: n === 27 }]])
    const plan = schedule(entries, today)
    assert.equal(plan.current.group, 28)
    assert.equal(plan.tomorrow.group, 29)
    assert.deepEqual(plan.pending, entries[2][1])
    const gap = schedule(entries.slice(0, 1), '2026-12-27')
    assert.equal(gap.current, undefined)
    assert.equal(gap.next.group, 29)
    assert.equal(gap.tomorrow, null)
    assert.equal(schedule([['General', [{}]]],today), null)
})
