<script lang="ts">
  import { api, liftNames, type Plan } from './api'
  import { setsLabel } from './format'
  import { tapSet, type SetReps } from './reps'

  let { plan, ondone }: { plan: Plan; ondone: (saved: boolean) => void } = $props()

  // The view is mounted once per workout, so the plan's initial value is the one we want.
  // svelte-ignore state_referenced_locally
  let done = $state<SetReps[][]>(plan.lifts.map((l) => Array(l.sets.length).fill(null)))
  let saving = $state(false)
  let error = $state('')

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
            onclick={() => (done[li][i] = tapSet(reps, target.reps))}>{reps ?? ''}</button
          >
          <small>{target.reps}×{target.weight_kg.toLocaleString('de-DE')}</small>
        </div>
      {/each}
    </div>
  </section>
{/each}

<button class="primary" disabled={saving || logged.length === 0} onclick={finish}>Workout beenden</button>
