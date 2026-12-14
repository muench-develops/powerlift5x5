<script lang="ts">
  import { kg, liftNames, type Plan } from './api'

  let { plans, onstart }: { plans: Plan[]; onstart: () => void } = $props()
  const [next, ...later] = $derived(plans)
</script>

{#if next}
  <section class="hero">
    <div class="title">
      <h1>Nächstes Workout</h1>
      <span class="badge">{next.day}</span>
    </div>
    <ul class="card">
      {#each next.lifts as l (l.lift)}
        <li><span>{liftNames[l.lift]}</span><span>{l.sets}×{l.reps} {kg(l.weight_kg)}</span></li>
      {/each}
    </ul>
    <button class="primary" onclick={onstart}>Workout starten</button>
  </section>

  {#if later.length}
    <h2>Danach</h2>
    {#each later as p, i (i)}
      <div class="title small"><span>Workout {p.day}</span><span class="badge">{p.day}</span></div>
      <ul class="card muted">
        {#each p.lifts as l (l.lift)}
          <li><span>{liftNames[l.lift]}</span><span>{l.sets}×{l.reps} {kg(l.weight_kg)}</span></li>
        {/each}
      </ul>
    {/each}
  {/if}
{/if}
