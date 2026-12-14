import { expect, test } from 'vitest'
import type { Logged } from './api'
import { series } from './progress'

test('series groups weights per lift, oldest first, whatever the input order', () => {
  const history: Logged[] = [
    { id: 2, logged_at: 'd2', day: 'B', lifts: [{ lift: 'squat', weight_kg: 22.5, reps: [5] }] },
    {
      id: 1,
      logged_at: 'd1',
      day: 'A',
      lifts: [
        { lift: 'squat', weight_kg: 20, reps: [5] },
        { lift: 'bench', weight_kg: 20, reps: [5] },
      ],
    },
  ]
  expect(series(history)).toEqual({
    squat: [
      { date: 'd1', kg: 20 },
      { date: 'd2', kg: 22.5 },
    ],
    bench: [{ date: 'd1', kg: 20 }],
  })
})
