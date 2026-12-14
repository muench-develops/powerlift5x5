/** Rest before the next set: 3 min normally, 1.5 min after a lighter ramp set, 5 min after missed reps. */
export function restSeconds(set: { reps: number; target: number; lighterThanTop: boolean }): number {
  if (set.reps < set.target) return 300
  return set.lighterThanTop ? 90 : 180
}

export const clock = (seconds: number) =>
  `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, '0')}`
