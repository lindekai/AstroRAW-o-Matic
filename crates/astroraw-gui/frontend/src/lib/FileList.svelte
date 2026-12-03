<script>
  import { createEventDispatcher } from "svelte";
  export let files = [];
  const dispatch = createEventDispatcher();

  function basename(path) {
    return path.split(/[\\/]/).pop();
  }

  function removeFile(index) {
    files = files.filter((_, i) => i !== index);
  }

  function clearAll() {
    files = [];
  }
</script>

<div class="file-list">
  <div class="header">
    <span>RAW Files ({files.length})</span>
    <div class="actions">
      {#if files.length > 0}
        <button class="clear-btn" on:click={clearAll} title="Alle Dateien entfernen">✕ Clear</button>
      {/if}
      <button class="folder-btn" on:click={() => dispatch("pickFolder")} title="Ordner mit RAW-Dateien hinzufügen">
        📁 Ordner
      </button>
      <button class="add-btn" on:click={() => dispatch("pick")}>+ Dateien</button>
    </div>
  </div>

  <div class="list">
    {#if files.length === 0}
      <div class="empty">
        <p>Keine Dateien ausgewählt.</p>
        <p class="hint">Dateien oder Ordner per Drag & Drop // "Dateien" // "Ordner"</p>
      </div>
    {:else}
      {#each files as file, i}
        <div class="file-row">
          <span class="icon">📷</span>
          <span class="name" title={file}>{basename(file)}</span>
          <button class="remove-btn" on:click={() => removeFile(i)} title="Datei entfernen">✕</button>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .file-list { display: flex; flex-direction: column; flex: 1; overflow: hidden; }

  .header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 6px 12px; background: var(--c-surface); border-bottom: 1px solid var(--c-border);
    font-size: 12px; color: var(--c-text-muted); flex-shrink: 0;
  }

  .actions { display: flex; gap: 5px; align-items: center; }

  .add-btn {
    background: var(--c-accent-strong); color: white; border: none; border-radius: 4px;
    padding: 4px 10px; font-size: 12px; cursor: pointer;
  }
  .add-btn:hover { background: var(--c-accent-hover); }

  .folder-btn {
    background: var(--c-accent-soft-bg); color: var(--c-accent-soft); border: 1px solid var(--c-accent-strong);
    border-radius: 4px; padding: 4px 10px; font-size: 12px; cursor: pointer;
  }
  .folder-btn:hover { background: var(--c-accent-strong); color: white; }

  .clear-btn {
    background: var(--c-error-bg); color: var(--c-error-text); border: none; border-radius: 4px;
    padding: 4px 10px; font-size: 12px; cursor: pointer;
  }
  .clear-btn:hover { background: var(--c-error-hover); color: white; }

  .list { flex: 1; overflow-y: auto; padding: 4px 0; }

  .empty { padding: 20px 16px; text-align: center; color: var(--c-text-faint); font-size: 12px; }
  .hint { font-size: 11px; margin-top: 4px; color: var(--c-text-ghost); }

  .file-row {
    display: flex; align-items: center; gap: 8px;
    padding: 5px 12px; border-bottom: 1px solid var(--c-surface-2); font-size: 12px;
  }
  .file-row:hover { background: var(--c-surface-3); }
  .icon { font-size: 13px; flex-shrink: 0; }
  .name { color: var(--c-text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }

  .remove-btn {
    background: none; border: none; color: var(--c-text-faint); cursor: pointer;
    font-size: 11px; padding: 2px 4px; border-radius: 3px;
    flex-shrink: 0; opacity: 0;
  }
  .file-row:hover .remove-btn { opacity: 1; }
  .remove-btn:hover { color: var(--c-error); background: var(--c-error-soft-bg); }
</style>
