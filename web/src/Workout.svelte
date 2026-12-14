<script lang="ts">
  import { api, liftNames, type Plan } from './api'
  import { setsLabel } from './format'
  import { tapSet, type SetReps } from './reps'
  import { clock, restSeconds } from './rest'

  let { plan, ondone }: { plan: Plan; ondone: (saved: boolean) => void } = $props()

  // The view is mounted once per workout, so the plan's initial value is the one we want.
  // svelte-ignore state_referenced_locally
  let done = $state<SetReps[][]>(plan.lifts.map((l) => Array(l.sets.length).fill(null)))
  let saving = $state(false)
  let error = $state('')

  // Rest timer counts from a timestamp, so it stays right while the phone screen is off.
  let rest = $state<{ start: number; seconds: number } | null>(null)
  let now = $state(Date.now())
  let buzzed = false
  const elapsed = $derived(rest ? Math.max(0, (now - rest.start) / 1000) : 0)
  $effect(() => {
    if (!rest) return
    const id = setInterval(() => (now = Date.now()), 500)
    return () => clearInterval(id)
  })
  $effect(() => {
    if (rest && elapsed >= rest.seconds && !buzzed) {
      buzzed = true
      navigator.vibrate?.([200, 100, 200])
    }
  })

  function tap(li: number, i: number) {
    const sets = plan.lifts[li].sets
    const target = sets[i]
    const reps = tapSet(done[li][i], target.reps)
    done[li][i] = reps
    if (reps === null) {
      rest = null
      return
    }
    const top = Math.max(...sets.map((s) => s.weight_kg))
    now = Date.now()
    buzzed = false
    rest = { start: now, seconds: restSeconds({ reps, target: target.reps, lighterThanTop: target.weight_kg < top }) }
  }

  // Lifts without a tapped set were skipped, not failed: leave them out so they don't trigger a deload.
  // Sets keep their position (reps are checked per set); an untapped set before a tapped one counts as 0.
  const logged = $derived(
    plan.lifts
      .map((l, i) => {
        const last = done[i].findLastIndex((r) => r !== null)
        return { lift: l.lift, weight_kg: l.weight_kg, reps: done[i].slice(0, last + 1).map((r) => r ?? 0) }
      })
      .filter((l) => l.reps.length > 0),
  )

  async function finish() {
    saving = true
    try {
      await api('/api/workouts', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ day: plan.day, program: plan.program, lifts: logged }),
      })
      ondone(true)
    } catch (e) {
      error = `Speichern fehlgeschlagen: ${e}`
    } finally {
      saving = false
    }
  }
</script>

<div class="title">
  <h1>Workout {plan.day}</h1>
  <button class="link" onclick={() => ondone(false)}>Abbrechen</button>
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}

{#each plan.lifts as l, li (l.lift)}
  <section class="card">
    <div class="row">
      <h2>{liftNames[l.lift]}</h2>
      <span class="muted-text">{setsLabel(l.sets)}</span>
    </div>
    <div class="sets">
      {#each done[li] as reps, i (i)}
        {@const target = l.sets[i]}
        <div class="set-col">
          <button
            class="set"
            class:hit={reps === target.reps}
            class:miss={reps !== null && reps < target.reps}
            aria-label="{liftNames[l.lift]} Satz {i + 1}, {target.reps} × {target.weight_kg} kg: {reps ?? 'offen'}"
            onclick={() => tap(li, i)}>{reps ?? ''}</button
          >
          <small>{target.reps}×{target.weight_kg.toLocaleString('de-DE')}</small>
        </div>
      {/each}
    </div>
  </section>
{/each}

<button class="primary" disabled={saving || logged.length === 0} onclick={finish}>Workout beenden</button>

{#if rest}
  <div class="rest" class:over={elapsed >= rest.seconds} role="timer">
    <span>Pause</span>
    <strong>{clock(elapsed)}</strong>
    <span>/ {clock(rest.seconds)}</span>
    <button aria-label="Timer schließen" onclick={() => (rest = null)}>✕</button>
  </div>
{/if}

<style>
  .rest {
    position: fixed;
    bottom: 0.75rem;
    left: 50%;
    transform: translateX(-50%);
    width: min(30rem, calc(100% - 1.5rem));
    box-sizing: border-box;
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
    padding: 0.9rem 1.25rem;
    border-radius: 999px;
    background: #111;
    color: #fff;
  }
  .rest strong {
    font-size: 1.4rem;
    font-variant-numeric: tabular-nums;
  }
  .rest.over {
    background: var(--accent);
  }
  .rest button {
    margin-left: auto;
    border: 0;
    background: none;
    color: inherit;
    font-size: 1.1rem;
    padding: 0.25rem 0.5rem;
  }
</style>
