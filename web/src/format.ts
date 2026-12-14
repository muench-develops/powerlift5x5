import type { PlannedSet } from './api'

const num = (n: number) => n.toLocaleString('de-DE')

/** Compact set summary: consecutive sets with the same reps form one group, e.g. "4×5 20–35 kg · 1×3 42,5 kg". */
export function setsLabel(sets: PlannedSet[]): string {
  const groups: PlannedSet[][] = []
  for (const set of sets) {
    const last = groups[groups.length - 1]
    if (last && last[0].reps === set.reps) last.push(set)
    else groups.push([set])
  }
  return groups
    .map((g) => {
      const lo = g[0].weight_kg
      const hi = g[g.length - 1].weight_kg
      return `${g.length}×${g[0].reps} ${lo === hi ? num(lo) : `${num(lo)}–${num(hi)}`} kg`
    })
    .join(' · ')
}
