<script lang="ts">
  import { liftNames, longDate, type Plan } from './api'
  import { setsLabel } from './format'

  let { plans, dates, onstart }: { plans: Plan[]; dates: Date[]; onstart: () => void } = $props()
  const [next, ...later] = $derived(plans)
</script>

{#if next}
  <section class="hero">
    <div class="title">
      <div>
        <h1>Nächstes Workout</h1>
        {#if dates[0]}<span class="muted-text">{longDate(dates[0])}</span>{/if}
      </div>
      <span class="badge">{next.day}</span>
    </div>
    {#if next.break_deload_pct > 0}
      <p class="notice" role="status">Lange Pause: heute {next.break_deload_pct} % leichter, danach geht es normal weiter.</p>
    {/if}
    <ul class="card">
      {#each next.lifts as l (l.lift)}
        <li><span>{liftNames[l.lift]}</span><span class="sets-label">{setsLabel(l.sets)}</span></li>
      {/each}
    </ul>
    <button class="primary" onclick={onstart}>Workout starten</button>
  </section>

  {#if later.length}
    <h2>Anstehende Workouts</h2>
    {#each later as p, i (i)}
      <div class="title small">
        <span>{dates[i + 1] ? longDate(dates[i + 1]) : `Workout ${p.day}`}</span><span class="badge">{p.day}</span>
      </div>
      <ul class="card muted">
        {#each p.lifts as l (l.lift)}
          <li><span>{liftNames[l.lift]}</span><span class="sets-label">{setsLabel(l.sets)}</span></li>
        {/each}
      </ul>
    {/each}
  {/if}
{/if}
