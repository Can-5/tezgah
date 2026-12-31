import { createMemo, createSignal, For, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type RemoveError } from "./api";
import { Dialog } from "./Dialog";
import * as s from "./store";
import { removeError } from "./text";

const OLD = 30 * 86400;

export function CleanUp(props: { start: string[] }) {
  // Fixed while open, so that rows do not move away under the pointer.
  const own = s
    .visible()
    .flatMap((p) => p.leftovers.map((l) => ({ ...l, project: p.name, time: p.last_activity, tool: "" })))
    .filter((l) => l.bytes > 0)
    .sort((a, b) => Number(props.start.includes(b.path)) - Number(props.start.includes(a.path)) || b.bytes - a.bytes);
  const [shared, setShared] = createSignal<typeof own>([]);
  const [looking, setLooking] = createSignal(true);
  const rows = createMemo(() => [...own, ...shared()]);
  onMount(async () => {
    try {
      const found = await api.sharedCaches();
      setShared(found.map((c) => ({ path: c.path, name: s.t().sharedCache, kind: "cache" as const, bytes: c.bytes, project: c.tool, time: 0, tool: c.tool })));
    } catch (e) {
      s.setError(String(e));
    }
    setLooking(false);
  });
  const [chosen, setChosen] = createStore<Record<string, boolean>>(Object.fromEntries(props.start.map((p) => [p, true])));
  const [state, setState] = createSignal<"choose" | "busy" | "done">("choose");
  const [done, setDone] = createSignal(0);
  const [freed, setFreed] = createSignal(0);
  /** What the disk itself says. Unknown on some systems. */
  const [really, setReally] = createSignal<number | null>(null);
  const [kept, setKept] = createSignal<{ name: string; why: string }[]>([]);
  const picked = createMemo(() => rows().filter((r) => chosen[r.path]));
  // Rows that are gone stay chosen, so the number does not shrink meanwhile.
  const total = () => picked().length;
  const bytes = () => picked().reduce((n, r) => n + r.bytes, 0);
  const set = (f: (r: (typeof own)[number]) => boolean) => setChosen(Object.fromEntries(rows().map((r) => [r.path, f(r)])));
  const now = Date.now() / 1000;

  async function remove() {
    setState("busy");
    const free = await api.freeSpace().catch(() => null);
    for (const r of picked()) {
      try {
        const n = await (r.tool ? api.removeShared(r.tool) : api.remove(r.path));
        setFreed((f) => f + n);
        s.forget(r.path);
      } catch (e) {
        setKept((k) => [...k, { name: r.tool ? `${r.tool}, ${r.name}` : `${r.project}/${r.name}`, why: removeError(s.t(), e as RemoveError) }]);
      }
      setDone((d) => d + 1);
    }
    const after = freed() ? await api.freeSpace().catch(() => null) : null;
    if (free !== null && after !== null) setReally(Math.max(0, after - free));
    setState("done");
  }
  const close = () => s.setSheet(null);

  return (
    <Dialog title={s.t().clean} close={close} locked={state() === "busy"}>
      <Show
        when={state() !== "done"}
        fallback={
          <>
            <p role="status">{s.t().removed(s.size(freed()))}</p>
            <Show when={really() !== null}><p>{s.t().really(s.size(really()!))}</p></Show>
            <Show when={kept().length}>
              <p>{s.t().kept(kept().length)}</p>
              <ul class="lines"><For each={kept()}>{(k) => <li><span>{k.name}</span><small>{k.why}</small></li>}</For></ul>
            </Show>
            <footer><button class="strong" onClick={close}>{s.t().close}</button></footer>
          </>
        }
      >
        <Show when={rows().length} fallback={<><p>{looking() ? s.t().looking : s.t().sheetEmpty}</p><footer><button onClick={close}>{s.t().close}</button></footer></>}>
          <p>{s.t().sheetText}</p>
          <Show when={s.visible().some((p) => p.compressed)}><p>{s.t().compressed}</p></Show>
          <div class="pick" inert={state() === "busy"}>
            <div class="actions">
              <button onClick={() => set((r) => r.time > 0 && now - r.time > OLD)}>{s.t().selectOld}</button>
              <button onClick={() => set(() => true)}>{s.t().selectAll}</button>
              <button onClick={() => set(() => false)}>{s.t().selectNone}</button>
            </div>
            <ul class="choose">
              <For each={rows()}>
                {(r) => (
                  <li>
                    <label>
                      <input type="checkbox" checked={!!chosen[r.path]} onChange={(e) => setChosen(r.path, e.currentTarget.checked)} />
                      <span class="name">{r.project}<small>{r.name}</small></span>
                      <span class="when">{r.tool ? "" : s.ago(r.time)}</span>
                      <b>{s.size(r.bytes)}</b>
                    </label>
                  </li>
                )}
              </For>
            </ul>
          </div>
          <footer>
            <button onClick={close} disabled={state() === "busy"}>{s.t().cancel}</button>
            <button class="danger" disabled={!picked().length || state() === "busy"} onClick={remove}>
              {state() === "busy" ? s.t().removing(Math.min(done() + 1, total()), total()) : s.t().remove(picked().length ? s.size(bytes()) : "")}
            </button>
          </footer>
        </Show>
      </Show>
    </Dialog>
  );
}
