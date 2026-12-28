<script lang="ts" module>
  import { api } from "../lib/api";

  // A picture never changes under its id, so it is fetched once.
  const urls = new Map<string, Promise<string>>();

  export function imageUrl(id: string): Promise<string> {
    let url = urls.get(id);
    if (!url) {
      url = api.imageUrl(id);
      urls.set(id, url);
    }
    return url;
  }
</script>

<script lang="ts">
  let { id }: { id: string } = $props();
</script>

<span class="thumb">
  {#await imageUrl(id) then url}<img src={url} alt="" />{:catch}{""}{/await}
</span>

<style>
  .thumb {
    display: grid;
    flex: none;
    place-items: center;
    width: 40px;
    height: 28px;
    overflow: hidden;
    border-radius: 3px;
    background: var(--chassis);
  }

  img {
    max-width: 100%;
    max-height: 28px;
  }
</style>
