import { expect, test } from 'vitest'
import { trainingDates } from './dates'

const ymd = (ds: Date[]) => ds.map((d) => `${d.getMonth() + 1}-${d.getDate()}`)
const tue = new Date(2026, 11, 15) // Tuesday, 15 Dec 2026

test('next dates fall on training weekdays, starting today', () => {
  expect(ymd(trainingDates([2, 4, 6], tue, 3, false))).toEqual(['12-15', '12-17', '12-19'])
})

test('skips today when today is already logged, and wraps into the next week', () => {
  expect(ymd(trainingDates([2], tue, 2, true))).toEqual(['12-22', '12-29'])
})

test('no training days gives no dates instead of looping forever', () => {
  expect(trainingDates([], tue, 3, false)).toEqual([])
})
