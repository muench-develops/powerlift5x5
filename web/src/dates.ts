/**
 * The next `count` training dates on the given weekdays (0 = Sunday), starting today,
 * or tomorrow when today's workout is already logged.
 */
export function trainingDates(days: number[], today: Date, count: number, doneToday: boolean): Date[] {
  const out: Date[] = []
  const d = new Date(today.getFullYear(), today.getMonth(), today.getDate() + (doneToday ? 1 : 0))
  // Bounded: with at least one valid weekday a match comes within 7 days per date.
  for (let guard = 0; out.length < count && guard < count * 7; guard++) {
    if (days.includes(d.getDay())) out.push(new Date(d))
    d.setDate(d.getDate() + 1)
  }
  return out
}
