<script>
  import { catalog, groups, money, product, tint } from './catalog.js';
  const batch = 10000, rowHeight = 76, overscan = 6;
  let query = $state(''), group = $state(0), review = $state(false);
  let cart = $state({}), limit = $state(batch);
  let list, height = $state(0), offset = $state(0);
  const items = $derived(review ? Object.keys(cart).map(Number) : catalog(query, group, limit));
  const count = $derived(Object.values(cart).reduce((a,b) => a+b, 0));
  const total = $derived(Object.entries(cart).reduce((sum,[id,n]) => sum + product(id)[3]*n, 0));
  const first = $derived(Math.max(0, Math.floor(offset / rowHeight) - overscan));
  const end = $derived(Math.min(items.length, Math.ceil((offset + height) / rowHeight) + overscan));
  const visible = $derived(Array.from({length: Math.max(0, end-first)}, (_,i) => items.at(first+i)));

  function reset() {
    list.scrollTop = offset = 0;
    limit = batch;
  }
  function scroll() {
    offset = Math.max(0, list.scrollTop);
    if (!review && items.length === limit && offset + height > (limit - 40) * rowHeight) limit += batch;
  }
  function change(id, delta) {
    const n = (cart[id] ?? 0) + delta;
    if (n > 0) cart[id] = n;
    else delete cart[id];
  }
</script>

<header>
  <div class="title"><h1>{review ? 'Your basket' : 'Market'}</h1>SVELTE</div>
  {#if !review}
    <div class="search">
      <input aria-label="Search products or SKU" placeholder="Search products or SKU"
        bind:value={query} oninput={reset} autocomplete="off" />
      <button onclick={() => { query = ''; reset(); }}>Clear</button>
    </div>
    <div class="groups">
      {#each groups as name, i}
        <button aria-pressed={group === i} onclick={() => { group = i; reset(); }}>{name}</button>
      {/each}
    </div>
  {/if}
</header>

<main bind:this={list} bind:clientHeight={height} onscroll={scroll}>
  {#if !items.length}
    <p>{review ? 'Your basket is empty' : 'No products found'}</p>
  {:else}
    <div style:height={items.length * rowHeight + 'px'}>
      <div style:transform={'translateY(' + first * rowHeight + 'px)'}>
        {#each visible as id (id)}
          {@const [name, category, unit, price] = product(id)}
          {@const sku = '#' + String(id+1).padStart(6,'0')}
          <article class:selected={cart[id]} style:height={rowHeight + 'px'}>
            <button class="details" onclick={() => change(id,1)}>
              <span class="icon" style:background={tint[category]}>{name.slice(0,2).toUpperCase()}</span>
              <span class="name">{name}<small>{sku}  ·  {unit}</small></span>
              <span class="price">{money(price)}</span>
            </button>
            {#if cart[id]}
              <button class="minus" aria-label={'Remove '+name+' '+sku} onclick={() => change(id,-1)}>-</button>
              {cart[id]}
            {/if}
            <button class="plus" aria-label={'Add '+name+' '+sku} onclick={() => change(id,1)}>+</button>
          </article>
        {/each}
      </div>
    </div>
  {/if}
</main>

<footer>
  {#if review}<button class="empty" onclick={() => { cart = {}; reset(); }}>Empty</button>{/if}
  <button class="basket" onclick={() => { review = !review; reset(); }}>
    <span>{review ? 'Back to products' : 'View basket'}  ·  {count}</span>
    <span>{money(total)}</span>
  </button>
</footer>
