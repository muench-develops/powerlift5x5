import type { Lift, Logged } from './api'

export type Point = { date: string; kg: number }

/** Working weight per lift over time, oldest first; lifts never logged are left out. */
export function series(history: Logged[]): Partial<Record<Lift, Point[]>> {
  const out: Partial<Record<Lift, Point[]>> = {}
  for (const w of [...history].sort((a, b) => a.id - b.id)) {
    for (const l of w.lifts) (out[l.lift] ??= []).push({ date: w.logged_at, kg: l.weight_kg })
  }
  return out
}
