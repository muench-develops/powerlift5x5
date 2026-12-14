<script lang="ts">
  import { tapSet, type SetReps } from './reps'

  type Lift = 'squat' | 'bench' | 'row' | 'ohp' | 'deadlift'
  type Day = 'A' | 'B'
  type Planned = { lift: Lift; weight_kg: number; sets: number; reps: number }
  type Logged = { id: number; logged_at: string; day: Day; lifts: { lift: Lift; weight_kg: number; reps: number[] }[] }

  const names: Record<Lift, string> = {
    squat: 'Squat',
    bench: 'Bench Press',
    row: 'Barbell Row',
    ohp: 'Overhead Press',
    deadlift: 'Deadlift',
  }

  let day = $state<Day>('A')
  let plan = $state<(Planned & { done: SetReps[] })[]>([])
  let history = $state<Logged[]>([])
  let error = $state('')
  let saving = $state(false)

  // SQLite datetime('now') is UTC without a zone marker.
  const localDate = (utc: string) => new Date(`${utc.replace(' ', 'T')}Z`).toLocaleDateString()

  async function api<T>(path: string, init?: RequestInit): Promise<T> {
    const res = await fetch(path, init)
    if (!res.ok) throw new Error(`${res.status} ${res.statusText}`)
    const text = await res.text()
    return text ? JSON.parse(text) : (undefined as T)
  }

  async function load() {
    try {
      const next = await api<{ day: Day; lifts: Planned[] }>('/api/next')
      day = next.day
      plan = next.lifts.map((l) => ({ ...l, done: Array(l.sets).fill(null) }))
      history = (await api<Logged[]>('/api/workouts')).reverse()
      error = ''
    } catch (e) {
      error = `Could not load: ${e}`
    }
  }

  // Lifts without a tapped set were skipped, not failed: leave them out so they don't trigger a deload.
  const logged = $derived(
    plan
      .map((l) => ({ lift: l.lift, weight_kg: l.weight_kg, reps: l.done.filter((r): r is number => r !== null) }))
      .filter((l) => l.reps.length > 0),
  )

  async function finish() {
    saving = true
    try {
      await api('/api/workouts', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ day, lifts: logged }),
      })
      await load()
    } catch (e) {
      error = `Could not save: ${e}`
    } finally {
      saving = false
    }
  }

  async function undoLast() {
    if (!confirm('Delete the latest workout?')) return
    try {
      await api('/api/workouts/last', { method: 'DELETE' })
      await load()
    } catch (e) {
      error = `Could not undo: ${e}`
    }
  }

  load()
</script>

<main>
  <h1>Workout {day}</h1>
  {#if error}<p class="error" role="alert">{error}</p>{/if}

  {#each plan as l (l.lift)}
    <section class="card">
      <header>
        <h2>{names[l.lift]}</h2>
        <span>{l.sets}×{l.reps} · <strong>{l.weight_kg} kg</strong></span>
      </header>
      <div class="sets">
        {#each l.done as reps, i (i)}
          <button
            class="set"
            class:hit={reps === l.reps}
            class:miss={reps !== null && reps < l.reps}
            aria-label="{names[l.lift]} set {i + 1}: {reps ?? 'not done'}"
            onclick={() => (l.done[i] = tapSet(reps, l.reps))}
          >{reps ?? ''}</button>
        {/each}
      </div>
    </section>
  {/each}

  <button class="finish" disabled={saving || logged.length === 0} onclick={finish}>Finish workout</button>

  {#if history.length}
    <h2>History</h2>
    <ul class="history">
      {#each history as w, i (w.id)}
        <li>
          <strong>{localDate(w.logged_at)} · {w.day}</strong>
          {w.lifts.map((l) => `${names[l.lift]} ${l.weight_kg}kg ${l.reps.join('/')}`).join(', ')}
          {#if i === 0}<button class="undo" onclick={undoLast}>Undo</button>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    font-family: system-ui, sans-serif;
    background: #111827;
    color: #f9fafb;
  }
  main {
    max-width: 32rem;
    margin: 0 auto;
    padding: 1rem;
  }
  h1 {
    font-size: 1.5rem;
  }
  h2 {
    font-size: 1.1rem;
    margin: 0;
  }
  .card {
    background: #1f2937;
    border-radius: 0.75rem;
    padding: 1rem;
    margin-bottom: 1rem;
  }
  .card header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 0.75rem;
  }
  .sets {
    display: flex;
    gap: 0.5rem;
  }
  .set {
    width: 3rem;
    height: 3rem;
    border-radius: 50%;
    border: 2px solid #6b7280;
    background: transparent;
    color: inherit;
    font-size: 1.2rem;
    font-weight: bold;
  }
  .set.hit {
    background: #dc2626;
    border-color: #dc2626;
  }
  .set.miss {
    border-color: #f59e0b;
    color: #f59e0b;
  }
  .finish {
    width: 100%;
    padding: 1rem;
    border: 0;
    border-radius: 0.75rem;
    background: #dc2626;
    color: #fff;
    font-size: 1.1rem;
    font-weight: bold;
  }
  .finish:disabled {
    opacity: 0.5;
  }
  .error {
    color: #fca5a5;
  }
  .history {
    list-style: none;
    padding: 0;
    color: #d1d5db;
  }
  .undo {
    margin-left: 0.5rem;
    padding: 0.5rem 0.75rem;
    border: 1px solid #6b7280;
    border-radius: 0.5rem;
    background: transparent;
    color: inherit;
  }
  .history li {
    padding: 0.5rem 0;
    border-bottom: 1px solid #374151;
  }
</style>
