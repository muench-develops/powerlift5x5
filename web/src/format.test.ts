import { expect, test } from 'vitest'
import { setsLabel } from './format'

const s = (weight_kg: number, reps: number) => ({ weight_kg, reps })

test('straight sets read as sets x reps weight', () => {
  expect(setsLabel([s(20, 5), s(20, 5), s(20, 5)])).toBe('3×5 20 kg')
})

test('ramps show the weight range, other rep targets follow as their own group', () => {
  expect(setsLabel([s(20, 5), s(25, 5), s(30, 5), s(35, 5), s(42.5, 3), s(30, 8)])).toBe(
    '4×5 20–35 kg · 1×3 42,5 kg · 1×8 30 kg',
  )
})
