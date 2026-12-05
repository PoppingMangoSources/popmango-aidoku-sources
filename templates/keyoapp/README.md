# Keyoapp Template

- `Keyoapp<T: Impl>`: catalogue at `/series/`.
- `KeyoappV2<T: ImplV2>`: catalogue at `?browse=1`. Set `"supportsTagSearch": true` in
  the consumer's `source.json`.
- `KeyoappLivewire<T: ImplLivewire>`: catalogue at `/search`, series at `/series/<uuid>`.
  Its genre select uses the site's numeric ids, so tags are tappable without
  `supportsTagSearch`.

```rust
register_source!(KeyoappV2<Site>, Home, DeepLinkHandler);
```

## Locked Chapters

`KeyoappV2` and `KeyoappLivewire` hide coin chapters unless the `showLocked` setting is on.
To offer it, add a `res/settings.json` switch with key `showLocked`, default `false`.

## Updating Filters

Use the site's type, genre and status values in the consumer's `res/filters.json`.

For `Keyoapp`, run this in the console on `/series/`:

```js
(() => {
	const script = [...document.scripts].map(s => s.textContent).find(t => t.includes("initializeDropdownMenu"));
	for (const kind of ["type", "genre", "status"]) {
		const part = script.slice(script.indexOf(`type: "${kind}"`));
		const items = part.slice(part.indexOf("items:"), part.indexOf("]"));
		const options = [...items.matchAll(/displayName:\s*"([^"]+)"/g)].map(m => m[1]);
		const ids = [...items.matchAll(/value:\s*"([^"]+)"/g)].map(m => m[1]);
		console.log(kind, "options:", JSON.stringify(options));
		console.log(kind, "ids:", JSON.stringify(ids));
	}
})();
```

For `KeyoappV2`, run this on `?browse=1`:

```js
(() => {
	for (const [id, key] of [["fsel-sort", "sort"], ["fsel-type", "type"], ["fsel-status", "status"], ["fsel-genres", "tag[]"]]) {
		const options = [...document.querySelectorAll(`#${id} [role=option]`)];
		console.log(id, "options:", JSON.stringify(options.map(o => o.textContent.trim())));
		console.log(id, "ids:", JSON.stringify(options.map(o => new URL(o.href).searchParams.get(key) ?? "")));
	}
})();
```

Keep V2 sorts in the `SORTS` order from `src/v2.rs`. Use the site's `tag[]` values as genre IDs.

For `KeyoappLivewire`, run this on `/search`:

```js
(() => {
	for (const model of ["sort", "status", "type", "main_genres", "genre"]) {
		const options = [...document.querySelectorAll(`select[wire\\:model\\.live="${model}"] option`)];
		console.log(model, "options:", JSON.stringify(options.map(o => o.textContent.trim())));
		console.log(model, "ids:", JSON.stringify(options.map(o => o.value)));
	}
})();
```

Keep Livewire sorts in the `SORTS` order from `src/livewire.rs`. Make `genre` a select with
`isGenre`: the site takes one genre at a time.

## Home

Set `Params::hidden_rows` to omit home rows by heading.

A `KeyoappLivewire` consumer lists its sections in `Params::home_rows`, in order:

```rust
home_rows: &[
	("Featured", Feed::Featured, Layout::Row),
	("Popular", Feed::Heading, Layout::Ranked(3)),
	("New", Feed::Tab("new"), Layout::Row),
	("Latest chapters", Feed::Heading, Layout::Chapters),
	("The Best", Feed::Heading, Layout::Ranked(5)),
],
```

- `Feed::Featured` is the spotlight carousel; a site without one shows no row.
- `Feed::Heading` reads the row under the home heading with that title. For The Best, the
  weekly ranking is read.
- `Feed::Tab` names a Latest chapters tab by its `switchType` value (`new`, `one_shot`,
  `free`, `complete`, `adult`). Each tab is one Livewire request on the home page's session;
  the tabs go out together. `Tab("adult")` loads only with the `showAdult` setting on: add a
  `res/settings.json` switch with key `showAdult`, default `false`.
