import test from 'node:test'
import assert from 'node:assert/strict'
import { schedule, localDay, weekGroups } from './schedule.js'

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

test('weekGroups groups Week / Day titles and preserves ungrouped items', () => {
    const grouped = weekGroups([
        { group: '1', title: 'Week 5 / Day 29 · 2027-01-01', date: '2027-01-01', tasks: [{ is_done: true }, { is_done: false }] },
        { group: '2', title: 'Week 5 / Day 30 · 2027-01-02', date: '2027-01-02', tasks: [{ is_done: false }] },
        { group: '3', title: 'Week 6 / Day 36 · 2027-01-08', date: '2027-01-08', tasks: [] },
        { group: '4', title: 'Day 99 bonus', date: '2027-01-09', tasks: [{ is_done: true }] },
    ])
    assert.equal(grouped.length, 3)
    assert.equal(grouped[0].title, 'Week 5')
    assert.deepEqual(grouped[0].days.map(d => d.label), ['Day 29 · 2027-01-01', 'Day 30 · 2027-01-02'])
    assert.equal(grouped[0].doneCount, 1)
    assert.equal(grouped[0].taskCount, 3)
    assert.equal(grouped[2].title, '')
    assert.equal(grouped[2].days[0].label, 'Day 99 bonus')
})
