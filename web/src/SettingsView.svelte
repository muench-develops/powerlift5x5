<script lang="ts">
  import { api, liftNames, type Lift, type Settings } from './api'

  let { settings, onsaved }: { settings: Settings; onsaved: () => void } = $props()

  // Edit a copy; the parent's value changes only after a successful save.
  // svelte-ignore state_referenced_locally
  let draft = $state<Settings>(structuredClone($state.snapshot(settings)))
  let status = $state('')

  const weekdays = ['So', 'Mo', 'Di', 'Mi', 'Do', 'Fr', 'Sa']
  const order = [1, 2, 3, 4, 5, 6, 0]

  function toggleDay(d: number) {
    draft.days = draft.days.includes(d) ? draft.days.filter((x) => x !== d) : [...draft.days, d].sort()
  }

  async function save() {
    try {
      await api('/api/settings', {
        method: 'PUT',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(draft),
      })
      status = 'Gespeichert'
      onsaved()
    } catch (e) {
      status = `Speichern fehlgeschlagen: ${e}`
    }
  }
</script>

<h1>Einstellungen</h1>

<h2 class="section">Trainingstage</h2>
<div class="days" role="group" aria-label="Trainingstage">
  {#each order as d (d)}
    <button class="day" class:on={draft.days.includes(d)} aria-pressed={draft.days.includes(d)} onclick={() => toggleDay(d)}
      >{weekdays[d]}</button
    >
  {/each}
</div>

<h2 class="section">Übungen</h2>
<p class="muted-text">Das Startgewicht gilt, bis die Übung zum ersten Mal geloggt ist.</p>
<ul class="card">
  {#each Object.keys(draft.lifts) as Lift[] as lift (lift)}
    <li class="lift">
      <span>{liftNames[lift]}</span>
      <label>Start <input type="number" inputmode="decimal" min="0" max="500" step="2.5" bind:value={draft.lifts[lift].start_kg} /> kg</label>
      <label>+ <input type="number" inputmode="decimal" min="0" max="50" step="0.5" bind:value={draft.lifts[lift].increment_kg} /> kg</label>
    </li>
  {/each}
</ul>

<button class="primary" disabled={draft.days.length === 0} onclick={save}>Speichern</button>
{#if status}<p class="muted-text" role="status">{status}</p>{/if}

<style>
  .section {
    margin: 1.25rem 0 0.5rem;
  }
  .days {
    display: flex;
    gap: 0.35rem;
  }
  .day {
    flex: 1;
    padding: 0.7rem 0;
    border: 1px solid var(--line);
    border-radius: 0.75rem;
    background: var(--card);
    color: var(--text);
    font-size: 0.95rem;
  }
  .day.on {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .card li.lift {
    flex-wrap: wrap;
    align-items: center;
  }
  .lift span {
    flex-basis: 100%;
    font-weight: 600;
  }
  .lift label {
    color: var(--muted);
  }
  input {
    width: 4.5rem;
    padding: 0.5rem;
    font-size: 1rem;
    border: 1px solid var(--line);
    border-radius: 0.5rem;
  }
</style>
