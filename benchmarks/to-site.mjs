import { readFile, writeFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { cpus, totalmem } from 'node:os';
import { parseArgs } from 'node:util';

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    out: { type: 'string' },
    label: { type: 'string', default: 'Local Intel GPU workstation' },
    note: { type: 'string' },
    repo: { type: 'string', default: 'https://github.com/tritao/basic-ui-framework-diff' },
    'haxeon-version': { type: 'string' },
  },
});

const input = positionals[0] ?? 'benchmarks/results/results.json';
const run = JSON.parse(await readFile(input, 'utf8'));

const sorted = arr => [...arr].sort((a, b) => a - b);
function median(arr) {
  const ordered = sorted(arr);
  if (!ordered.length) return null;
  const mid = Math.floor(ordered.length / 2);
  return ordered.length % 2 ? ordered[mid] : (ordered[mid - 1] + ordered[mid]) / 2;
}
function idleRate(windows) {
  const win = windows?.at(-1);
  return win?.valid && !win.vanishedPids.length ? win.cpuMs * 60000 / win.elapsedMs : null;
}
const round1 = v => (v == null || !Number.isFinite(v) ? null : Math.round(v * 10) / 10);

const weights = { longGaps: 4, scrollCpu: 3, readyMs: 2, visible: 1 };
const computed = run.results.map(r => {
  const scroll = (r.scroll ?? []).filter(t => t.moved && !t.vanishedPids.length);
  const gaps = sorted(scroll.flatMap(t => t.gaps));
  return {
    id: r.id,
    label: r.label,
    url: r.url,
    renderer: r.renderer,
    error: r.error ?? null,
    readyMs: round1(r.readyMs),
    transferBytes: r.transfer?.transferBytes ?? null,
    decodedBytes: r.transfer?.decodedBytes ?? null,
    wasmTransferBytes: r.transfer?.byKind?.wasm ?? 0,
    jsTransferBytes: r.transfer?.byKind?.js ?? 0,
    fontTransferBytes: r.transfer?.byKind?.font ?? 0,
    requests: r.transfer?.requests ?? null,
    visibleIdleMsPerMin: round1(idleRate(r.visibleIdle)),
    hiddenIdleMsPerMin: round1(idleRate(r.hiddenIdle)),
    scrollCpuMs: round1(median(scroll.map(t => t.cpuMs))),
    rafGapP95Ms: gaps.length ? round1(gaps[Math.ceil(gaps.length * 0.95) - 1]) : null,
    longGapsPct: gaps.length ? round1((100 * gaps.filter(g => g > 25).length) / gaps.length) : null,
    verifiedBursts: scroll.length,
    totalBursts: run.workload.trials,
    accessibility: r.accessibility
      ? {
          controls: r.accessibility.controls,
          namedControls: r.accessibility.namedControls,
          namedPct: r.accessibility.controls
            ? round1((100 * r.accessibility.namedControls) / r.accessibility.controls)
            : null,
          searchExposed: Boolean(r.accessibility.searchExposed),
        }
      : null,
    _scoreKeys: {
      longGaps: gaps.length ? (100 * gaps.filter(g => g > 25).length) / gaps.length : null,
      scrollCpu: median(scroll.map(t => t.cpuMs)),
      readyMs: r.readyMs ?? null,
      visible: idleRate(r.visibleIdle),
    },
  };
});

for (const renderer of new Set(computed.map(r => r.renderer))) {
  const group = computed.filter(r => r.renderer === renderer);
  const eligible = group.filter(
    r => !r.error && r.verifiedBursts === r.totalBursts &&
      Object.values(r._scoreKeys).every(v => v != null && Number.isFinite(v)),
  );
  for (const r of eligible) {
    r.score = round1(
      (Object.entries(weights).reduce((sum, [key, weight]) => {
        const ahead = eligible.filter(o => o._scoreKeys[key] < r._scoreKeys[key]).length;
        return sum + weight * (ahead + 1);
      }, 0) / 10) * 10,
    ) / 10;
  }
  for (const r of group) {
    r.rank = r.score == null ? null : eligible.filter(o => o.score < r.score).length + 1;
    delete r._scoreKeys;
  }
}

let gitRev = null;
try {
  gitRev = execFileSync('git', ['rev-parse', '--short', 'HEAD'], { encoding: 'utf8' }).trim();
} catch {}

const firstGpu = run.results.find(r => r.gpu)?.gpu?.renderer ?? null;
const firstBrowser = run.results.find(r => r.browser)?.browser?.product ?? null;

const siteData = {
  label: values.label,
  note: values.note ?? null,
  repo: values.repo,
  revision: gitRev,
  haxeonVersion: values['haxeon-version'] ?? null,
  date: run.startedAt.slice(0, 10),
  startedAt: run.startedAt,
  gpuMode: run.gpuMode,
  browser: firstBrowser,
  gpuRenderer: firstGpu,
  machine: {
    cpu: run.machine?.cpu ?? cpus()[0]?.model ?? null,
    cores: cpus().length,
    mem_gib: round1(totalmem() / (1024 ** 3)),
    kernel: run.machine?.release ?? null,
  },
  viewport: run.viewport,
  workload: run.workload,
  rows: computed,
};

const json = JSON.stringify(siteData, null, 2) + '\n';
if (values.out) {
  await writeFile(values.out, json);
  console.log(`Wrote ${values.out} (${computed.length} demos)`);
} else {
  process.stdout.write(json);
}
