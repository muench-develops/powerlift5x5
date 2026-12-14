<script lang="ts">
  import { api, type Logged, type Plan } from './api'
  import History from './History.svelte'
  import Home from './Home.svelte'
  import Progress from './Progress.svelte'
  import Workout from './Workout.svelte'

  type Tab = 'home' | 'history' | 'progress'
  const tabs: { id: Tab; label: string; icon: string }[] = [
    { id: 'home', label: 'Home', icon: 'M3 11l9-8 9 8v10h-6v-6H9v6H3z' },
    { id: 'history', label: 'Verlauf', icon: 'M4 5h16v16H4zM4 9h16M8 3v4M16 3v4' },
    { id: 'progress', label: 'Fortschritt', icon: 'M3 3v18h18M7 15l4-4 3 3 6-6' },
  ]

  let tab = $state<Tab>('home')
  let active = $state<Plan | null>(null)
  let plans = $state<Plan[]>([])
  let history = $state<Logged[]>([])
  let error = $state('')

  async function load() {
    try {
      const [upcoming, logged] = await Promise.all([api<Plan[]>('/api/upcoming'), api<Logged[]>('/api/workouts')])
      plans = upcoming
      history = logged.reverse()
      error = ''
    } catch (e) {
      error = `Laden fehlgeschlagen: ${e}`
    }
  }

  async function undoLast() {
    if (!confirm('Letztes Workout wirklich löschen?')) return
    try {
      await api('/api/workouts/last', { method: 'DELETE' })
      await load()
    } catch (e) {
      error = `Löschen fehlgeschlagen: ${e}`
    }
  }

  function finished(saved: boolean) {
    active = null
    if (saved) load()
  }

  load()
</script>

<header>
  <small>Programm</small>
  <strong>5×5</strong>
</header>

<main>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if active}
    <Workout plan={active} ondone={finished} />
  {:else if tab === 'home'}
    <Home {plans} onstart={() => (active = plans[0])} />
  {:else if tab === 'history'}
    <History {history} onundo={undoLast} />
  {:else}
    <Progress {history} />
  {/if}
</main>

{#if !active}
  <nav>
    {#each tabs as t (t.id)}
      <button
        class:current={tab === t.id}
        aria-current={tab === t.id ? 'page' : undefined}
        onclick={() => (tab = t.id)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={t.icon} /></svg>
        {t.label}
      </button>
    {/each}
  </nav>
{/if}
