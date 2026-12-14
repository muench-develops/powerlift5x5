/** Reps logged for one set; null means the set was not attempted yet. */
export type SetReps = number | null

/** Tapping a set cycles: not done -> target -> target-1 -> ... -> 0 -> not done. */
export function tapSet(current: SetReps, target: number): SetReps {
  if (current === null) return target
  return current === 0 ? null : current - 1
}
