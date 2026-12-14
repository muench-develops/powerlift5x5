export type Lift = 'squat' | 'bench' | 'row' | 'ohp' | 'deadlift' | 'incline'
export type Day = 'A' | 'B' | 'C'
export type Program = 'five_by_five' | 'madcow'
export type PlannedSet = { weight_kg: number; reps: number }
export type PlannedLift = { lift: Lift; weight_kg: number; sets: PlannedSet[] }
export type Plan = { day: Day; program: Program; break_deload_pct: number; lifts: PlannedLift[] }
export type LoggedLift = { lift: Lift; weight_kg: number; reps: number[] }
export type Logged = { id: number; logged_at: string; day: Day; lifts: LoggedLift[] }
export type LiftSettings = { start_kg: number; increment_kg: number }
export type Settings = { program: Program; lifts: Record<Lift, LiftSettings>; days: number[] }

export const programNames: Record<Program, string> = {
  five_by_five: '5×5 (A/B)',
  madcow: 'Madcow 5×5 (A/B/C)',
}

export const liftNames: Record<Lift, string> = {
  squat: 'Kniebeuge',
  bench: 'Bankdrücken',
  row: 'Langhantelrudern',
  ohp: 'Schulterdrücken',
  deadlift: 'Kreuzheben',
  incline: 'Schrägbankdrücken',
}

export const kg = (n: number) => `${n.toLocaleString('de-DE')} kg`

// SQLite datetime('now') is UTC without a zone marker.
export const parseUtc = (utc: string) => new Date(`${utc.replace(' ', 'T')}Z`)

export const longDate = (d: Date) => d.toLocaleDateString('de-DE', { weekday: 'long', day: 'numeric', month: 'long' })
export const localDate = (utc: string) =>
  parseUtc(utc).toLocaleDateString('de-DE', { weekday: 'short', day: 'numeric', month: 'long' })

export async function api<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, init)
  if (!res.ok) throw new Error(`${res.status} ${res.statusText}`)
  const text = await res.text()
  return text ? JSON.parse(text) : (undefined as T)
}
