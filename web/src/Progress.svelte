<script lang="ts">
  import { kg, liftNames, localDate, type Lift, type Logged } from './api'
  import { series } from './progress'

  let { history }: { history: Logged[] } = $props()

  const W = 300
  const H = 120
  const PAD = { l: 8, r: 56, t: 12, b: 12 }

  const charts = $derived(
    (Object.entries(series(history)) as [Lift, { date: string; kg: number }[]][]).map(([lift, points]) => {
      const ys = points.map((p) => p.kg)
      const lo = Math.min(...ys)
      const hi = Math.max(...ys)
      const x = (i: number) =>
        points.length === 1 ? (W - PAD.r) / 2 : PAD.l + (i / (points.length - 1)) * (W - PAD.l - PAD.r)
      const y = (v: number) => (hi === lo ? H / 2 : PAD.t + (1 - (v - lo) / (hi - lo)) * (H - PAD.t - PAD.b))
      return { lift, points, lo, hi, x, y, line: points.map((p, i) => `${x(i)},${y(p.kg)}`).join(' ') }
    }),
  )
</script>

<h1>Fortschritt</h1>
{#if charts.length === 0}
  <p class="muted-text">Noch keine Daten. Logge ein Workout, dann erscheint hier dein Verlauf.</p>
{/if}
{#each charts as c (c.lift)}
  {@const last = c.points[c.points.length - 1]}
  <section class="card chart">
    <div class="row">
      <h2>{liftNames[c.lift]}</h2>
      <span class="muted-text">{kg(c.points[0].kg)} → <strong>{kg(last.kg)}</strong></span>
    </div>
    <svg
      viewBox="0 0 {W} {H}"
      role="img"
      aria-label="{liftNames[c.lift]}: von {kg(c.points[0].kg)} auf {kg(last.kg)} in {c.points.length} Workouts"
    >
      <line class="grid" x1={PAD.l} x2={W - PAD.r} y1={c.y(c.hi)} y2={c.y(c.hi)} />
      <line class="grid" x1={PAD.l} x2={W - PAD.r} y1={c.y(c.lo)} y2={c.y(c.lo)} />
      <polyline points={c.line} />
      {#each c.points as p, i (i)}
        <g class="pt">
          <circle class="hit" cx={c.x(i)} cy={c.y(p.kg)} r="10" />
          <circle cx={c.x(i)} cy={c.y(p.kg)} r="4" />
          <title>{localDate(p.date)}: {kg(p.kg)}</title>
        </g>
      {/each}
      <text x={W - PAD.r + 8} y={c.y(last.kg) + 4}>{kg(last.kg)}</text>
    </svg>
    <details>
      <summary>Tabelle</summary>
      <table>
        <tbody>
          {#each c.points as p, i (i)}
            <tr><td>{localDate(p.date)}</td><td>{kg(p.kg)}</td></tr>
          {/each}
        </tbody>
      </table>
    </details>
  </section>
{/each}

<style>
  svg {
    width: 100%;
    height: auto;
    overflow: visible;
  }
  .grid {
    stroke: var(--line);
    stroke-width: 1;
  }
  polyline {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .pt circle {
    fill: var(--accent);
    stroke: var(--card);
    stroke-width: 2;
  }
  .pt circle.hit {
    fill: transparent;
    stroke: none;
  }
  .pt:hover circle:not(.hit) {
    r: 6;
  }
  text {
    font-size: 12px;
    fill: var(--text);
  }
  details {
    color: var(--muted);
    padding-bottom: 0.5rem;
  }
  table {
    width: 100%;
    color: var(--text);
  }
  td:last-child {
    text-align: right;
  }
</style>
