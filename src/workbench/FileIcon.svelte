<script lang="ts">
  import { FileCog, FileSliders, FileText } from "@lucide/svelte";
  let { name }: { name: string } = $props();
</script>

{#if /\.(c|cpp|cc|cxx|h|hpp|hh)$/i.test(name)}
  <b aria-hidden="true">{name.toLowerCase().includes(".h") ? "H" : "C"}</b>
{:else if /^(?:CMakeLists\.txt|.+\.cmake)(?:\.in)?$/i.test(name)}
  <FileCog size={15} color="var(--teal)" />
{:else if /\.(conf|ini|overlay|dts|dtsi|config)$|^(Kconfig(\.|$)|(?:.+_)?defconfig$)/i.test(name)}
  <FileSliders size={15} color="var(--purple)" />
{:else}
  <FileText size={15} color="var(--soft)" />
{/if}

<style>
  b { text-align: center; width: 15px; font: 800 15px/1 Arial, sans-serif; color: var(--blue); }
</style>
