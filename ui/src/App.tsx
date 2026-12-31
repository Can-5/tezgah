import { createEffect, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { api } from "./api";
import { BackUp } from "./BackUp";
import { Board } from "./Board";
import { CleanUp } from "./CleanUp";
import { Detail } from "./Detail";
import { Folders } from "./Folders";
import * as s from "./store";

export function App() {
  const [folders, setFolders] = createSignal(false);
  let search: HTMLInputElement | undefined;
  onMount(s.start);
  createEffect(() => (document.documentElement.lang = s.code()));

  const keys = (e: KeyboardEvent) => {
    if (document.querySelector("dialog[open]")) return;
    const typing = e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement;
    if ((e.key === "/" && !typing) || (e.key === "f" && (e.ctrlKey || e.metaKey))) {
      e.preventDefault();
      search?.focus();
    } else if (e.key === "F5" || (e.key === "r" && (e.ctrlKey || e.metaKey))) {
      e.preventDefault();
      s.rescan();
    } else if (e.key === "Escape") {
      if (s.query()) s.setQuery("");
      else s.select(null);
    } else if ((e.key === "ArrowDown" || e.key === "ArrowUp") && !(e.target instanceof HTMLSelectElement)) {
      const list = s.listed();
      if (!list.length) return;
      e.preventDefault();
      const at = list.findIndex((p) => p.path === s.selected());
      const next = at < 0 ? 0 : Math.min(list.length - 1, Math.max(0, at + (e.key === "ArrowDown" ? 1 : -1)));
      s.select(list[next].path);
      const row = document.querySelectorAll<HTMLElement>(".row")[next];
      row?.scrollIntoView({ block: "nearest" });
      if (!typing) row?.focus();
    }
  };
  window.addEventListener("keydown", keys);
  onCleanup(() => window.removeEventListener("keydown", keys));

  const atRisk = () => s.counts().all - s.counts().safe - s.counts().backed_up;
  const leftovers = () => s.visible().reduce((n, p) => n + s.leftoverBytes(p), 0);

  return (
    <Show when={s.initial()} fallback={<Show when={s.error()}>{(e) => <p class="notice" role="alert">{s.t().error}: {e()}</p>}</Show>}>
      <Show when={s.settings().roots.length} fallback={<Welcome />}>
        <header>
          <div class="top">
            <h1 aria-live="polite">
              <Show when={s.progress()} fallback={s.t().headline(atRisk())}>
                {(p) => s.t().headlineBusy(p().done, p().total)}
              </Show>
            </h1>
            <button onClick={() => setFolders(true)}>{s.t().folders}</button>
            <button onClick={s.rescan} disabled={!!s.progress()}>{s.t().rescan}</button>
          </div>
          <Show when={s.error()}>{(e) => <p class="notice" role="alert">{s.t().error}: {e()}</p>}</Show>
          <Show when={s.visible().length}>
            <Board />
            <div class="legend">
              <span class="key work">{s.t().work} <b>{s.size(s.visible().reduce((n, p) => n + p.work_bytes, 0))}</b></span>
              <span class="key dust">{s.t().leftovers} <b>{s.size(leftovers())}</b></span>
              <button onClick={() => s.setBackupSheet([])}>{s.t().backup.title}</button>
              <button class="strong" onClick={() => s.setSheet([])}>{s.t().clean}</button>
            </div>
          </Show>
        </header>
        <main>
          <section class="list" aria-busy={!!s.progress()}>
            <div class="tools">
              <input ref={search} type="search" placeholder={s.t().search} aria-label={s.t().search} value={s.query()} onInput={(e) => s.setQuery(e.currentTarget.value)} />
              <select aria-label={s.t().sort} value={s.sort()} onChange={(e) => s.setSort(e.currentTarget.value as s.Sort)}>
                <For each={Object.entries(s.t().sorts)}>{([k, name]) => <option value={k} selected={s.sort() === k}>{name}</option>}</For>
              </select>
            </div>
            <div class="filters">
              <For each={["all", ...s.RISKS] as s.Filter[]}>
                {(f) => (
                  <Show when={f === "all" || s.counts()[f] || s.filter() === f}>
                    <button aria-pressed={s.filter() === f} onClick={() => s.setFilter(f)}>
                      <Show when={f !== "all"}><i class={`mark ${f}`} /></Show>
                      {s.t().filter[f]} <b>{s.counts()[f]}</b>
                    </button>
                  </Show>
                )}
              </For>
            </div>
            <Show
              when={s.listed().length}
              fallback={
                <Show when={!s.progress() || s.visible().length}>
                  <div class="empty">
                    <p>{s.visible().length ? s.t().noMatch : s.t().noProjects}</p>
                    <Show when={s.visible().length} fallback={<button onClick={() => setFolders(true)}>{s.t().folders}</button>}>
                      <button onClick={() => { s.setQuery(""); s.setFilter("all"); }}>{s.t().clearSearch}</button>
                    </Show>
                  </div>
                </Show>
              }
            >
              <ul>
                <For each={s.listed()}>
                  {(p) => (
                    <li>
                      <button class="row" aria-current={s.selected() === p.path} onClick={() => s.select(p.path)}>
                        <i class={`mark ${p.risk}`} />
                        <span class="name">{p.name}</span>
                        <span class="when">{s.ago(p.last_activity)}</span>
                        <span class="what">{s.summary(p)}</span>
                        <span class="dust-size">{s.leftoverBytes(p) >= 1e6 ? s.size(s.leftoverBytes(p)) : ""}</span>
                      </button>
                    </li>
                  )}
                </For>
              </ul>
            </Show>
          </section>
          <section class="detail" classList={{ open: !!s.current() }}>
            <Show when={s.current()} keyed fallback={<Show when={s.visible().length}><p class="hint">{s.t().pick}</p></Show>}>
              {(p) => <Detail project={p} />}
            </Show>
          </section>
        </main>
      </Show>
      <Show when={folders()}><Folders close={() => setFolders(false)} /></Show>
      <Show when={s.sheet()} keyed>{(start) => <CleanUp start={start} />}</Show>
      <Show when={s.backupSheet()} keyed>{(start) => <BackUp start={start} />}</Show>
    </Show>
  );
}

function Welcome() {
  return (
    <div class="welcome">
      <h1>{s.t().welcome}</h1>
      <p>{s.t().welcomeText}</p>
      <div class="choices">
        <button class="strong" onClick={() => s.change(api.addRoot(s.t().chooseFolder), true)}>{s.t().chooseFolder}</button>
        <For each={s.initial()!.suggestions}>
          {(f) => <button onClick={() => s.change(api.useRoot(f), true)}>{f.replace(s.initial()!.home, "~")}</button>}
        </For>
      </div>
      <Show when={s.error()}>{(e) => <p class="notice" role="alert">{s.t().error}: {e()}</p>}</Show>
    </div>
  );
}
