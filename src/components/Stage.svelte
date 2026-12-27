<script lang="ts">
  import { api, type Item, type Preview, type Settings, type VideoInfo } from '../lib/api';
  import { errText, fmtTime, t } from '../lib/i18n.svelte';

  interface Props {
    info: VideoInfo; start: number; end: number; focus: number; settings: Settings; locked: boolean;
    preview: Preview | null; stale: boolean;
    onpreview: (p: Preview) => void;
  }
  let { info, start = $bindable(), end = $bindable(), focus = $bindable(), settings, locked, preview, stale, onpreview }: Props = $props();

  let tab = $state<'edit' | 'compare'>('edit');
  let pos = $state(Math.min(1, info.duration / 2));
  let img = $state('');
  let error = $state('');
  let busy = $state(false);
  let split = $state(50);
  let boxW = $state(0), boxH = $state(0);
  let bar = $state<HTMLElement>();

  const stop = $derived(end > 0 ? end : info.duration);
  const pc = (s: number) => (s / info.duration) * 100;
  const trimmed = $derived(start > 0 || end > 0);

  // latest-wins: while one picture is being read, only the newest wish is kept
  let reading = false, wish: number | null = null;
  async function load(at: number) {
    wish = at;
    if (reading) return;
    reading = true;
    while (wish !== null) {
      const w: number = wish;
      wish = null;
      try { img = await api.frame(info.path, w, 720); error = ''; } catch (e) { error = errText(e); }
    }
    reading = false;
  }
  $effect(() => { load(pos); });

  // picture and crop frame inside the stage
  const srcAspect = $derived(info.width / info.height);
  const want = $derived.by(() => { const [a, b] = settings.crop.split(':').map(Number); return b ? a / b : srcAspect; });
  const fit = $derived.by(() => {
    const a = tab === 'compare' && preview && !stale ? want : srcAspect;
    const w = Math.min(boxW, boxH * a);
    return { w, h: w / a };
  });
  const win = $derived.by(() => {
    if (want < srcAspect * 0.999) { const w = want / srcAspect; return { x: (1 - w) * focus, y: 0, w, h: 1 }; }
    if (want > srcAspect * 1.001) { const h = srcAspect / want; return { x: 0, y: (1 - h) * focus, w: 1, h }; }
    return null;
  });

  function drag(e: PointerEvent, move: (x: number, y: number) => void) {
    if (locked) return;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const m = (ev: PointerEvent) => move(ev.clientX, ev.clientY);
    const up = () => { el.removeEventListener('pointermove', m); el.removeEventListener('pointerup', up); el.removeEventListener('pointercancel', up); };
    el.addEventListener('pointermove', m); el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up);
  }
  function dragCrop(e: PointerEvent) {
    const x0 = e.clientX, y0 = e.clientY, f0 = focus, w = win!;
    drag(e, (x, y) => {
      const d = w.w < 1 ? (x - x0) / (fit.w * (1 - w.w)) : (y - y0) / (fit.h * (1 - w.h));
      focus = Math.min(1, Math.max(0, f0 + d));
    });
  }
  function keyCrop(e: KeyboardEvent) {
    const d = { ArrowLeft: -0.02, ArrowUp: -0.02, ArrowRight: 0.02, ArrowDown: 0.02 }[e.key];
    if (d && !locked) { focus = Math.min(1, Math.max(0, focus + d)); e.preventDefault(); }
  }
  const at = (x: number) => { const r = bar!.getBoundingClientRect(); return Math.min(1, Math.max(0, (x - r.left) / r.width)) * info.duration; };
  const MIN = 0.2;
  function setStart(v: number) { start = Math.max(0, Math.min(v, stop - MIN)); if (start < 0.05) start = 0; pos = start; }
  function setEnd(v: number) { const n = Math.min(info.duration, Math.max(v, start + MIN)); end = n > info.duration - 0.05 ? 0 : n; pos = n; }
  function dragBar(e: PointerEvent, set: (v: number) => void, jump = false) {
    e.stopPropagation();
    if (jump) set(at(e.clientX));
    drag(e, (x) => set(at(x)));
  }
  function keys(e: KeyboardEvent, v: number, set: (v: number) => void) {
    const s = e.shiftKey ? 5 : 0.5;
    const d = { ArrowLeft: -s, ArrowRight: s }[e.key];
    if (d && !locked) { set(Math.min(info.duration, Math.max(0, v + d))); e.preventDefault(); }
  }

  async function compare() {
    busy = true; error = '';
    const item: Item = { path: info.path, start, end, focus };
    try { onpreview(await api.preview(item, $state.snapshot(settings), Math.min(stop, Math.max(start, pos)))); }
    catch (e) { if (!String(e).startsWith('E_CANCELLED')) error = errText(e); }
    busy = false;
  }
</script>

<div class="stage">
  <div class="bar">
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === 'edit'} class:on={tab === 'edit'} onclick={() => (tab = 'edit')}>{t('tab.edit')}</button>
      <button role="tab" aria-selected={tab === 'compare'} class:on={tab === 'compare'} onclick={() => (tab = 'compare')}>{t('tab.compare')}</button>
    </div>
    <span class="name" title={info.path}>{info.name}</span>
  </div>

  <div class="view" bind:clientWidth={boxW} bind:clientHeight={boxH}>
    <div class="pic" style="width:{fit.w}px;height:{fit.h}px">
      {#if tab === 'compare' && preview && !stale}
        <img src={preview.before} alt={t('cmp.before')} draggable="false" />
        <img src={preview.after} alt={t('cmp.after')} draggable="false" style="clip-path: inset(0 0 0 {split}%)" />
        <i class="cut" style="left:{split}%"></i>
        <span class="tag l">{t('cmp.before')}</span><span class="tag r">{t('cmp.after')}</span>
        <input class="split" type="range" min="0" max="100" step="0.5" bind:value={split} aria-label={t('tab.compare')} />
      {:else}
        {#if img}<img src={img} alt="" draggable="false" />{/if}
        {#if win}
          <button class="crop" aria-label={t('c.note')} style="left:{win.x * 100}%;top:{win.y * 100}%;width:{win.w * 100}%;height:{win.h * 100}%"
            onpointerdown={dragCrop} onkeydown={keyCrop}><span>{settings.crop}</span></button>
        {/if}
      {/if}
    </div>
    {#if error}<p class="err">{error}</p>{/if}
    {#if tab === 'compare' && (!preview || stale || busy)}
      <div class="ask">
        {#if busy}<p>{t('cmp.wait')}</p><div class="load"></div>
        {:else}
          <p>{preview && stale ? t('cmp.stale') : t('cmp.hint')}</p>
          <button class="btn primary" disabled={locked} onclick={compare}>{t('cmp.make')}</button>
        {/if}
      </div>
    {/if}
  </div>

  <div class="trim">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="track" bind:this={bar} onpointerdown={(e) => dragBar(e, (v) => (pos = v), true)}>
      <i class="keep" style="left:{pc(start)}%;right:{100 - pc(stop)}%"></i>
      <button class="pos" style="left:{pc(pos)}%" role="slider" aria-label={t('trim.pos')} aria-valuemin={0} aria-valuemax={info.duration} aria-valuenow={pos}
        onpointerdown={(e) => dragBar(e, (v) => (pos = v))} onkeydown={(e) => keys(e, pos, (v) => (pos = v))}></button>
      <button class="h s" style="left:{pc(start)}%" disabled={locked} role="slider" aria-label={t('trim.startHandle')} aria-valuemin={0} aria-valuemax={info.duration} aria-valuenow={start}
        onpointerdown={(e) => dragBar(e, setStart)} onkeydown={(e) => keys(e, start, setStart)}></button>
      <button class="h e" style="left:{pc(stop)}%" disabled={locked} role="slider" aria-label={t('trim.endHandle')} aria-valuemin={0} aria-valuemax={info.duration} aria-valuenow={stop}
        onpointerdown={(e) => dragBar(e, setEnd)} onkeydown={(e) => keys(e, stop, setEnd)}></button>
    </div>
    <div class="tools">
      <span>{t('trim.pos')} <b>{fmtTime(pos, true)}</b></span>
      <button class="btn small" disabled={locked} onclick={() => setStart(pos)}>{t('trim.setStart')}</button>
      <button class="btn small" disabled={locked} onclick={() => setEnd(pos)}>{t('trim.setEnd')}</button>
      {#if trimmed}<button class="btn small" disabled={locked} onclick={() => { start = 0; end = 0; }}>{t('trim.reset')}</button>{/if}
      <span class="sum">{fmtTime(start, true)} – {fmtTime(stop, true)} · {t('trim.len')} <b>{fmtTime(stop - start, true)}</b></span>
    </div>
  </div>
</div>

<style>
  .stage { flex: 1 1 0; min-height: 260px; display: flex; flex-direction: column; gap: 10px; }
  .bar { display: flex; align-items: center; gap: 14px; }
  .tabs { display: flex; background: var(--input); border: 1px solid var(--line2); border-radius: 10px; padding: 3px; gap: 3px; flex: none; }
  .tabs button { border: 0; background: none; color: var(--text2); padding: 6px 14px; border-radius: 7px; cursor: pointer; font-weight: 600; }
  .tabs button.on { background: var(--panel3); color: var(--text); }
  .name { color: var(--text2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .view { position: relative; flex: 1; min-height: 0; background: var(--stage); border-radius: 12px; overflow: hidden; display: grid; place-items: center; }
  .pic { position: relative; overflow: hidden; }
  .pic img { position: absolute; inset: 0; width: 100%; height: 100%; }
  .crop { position: absolute; border: 2px solid #fff; background: none; padding: 0; cursor: grab; box-shadow: 0 0 0 4000px rgba(2, 8, 20, .66); touch-action: none; }
  .crop:active { cursor: grabbing; }
  .crop span { position: absolute; left: 8px; top: 8px; background: rgba(4, 12, 28, .8); color: #fff; border-radius: 6px; padding: 2px 8px; font-size: 12px; font-weight: 700; }
  .cut { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: #fff; box-shadow: 0 0 8px rgba(0, 0, 0, .6); }
  .cut::after { content: '◂ ▸'; position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); background: #fff; color: #0c2149; border-radius: 99px; padding: 3px 8px; font-size: 12px; white-space: nowrap; }
  .split { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: ew-resize; margin: 0; }
  .pic:has(.split:focus-visible) .cut { outline: 2px solid var(--accent2); }
  .tag { position: absolute; bottom: 10px; background: rgba(4, 12, 28, .8); color: #fff; border-radius: 6px; padding: 3px 9px; font-size: 12px; font-weight: 700; }
  .tag.l { left: 10px; } .tag.r { right: 10px; }
  .ask { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; background: rgba(4, 12, 28, .72); color: #fff; text-align: center; padding: 20px; }
  .ask p { margin: 0; max-width: 420px; }
  .load { width: 180px; height: 5px; border-radius: 9px; background: linear-gradient(90deg, transparent, #7fc4ff, transparent) 0 0 / 50% 100% no-repeat rgba(255, 255, 255, .15); animation: slide 1.1s linear infinite; }
  @keyframes slide { from { background-position: -100% 0; } to { background-position: 200% 0; } }
  .err { position: absolute; bottom: 10px; margin: 0; background: var(--panel); color: var(--danger); border: 1px solid var(--danger); padding: 6px 12px; border-radius: 8px; z-index: 2; }
  .trim { display: flex; flex-direction: column; gap: 9px; }
  .track { position: relative; height: 30px; margin: 0 8px; border-radius: 7px; background: var(--input); border: 1px solid var(--line2); cursor: pointer; touch-action: none; }
  .keep { position: absolute; top: 0; bottom: 0; background: var(--accent-glow); border-block: 2px solid var(--accent); }
  .h, .pos { position: absolute; padding: 0; border: 0; touch-action: none; }
  .h { top: -3px; bottom: -3px; width: 12px; background: var(--accent); cursor: ew-resize; border-radius: 4px; }
  .h::after { content: ''; position: absolute; inset: 10px 5px; background: #fff; border-radius: 2px; }
  .h.s { transform: translateX(-100%); } .h:disabled { opacity: .5; cursor: default; }
  .pos { top: -5px; bottom: -5px; width: 4px; margin-left: -2px; background: var(--text); border-radius: 3px; cursor: ew-resize; }
  .tools { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--text2); font-variant-numeric: tabular-nums; flex-wrap: wrap; }
  .tools b { color: var(--text); }
  .tools > span:first-child { min-width: 128px; }
  .sum { margin-left: auto; }
  @media (prefers-reduced-motion: reduce) { .load { animation: none; } }
</style>
