<script lang="ts">
  import { kg, liftNames, localDate, type Logged } from './api'

  let { history, onundo }: { history: Logged[]; onundo: () => void } = $props()
</script>

<h1>Verlauf</h1>
{#if history.length === 0}
  <p class="muted-text">Noch keine Workouts.</p>
{/if}
{#each history as w, i (w.id)}
  <div class="title small">
    <span>{localDate(w.logged_at)}</span>
    <span class="badge">{w.day}</span>
  </div>
  <ul class="card">
    {#each w.lifts as l (l.lift)}
      <li><span>{liftNames[l.lift]}</span><span>{kg(l.weight_kg)} · {l.reps.join('/')}</span></li>
    {/each}
  </ul>
  {#if i === 0}<button class="link" onclick={onundo}>Letztes Workout löschen</button>{/if}
{/each}
