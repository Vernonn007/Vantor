<script lang="ts">
  import { nav } from '../lib/nav.svelte'
  import Icon from '../ui/Icon.svelte'
  let { search = true }: { search?: boolean } = $props()
</script>
<div class="tools">
  {#if search}<label class="find"><Icon n="search" s={15} /><input id="find" type="search" placeholder="Search" aria-label="Search your library" bind:value={nav.query} onfocus={() => nav.query && nav.go({ view: 'search' })} oninput={() => (nav.query.trim() ? nav.at.view !== 'search' && nav.go({ view: 'search' }) : nav.at.view === 'search' && nav.back())} onkeydown={(e) => { e.stopPropagation(); if (e.key === 'Escape') { nav.query = ''; e.currentTarget.blur(); if (nav.at.view === 'search') nav.back() } }} /></label>{/if}
  <button class="flat" class:on={nav.studio} aria-pressed={nav.studio} aria-label="Design Studio" title="Design Studio" onclick={() => (nav.studio = !nav.studio)}><Icon n="design" /></button>
  <button class="flat" class:on={nav.at.view === 'settings'} aria-label="Settings" title="Settings" onclick={() => nav.go({ view: 'settings' })}><Icon n="settings" /></button>
</div>
<style>
  .tools { display: flex; align-items: center; gap: 4px; } .find { display: flex; align-items: center; gap: 7px; height: 30px; width: 178px; padding: 0 10px; margin-right: 6px; border-radius: 15px; background: var(--well); box-shadow: var(--well-edge); color: var(--ink2); } .find:focus-within { box-shadow: inset 0 0 0 1.5px var(--accent); }
  input { flex: 1; min-width: 0; border: 0; background: none; outline: none; color: var(--ink); } input::-webkit-search-cancel-button { display: none; }
</style>
