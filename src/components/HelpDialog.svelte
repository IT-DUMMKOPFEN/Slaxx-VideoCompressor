<script lang="ts">
  import Modal from './Modal.svelte';
  import { HELP } from '../content/help';
  import { settings, t } from '../lib/i18n.svelte';
  let { onclose }: { onclose: () => void } = $props();
  let topic = $state('start');
  const cur = $derived(HELP.find((h) => h.id === topic) ?? HELP[0]);
</script>

<Modal title={t('help.title')} wide {onclose}>
  <div class="help">
    <nav>
      {#each HELP as h}
        <button class:on={h.id === topic} onclick={() => (topic = h.id)}>{h.title[settings.lang]}</button>
      {/each}
    </nav>
    <article>
      <h3>{cur.title[settings.lang]}</h3>
      {@html cur.body[settings.lang]}
    </article>
  </div>
</Modal>

<style>
  .help { display: grid; grid-template-columns: 210px 1fr; gap: 18px; height: 100%; }
  nav { display: flex; flex-direction: column; gap: 2px; border-right: 1px solid var(--line); padding-right: 12px; }
  nav button { text-align: left; background: none; border: 0; color: var(--text2); padding: 8px 10px; border-radius: 8px; cursor: pointer; font: inherit; }
  nav button:hover { background: var(--hover); color: var(--text); }
  nav button.on { background: var(--panel3); color: var(--text); }
  article { overflow: auto; line-height: 1.55; color: var(--text); padding-right: 6px; }
  article:focus-visible { outline: none; }
  article h3 { margin: 0 0 10px; color: var(--accent2); font-size: 18px; }
  article :global(code) { background: var(--input); padding: 1px 5px; border-radius: 4px; font-size: 12.5px; color: var(--accent2); }
  article :global(li) { margin: 4px 0; }
  article :global(table) { border-collapse: collapse; width: 100%; }
  article :global(td) { border-bottom: 1px solid var(--line); padding: 7px 6px; vertical-align: top; }
  article :global(dt) { font-weight: 700; margin-top: 10px; }
  article :global(dd) { margin: 3px 0 0 0; color: var(--text2); }
</style>
