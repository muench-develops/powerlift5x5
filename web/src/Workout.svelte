<script lang="ts">
  import { api, kg, liftNames, type Plan } from './api'
  import { tapSet, type SetReps } from './reps'

  let { plan, ondone }: { plan: Plan; ondone: (saved: boolean) => void } = $props()

  // The view is mounted once per workout, so the plan's initial value is the one we want.
  // svelte-ignore state_referenced_locally
  let done = $state<SetReps[][]>(plan.lifts.map((l) => Array(l.sets).fill(null)))
  let saving = $state(false)
  let error = $state('')

  // Lifts without a tapped set were skipped, not failed: leave them out so they don't trigger a deload.
  const logged = $derived(
    plan.lifts
      .map((l, i) => ({ lift: l.lift, weight_kg: l.weight_kg, reps: done[i].filter((r): r is number => r !== null) }))
      .filter((l) => l.reps.length > 0),
  )

  async function finish() {
    saving = true
    try {
      await api('/api/workouts', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ day: plan.day, lifts: logged }),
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
      <span>{l.sets}×{l.reps} <strong>{kg(l.weight_kg)}</strong></span>
    </div>
    <div class="sets">
      {#each done[li] as reps, i (i)}
        <button
          class="set"
          class:hit={reps === l.reps}
          class:miss={reps !== null && reps < l.reps}
          aria-label="{liftNames[l.lift]} Satz {i + 1}: {reps ?? 'offen'}"
          onclick={() => (done[li][i] = tapSet(reps, l.reps))}>{reps ?? ''}</button
        >
      {/each}
    </div>
  </section>
{/each}

<button class="primary" disabled={saving || logged.length === 0} onclick={finish}>Workout beenden</button>
