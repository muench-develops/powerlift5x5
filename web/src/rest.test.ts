import { expect, test } from 'vitest'
import { clock, restSeconds } from './rest'

test('rest is longer after a missed set and shorter after a lighter ramp set', () => {
  expect(restSeconds({ reps: 5, target: 5, lighterThanTop: false })).toBe(180)
  expect(restSeconds({ reps: 5, target: 5, lighterThanTop: true })).toBe(90)
  expect(restSeconds({ reps: 3, target: 5, lighterThanTop: true })).toBe(300)
})

test('clock formats minutes and seconds', () => {
  expect(clock(0)).toBe('0:00')
  expect(clock(83)).toBe('1:23')
  expect(clock(300)).toBe('5:00')
})
