<script lang="ts">
  import { onMount } from 'svelte';
  import Stage from './components/Stage.svelte';
  import HelpDialog from './components/HelpDialog.svelte';
  import InfoDialog from './components/InfoDialog.svelte';
  import { api, isTauri, onDrop, onProgress, type Done, type Plan, type Preview, type Settings, type VideoInfo } from './lib/api';
  import { errText, fmtNum, fmtSize, fmtTime, setLang, setTheme, store, stored, t, ui } from './lib/i18n.svelte';

  type Status = 'wait' | 'run' | 'done' | 'cancel' | 'error';
  interface Entry {
    id: number; info: VideoInfo; start: number; end: number; focus: number; thumb: string;
    plan: Plan | null; planError: string; preview: Preview | null; previewKey: string;
    status: Status; progress: number; since: number; left: number; done: Done | null; error: string;
  }
  const DEFAULTS: Settings = { resolution: 1080, format: 'same', quality: 'balanced', maxMb: null, codec: 'h264', hardware: false, crop: 'none', mute: false, stripMeta: true, outDir: null };
  function saved(): Settings {
    try { return { ...DEFAULTS, ...JSON.parse(stored('settings') ?? '{}'), crop: 'none', maxMb: null }; } catch { return { ...DEFAULTS }; }
  }

  let s = $state<Settings>(saved());
  let limitOn = $state(false);
  let limit = $state(100);
  let list = $state<Entry[]>([]);
  let current = $state<number | null>(null);
  let running = $state(false);
  let stopAll = false;
  let reading = $state(0);
  let over = $state(false);
  let notice = $state('');
  let hw = $state<string[] | null>(null);
  let dialog = $state<null | 'help' | 'info'>(null);
  let next = 1;

  const cur = $derived(list.find((e) => e.id === current) ?? null);
  const waiting = $derived(list.filter((e) => e.status !== 'done' && !e.planError));
  const done = $derived(list.filter((e) => e.done));
  const hwOk = $derived(!!hw?.some((e) => e.startsWith(s.codec === 'h265' ? 'hevc' : 'h264')));

  $effect(() => { s.maxMb = limitOn && limit > 0 ? limit : null; });
  $effect(() => { store('settings', JSON.stringify(s)); });

  const itemOf = (e: Entry) => ({ path: e.info.path, start: e.start, end: e.end, focus: e.focus });
  const keyOf = (e: Entry) => JSON.stringify([s.resolution, s.format, s.quality, s.maxMb, s.codec, s.hardware, s.crop, s.mute, e.start, e.end, e.focus]);

  // expected size and resolution of every video follow the settings
  let round = 0;
  $effect(() => {
    const set = $state.snapshot(s) as Settings;
    const jobs = list.map((e) => ({ e, info: $state.snapshot(e.info) as VideoInfo, item: itemOf(e) }));
    const mine = ++round;
    for (const { e, info, item } of jobs) {
      api.plan(info, item, set).then(
        (p) => { if (mine === round) { e.plan = p; e.planError = ''; } },
        (x) => { if (mine === round) { e.plan = null; e.planError = errText(x); } },
      );
    }
  });

  async function add(paths: string[]) {
    notice = '';
    for (const path of paths) {
      if (list.some((e) => e.info.path === path && e.status !== 'done')) continue;
      reading++;
      try {
        const info = await api.probe(path);
        const e: Entry = { id: next++, info, start: 0, end: 0, focus: 0.5, thumb: '', plan: null, planError: '', preview: null, previewKey: '', status: 'wait', progress: 0, since: 0, left: -1, done: null, error: '' };
        list.push(e);
        current ??= e.id;
        const live = list[list.length - 1];
        api.frame(path, Math.min(1, info.duration / 2), 90).then((x) => (live.thumb = x)).catch(() => {});
      } catch (x) {
        notice = `${path.split(/[\\/]/).pop()}: ${errText(x)}`;
      }
      reading--;
    }
  }
  const choose = async () => add(await api.pick(t('btn.add')));

  function remove(e: Entry) {
    const i = list.findIndex((x) => x.id === e.id);
    list.splice(i, 1);
    if (current === e.id) current = list[Math.min(i, list.length - 1)]?.id ?? null;
  }

  async function start() {
    running = true; stopAll = false; notice = '';
    await api.stopPreview();
    const set = $state.snapshot(s) as Settings;
    for (const id of waiting.map((e) => e.id)) {
      const e = list.find((x) => x.id === id);
      if (!e) continue;
      e.status = 'run'; e.progress = 0; e.left = -1; e.since = performance.now(); e.error = '';
      try {
        e.done = await api.convert(e.id, itemOf(e), set);
        e.status = 'done'; e.progress = 1;
      } catch (x) {
        const c = String(x).startsWith('E_CANCELLED');
        e.status = c ? 'cancel' : 'error';
        e.error = c ? '' : errText(x);
      }
      if (stopAll) break;
    }
    running = false;
  }
  function cancel() { stopAll = true; api.cancel(); }

  function meta(e: Entry) {
    const v = e.info;
    return `${v.width}×${v.height} · ${fmtNum(v.fps, 0)} fps · ${fmtTime(v.duration)} · ${fmtSize(v.size)}`;
  }
  const percent = (e: Entry) => Math.round((1 - e.done!.size / e.info.size) * 100);

  onMount(() => {
    onProgress((id, p) => {
      const e = list.find((x) => x.id === id);
      if (!e || e.status !== 'run') return;
      e.progress = p;
      const sec = (performance.now() - e.since) / 1000;
      if (p > 0.02 && sec > 2) e.left = (sec / p) * (1 - p);
    });
    onDrop((on) => (over = on && !running), (p) => { if (!running) add(p); });
    api.startupFiles().then(add).catch(() => {});
    api.hardware().then((h) => (hw = h)).catch(() => (hw = []));
    api.smokeDone(true, navigator.userAgent).catch(() => {});
  });
</script>

{#snippet seg(items: [string | number, string][], value: string | number, set: (v: any) => void, label: string)}
  <div class="seg" role="radiogroup" aria-label={label}>
    {#each items as [v, name]}
      <button role="radio" aria-checked={v === value} class:on={v === value} disabled={running} onclick={() => set(v)}>{name}</button>
    {/each}
  </div>
{/snippet}

<div class="app">
  <header class="top">
    <img class="logo" src="/logo-256.png" alt="" />
    <div class="brand"><h1>Slaxx<span>VideoCompressor</span></h1><p>{t('app.tagline')}</p></div>
    <span class="grow"></span>
    {#if !isTauri}<span class="demo">{t('demo')}</span>{/if}
    <div class="lang" role="group" aria-label="Sprache / Language">
      <button class:on={ui.lang === 'de'} onclick={() => setLang('de')}>DE</button>
      <button class:on={ui.lang === 'en'} onclick={() => setLang('en')}>EN</button>
    </div>
    <button class="btn small" title={t(ui.theme === 'dark' ? 'theme.toLight' : 'theme.toDark')} aria-label={t(ui.theme === 'dark' ? 'theme.toLight' : 'theme.toDark')}
      onclick={() => setTheme(ui.theme === 'dark' ? 'light' : 'dark')}>
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round">
        {#if ui.theme === 'dark'}<circle cx="8" cy="8" r="3" /><path d="M8 1v1.6M8 13.4V15M1 8h1.6M13.4 8H15M3 3l1.2 1.2M11.8 11.8 13 13M13 3l-1.2 1.2M4.2 11.8 3 13" />
        {:else}<path d="M13.5 9.8A6 6 0 0 1 6.2 2.5a6 6 0 1 0 7.3 7.3Z" stroke-linejoin="round" />{/if}
      </svg>
    </button>
    <button class="btn small" onclick={() => (dialog = 'help')}>{t('btn.help')}</button>
    <button class="btn small" onclick={() => (dialog = 'info')}>{t('btn.info')}</button>
  </header>

  <main>
    <aside class="side">
      <div class="scroll">
        <section>
          <h2>{t('sec.size')}</h2>
          <div class="three">{@render seg([0, 2160, 1440, 1080, 720, 480].map((r) => [r, t(`res.${r}`)]), s.resolution, (v) => (s.resolution = v), t('sec.size'))}</div>
          <p class="note">{t('res.hint')}</p>
        </section>
        <section>
          <h2>{t('sec.quality')}</h2>
          <div class="three" class:off={limitOn}>{@render seg([['best', t('q.best')], ['balanced', t('q.balanced')], ['small', t('q.small')]], limitOn ? '' : s.quality, (v) => { s.quality = v; limitOn = false; }, t('sec.quality'))}</div>
          <label class="chk limit"><input type="checkbox" bind:checked={limitOn} disabled={running} /> {t('q.limit')}
            <input class="num" type="number" min="1" max="100000" bind:value={limit} disabled={running} onfocus={() => (limitOn = true)} aria-label="{t('q.limit')} MB" /> MB</label>
          <p class="note">{t(limitOn ? 'q.limit.d' : `q.${s.quality}.d`)}</p>
        </section>
        <section>
          <h2>{t('sec.format')}</h2>
          <select bind:value={s.format} disabled={running} aria-label={t('sec.format')}>
            <option value="same">{t('f.same')}</option>
            {#each ['mp4', 'mov', 'mkv', 'webm', 'avi'] as f}<option value={f}>{f === 'webm' ? 'WebM' : f.toUpperCase()}</option>{/each}
          </select>
          <p class="note">{t(`f.note.${s.format}`)}</p>
        </section>
        <section>
          <h2>{t('sec.crop')}</h2>
          <div class="three">{@render seg([['none', t('c.none')], ['16:9', '16:9'], ['9:16', '9:16'], ['1:1', '1:1'], ['4:5', '4:5'], ['4:3', '4:3']], s.crop, (v) => (s.crop = v), t('sec.crop'))}</div>
          {#if s.crop !== 'none'}<p class="note">{t('c.note')}</p>{/if}
        </section>
        <section class="more">
          <h2>{t('sec.more')}</h2>
          <label class="line">{t('o.codec')}
            <select bind:value={s.codec} disabled={running || s.format === 'webm' || s.format === 'avi'}><option value="h264">{t('o.h264')}</option><option value="h265">{t('o.h265')}</option></select></label>
          {#if hwOk}
            <label class="chk"><input type="checkbox" bind:checked={s.hardware} disabled={running} /> {t('o.hw')}</label>
            {#if s.hardware && (limitOn || s.format === 'webm')}<p class="note in">{t('o.hw.limit')}</p>{/if}
          {:else}<p class="note">{t(hw === null ? 'o.hw.wait' : 'o.hw.none')}</p>{/if}
          <label class="chk"><input type="checkbox" bind:checked={s.mute} disabled={running} /> {t('o.mute')}</label>
          <label class="chk"><input type="checkbox" bind:checked={s.stripMeta} disabled={running} /> {t('o.meta')}</label>
          <div class="dir">
            <span>{t('o.dir')}</span>
            <b title={s.outDir ?? ''}>{s.outDir ? s.outDir.split(/[\\/]/).filter(Boolean).pop() : t('o.dir.same')}</b>
            {#if s.outDir}<button class="x" disabled={running} title={t('o.dir.reset')} aria-label={t('o.dir.reset')} onclick={() => (s.outDir = null)}>✕</button>{/if}
            <button class="btn small" disabled={running} onclick={async () => { const d = await api.pickDir(t('o.dir.pick')); if (d) s.outDir = d; }}>{t('o.dir.pick')}</button>
          </div>
        </section>
      </div>
      <div class="go">
        {#if running}<button class="btn danger big" onclick={cancel}>{t('btn.stop')}</button>
        {:else}<button class="btn primary big" disabled={!waiting.length || (limitOn && !(limit > 0))} onclick={start}>{waiting.length > 1 ? t('btn.startN', { n: waiting.length }) : t('btn.start')}</button>{/if}
      </div>
    </aside>

    <section class="work">
      {#if cur}
        {#key cur.id}
          <Stage info={cur.info} bind:start={cur.start} bind:end={cur.end} bind:focus={cur.focus} settings={s} locked={running}
            preview={cur.preview} stale={cur.previewKey !== keyOf(cur)}
            onpreview={(p) => { cur.preview = p; cur.previewKey = keyOf(cur); }} />
        {/key}
        <div class="queue">
          <div class="qhead">
            <h2>{t('q.title')}</h2>
            {#if done.length}<span class="total">{t('q.sum', { a: fmtSize(done.reduce((n, e) => n + e.info.size, 0)), b: fmtSize(done.reduce((n, e) => n + e.done!.size, 0)) })}</span>{/if}
            <span class="grow"></span>
            {#if reading}<span class="total">{t('x.reading')}</span>{/if}
            <button class="btn small" disabled={running} onclick={choose}>{t('btn.add')}</button>
            <button class="btn small" disabled={running} onclick={() => { list = []; current = null; }}>{t('btn.clear')}</button>
          </div>
          <ul>
            {#each list as e (e.id)}
              <li class:sel={e.id === current}>
                <button class="pick" onclick={() => (current = e.id)} aria-label={e.info.name}></button>
                <span class="thumb">{#if e.thumb}<img src={e.thumb} alt="" />{/if}</span>
                <span class="who"><b>{e.info.name}</b><small>{meta(e)}{e.info.hdr ? ` · ${t('q.hdr')}` : ''}</small></span>
                <span class="to">
                  {#if e.done}
                    <b>{e.done.width}×{e.done.height} · {fmtSize(e.done.size)}</b>
                    <small class={percent(e) > 0 ? 'ok' : 'warn'}>{percent(e) > 0 ? t('q.saved', { p: percent(e) }) : t('q.bigger')}</small>
                  {:else if e.planError}<small class="bad">{e.planError}</small>
                  {:else if e.plan}
                    <b>{e.plan.width}×{e.plan.height} · {e.plan.container.toUpperCase()}</b>
                    {#if e.plan.tight}<small class="warn">{t('q.tight')}</small>
                    {:else}<small>{e.preview && e.previewKey === keyOf(e) ? t('q.measured', { s: fmtSize(e.preview.estimate) }) : t('q.approx', { s: fmtSize(e.plan.estimate) })}</small>{/if}
                  {/if}
                </span>
                <span class="state">
                  {#if e.status === 'run'}
                    <span class="pbar" role="progressbar" aria-valuenow={Math.round(e.progress * 100)} aria-valuemin={0} aria-valuemax={100}><i style="width:{e.progress * 100}%"></i></span>
                    <small>{Math.floor(e.progress * 100)} %{e.left >= 0 ? ` · ${t('q.left', { t: fmtTime(e.left) })}` : ''}</small>
                  {:else}<small class={e.status === 'done' ? 'ok' : e.status === 'error' ? 'bad' : ''} title={e.error}>{e.error || t(`st.${e.status}`)}</small>{/if}
                </span>
                <span class="act">
                  {#if e.done}<button class="btn small" onclick={() => api.reveal(e.done!.output)}>{t('btn.show')}</button>
                    <button class="btn small" disabled={running} onclick={() => { e.done = null; e.status = 'wait'; }}>{t('btn.again')}</button>{/if}
                  <button class="x" disabled={running} title={t('btn.remove')} aria-label="{t('btn.remove')}: {e.info.name}" onclick={() => remove(e)}>✕</button>
                </span>
              </li>
            {/each}
          </ul>
        </div>
      {:else}
        <button class="drop" class:over onclick={choose}>
          <svg width="92" height="92" viewBox="0 0 92 92" fill="none" stroke="currentColor" stroke-width="3" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
            <path d="M12 12h68v12H12zM20 24v46M72 24v46M8 70h76v11H8zM40 12v18h12V12M30 30h32v9H30z" /><ellipse cx="46" cy="55" rx="19" ry="14" /><circle cx="46" cy="55" r="3" />
            <circle cx="37" cy="51" r="2.6" /><circle cx="55" cy="51" r="2.6" /><circle cx="40" cy="61" r="2.6" /><circle cx="52" cy="61" r="2.6" />
          </svg>
          <b>{reading ? t('x.reading') : t('drop.title')}</b><span>{t('drop.sub')}</span><small>{t('drop.kinds')}</small>
        </button>
      {/if}
      {#if notice}<p class="notice" role="alert">{notice} <button class="x" aria-label={t('close')} onclick={() => (notice = '')}>✕</button></p>{/if}
      {#if over && cur}<div class="veil">{t('drop.title')}</div>{/if}
    </section>
  </main>
</div>

{#if dialog === 'help'}<HelpDialog onclose={() => (dialog = null)} />{/if}
{#if dialog === 'info'}<InfoDialog onclose={() => (dialog = null)} />{/if}

<style>
  .app { height: 100%; display: flex; flex-direction: column; }
  .grow { flex: 1; }
  .top { display: flex; align-items: center; gap: 10px; padding: 11px 20px; border-bottom: 1px solid var(--line); background: var(--top); }
  .logo { width: 46px; height: 46px; }
  .brand h1 { margin: 0; font-size: 21px; font-weight: 900; font-style: italic; letter-spacing: -.5px; }
  .brand h1 span { color: var(--accent2); }
  .brand p { margin: 0; font-size: 12.5px; color: var(--text3); }
  .demo { font-size: 12px; color: var(--warn); border: 1px dashed var(--warn); padding: 3px 8px; border-radius: 6px; }
  .lang { display: flex; border: 1px solid var(--line2); border-radius: 9px; overflow: hidden; }
  .lang button { background: none; border: 0; color: var(--text2); padding: 6px 10px; cursor: pointer; font-weight: 700; font-size: 12px; }
  .lang button.on { background: var(--accent); color: #fff; }
  .top .btn { min-height: 31px; }

  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 330px 1fr; }
  .side { border-right: 1px solid var(--line); display: flex; flex-direction: column; background: var(--side); min-height: 0; }
  .scroll { flex: 1; overflow: auto; padding: 16px 18px; display: flex; flex-direction: column; gap: 17px; }
  h2 { margin: 0 0 7px; font-size: 13.5px; font-weight: 700; color: var(--text); }
  .three :global(.seg) { display: grid; grid-template-columns: repeat(3, 1fr); background: var(--input); border: 1px solid var(--line2); border-radius: 10px; padding: 3px; gap: 3px; }
  .seg button { border: 0; background: none; color: var(--text2); padding: 7px 0; border-radius: 7px; cursor: pointer; font-weight: 600; font-size: 13px; }
  .seg button:hover:not(:disabled, .on) { background: var(--hover); color: var(--text); }
  .seg button.on { background: var(--accent); color: #fff; }
  .seg button:disabled { cursor: default; } .seg button:disabled:not(.on), .off { opacity: .6; }
  .note { margin: 6px 0 0; font-size: 12.5px; color: var(--text3); }
  .note.in { margin: -4px 0 0 24px; }
  select { appearance: none; -webkit-appearance: none; padding-right: 30px !important; cursor: pointer;
    background: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='8' fill='none' stroke='%237f96bd' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m1.5 1.5 4.5 4.5 4.5-4.5'/%3E%3C/svg%3E") right 11px center no-repeat var(--input) !important; }
  select:disabled { opacity: .55; cursor: default; }
  select, .num { background: var(--input); border: 1px solid var(--line2); border-radius: 8px; padding: 7px 9px; width: 100%; }
  .num { width: 84px; padding: 4px 8px; text-align: right; user-select: text; -webkit-user-select: text; }
  .chk { display: flex; gap: 9px; align-items: center; font-size: 13.5px; cursor: pointer; }
  .chk input[type=checkbox] { accent-color: var(--accent); margin: 0; width: 15px; height: 15px; flex: none; }
  .limit { margin-top: 9px; }
  .more { display: flex; flex-direction: column; gap: 9px; } .more h2, .more > .note { margin: 0; }
  .line { display: flex; align-items: center; gap: 10px; font-size: 13.5px; }
  .dir { display: flex; align-items: center; gap: 7px; font-size: 13.5px; flex-wrap: wrap; }
  .dir b { flex: 1; min-width: 60px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .go { padding: 14px 18px; border-top: 1px solid var(--line); }
  .big { width: 100%; padding: 12px; font-size: 15px; }

  .work { position: relative; min-width: 0; min-height: 0; display: flex; flex-direction: column; padding: 16px 20px; gap: 14px; }
  .drop { flex: 1; border: 2px dashed var(--line2); border-radius: 16px; background: var(--hover); color: var(--text2); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; cursor: pointer; }
  .drop svg { color: var(--accent2); margin-bottom: 14px; }
  .drop b { font-size: 21px; color: var(--text); } .drop small { margin-top: 12px; color: var(--text3); font-size: 12.5px; }
  .drop:hover, .drop.over { border-color: var(--accent); background: var(--accent-glow); }
  .veil { position: absolute; inset: 10px; border: 2px dashed var(--accent); border-radius: 14px; background: rgba(6, 18, 42, .8); color: #fff; display: grid; place-items: center; font-size: 21px; font-weight: 700; z-index: 5; pointer-events: none; }
  .notice { position: absolute; bottom: 14px; left: 50%; transform: translateX(-50%); margin: 0; background: var(--panel); border: 1px solid var(--warn); border-radius: 10px; padding: 9px 14px; box-shadow: var(--shadow); z-index: 6; }

  .queue { flex: none; display: flex; flex-direction: column; min-height: 0; max-height: 40%; }
  .qhead { display: flex; align-items: center; gap: 10px; margin-bottom: 8px; } .qhead h2 { margin: 0; }
  .total { font-size: 13px; color: var(--text2); }
  ul { list-style: none; margin: 0; padding: 2px; overflow: auto; display: flex; flex-direction: column; gap: 6px; }
  li { position: relative; display: grid; grid-template-columns: 64px minmax(120px, 1.5fr) minmax(130px, 1fr) minmax(100px, .8fr) 176px; align-items: center; gap: 12px; padding: 7px 10px; border: 1px solid var(--line); border-radius: 10px; background: var(--panel); flex: none; }
  li:hover { background: var(--panel2); } li.sel { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .pick { position: absolute; inset: 0; background: none; border: 0; cursor: pointer; border-radius: 10px; }
  .thumb { width: 64px; height: 38px; border-radius: 5px; background: var(--stage); overflow: hidden; display: grid; place-items: center; }
  .thumb img { max-width: 64px; max-height: 38px; }
  .who, .to, .state { display: flex; flex-direction: column; min-width: 0; font-variant-numeric: tabular-nums; }
  li b { font-size: 13.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li small { font-size: 12.5px; color: var(--text2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li small.ok { color: var(--ok); font-weight: 600; } li small.warn { color: var(--warn); } li small.bad { color: var(--danger); }
  .pbar { height: 7px; border-radius: 9px; background: var(--input); border: 1px solid var(--line2); overflow: hidden; margin-bottom: 3px; }
  .pbar i { display: block; height: 100%; background: linear-gradient(90deg, var(--accent), var(--ok)); }
  .act { position: relative; display: flex; align-items: center; justify-content: flex-end; gap: 6px; pointer-events: none; } .act > * { pointer-events: auto; }
  .x { background: none; border: 0; color: var(--text2); cursor: pointer; padding: 4px 8px; border-radius: 6px; }
  .x:hover:not(:disabled) { background: var(--hover); color: var(--text); } .x:disabled { opacity: .4; cursor: default; }
</style>
