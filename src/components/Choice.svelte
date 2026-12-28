<script lang="ts" generics="T extends string | number | boolean">
  let {
    value,
    options,
    label,
    onchange,
  }: {
    value: T;
    options: { value: T; label: string }[];
    label: string;
    onchange: (value: T) => void;
  } = $props();

  const group = $props.id();
</script>

<div class="choice" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <label>
      <input
        type="radio"
        name={group}
        checked={option.value === value}
        onchange={() => onchange(option.value)}
      />
      <span>{option.label}</span>
    </label>
  {/each}
</div>

<style>
  .choice {
    display: inline-flex;
    flex-wrap: wrap;
    justify-self: start;
    gap: 2px;
    padding: 3px;
    border-radius: 18px;
    background: var(--chassis);
  }

  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  span {
    display: block;
    padding: 3px 14px;
    border-radius: 14px;
  }

  label:hover span {
    background: var(--tint);
  }

  input:checked + span {
    background: var(--action);
    color: var(--on-action);
  }

  input:focus-visible + span {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }
</style>
