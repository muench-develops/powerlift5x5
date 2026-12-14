import { expect, test } from 'vitest'
import { tapSet, type SetReps } from './reps'

test('tapping cycles from not done through every rep count back to not done', () => {
  const seen: SetReps[] = []
  let reps: SetReps = null
  for (let i = 0; i < 7; i++) {
    reps = tapSet(reps, 5)
    seen.push(reps)
  }
  expect(seen).toEqual([5, 4, 3, 2, 1, 0, null])
})
