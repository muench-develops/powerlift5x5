<script lang="ts">
  import { api, parseUtc, programNames, type Logged, type Plan, type Settings } from './api'
  import { trainingDates } from './dates'
  import History from './History.svelte'
  import Home from './Home.svelte'
  import Progress from './Progress.svelte'
  import SettingsView from './SettingsView.svelte'
  import Workout from './Workout.svelte'

  type Tab = 'home' | 'history' | 'progress' | 'settings'
  const tabs: { id: Tab; label: string; icon: string }[] = [
    { id: 'home', label: 'Home', icon: 'M3 11l9-8 9 8v10h-6v-6H9v6H3z' },
    { id: 'history', label: 'Verlauf', icon: 'M4 5h16v16H4zM4 9h16M8 3v4M16 3v4' },
    { id: 'progress', label: 'Fortschritt', icon: 'M3 3v18h18M7 15l4-4 3 3 6-6' },
    { id: 'settings', label: 'Einstellungen', icon: 'M4 6h16M4 12h16M4 18h16M9 4v4M15 10v4M7 16v4' },
  ]

  let tab = $state<Tab>('home')
  let active = $state<Plan | null>(null)
  let plans = $state<Plan[]>([])
  let history = $state<Logged[]>([])
  let settings = $state<Settings | null>(null)

  const dates = $derived.by(() => {
    if (!settings) return []
    const today = new Date()
    const doneToday = history.length > 0 && parseUtc(history[0].logged_at).toDateString() === today.toDateString()
    return trainingDates(settings.days, today, plans.length, doneToday)
  })
  let error = $state('')

  async function load() {
    try {
      const [upcoming, logged, saved] = await Promise.all([
        api<Plan[]>('/api/upcoming'),
        api<Logged[]>('/api/workouts'),
        api<Settings>('/api/settings'),
      ])
      plans = upcoming
      history = logged.reverse()
      settings = saved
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
  <strong>{settings ? programNames[settings.program] : '5×5'}</strong>
</header>

<main>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if active}
    <Workout plan={active} ondone={finished} />
  {:else if tab === 'home'}
    <Home {plans} {dates} onstart={() => (active = plans[0])} />
  {:else if tab === 'history'}
    <History {history} onundo={undoLast} />
  {:else if tab === 'progress'}
    <Progress {history} />
  {:else if settings}
    <SettingsView {settings} onsaved={load} />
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
