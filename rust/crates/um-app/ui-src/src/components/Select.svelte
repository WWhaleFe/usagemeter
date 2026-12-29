<script lang="ts">
  let { options, value, label, disabled = false, onchange }: { options: { value: string | number; label: string }[]; value: string | number; label: string; disabled?: boolean; onchange: (value: any) => void } = $props();
</script>
<select class="f" aria-label={label} {value} {disabled} onchange={(e) => onchange(options.find(o => String(o.value) === e.currentTarget.value)?.value ?? e.currentTarget.value)}>
  {#each options as option (option.value)}<option value={option.value}>{option.label}</option>{/each}
</select>
