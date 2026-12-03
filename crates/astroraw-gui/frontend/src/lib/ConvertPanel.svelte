<script>
  import { createEventDispatcher } from "svelte";
  export let outputDir = "";
  export let converting = false;
  export let hasFiles = false;
  const dispatch = createEventDispatcher();

  function basename(path) {
    return path ? path.split(/[\\/]/).pop() || path : "";
  }
</script>

<div class="convert-panel">
  <div class="output-row">
    <button class="dir-btn" on:click={() => dispatch("pickOutput")}>
      Output Folder
    </button>
    <span class="dir-label" title={outputDir}>
      {outputDir ? basename(outputDir) : "Not selected"}
    </span>
  </div>

  <button
    class="convert-btn"
    disabled={!hasFiles || !outputDir || converting}
    on:click={() => dispatch("convert")}
  >
    {#if converting}
      Converting…
    {:else}
      Convert to FITS
    {/if}
  </button>
</div>

<style>
  .convert-panel {
    padding: 10px 12px;
    border-top: 1px solid var(--c-border);
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex-shrink: 0;
  }

  .output-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dir-btn {
    background: var(--c-border);
    color: var(--c-text-muted);
    border: 1px solid var(--c-border-strong);
    border-radius: 4px;
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    flex-shrink: 0;
  }
  .dir-btn:hover { background: var(--c-hover); color: var(--c-text); }

  .dir-label {
    font-size: 12px;
    color: var(--c-text-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .convert-btn {
    background: var(--c-accent-strong);
    color: white;
    border: none;
    border-radius: 5px;
    padding: 9px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    width: 100%;
    letter-spacing: 0.3px;
  }
  .convert-btn:hover:not(:disabled) { background: var(--c-accent-hover); }
  .convert-btn:disabled { opacity: 0.4; cursor: not-allowed; }
</style>
