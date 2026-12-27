import { createMemo, createSignal, For, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type RemoveError } from "./api";
import { Dialog } from "./Dialog";
import * as s from "./store";
import { removeError } from "./text";

const OLD = 30 * 86400;

export function CleanUp(props: { start: string[] }) {
  // Fixed while open, so that rows do not move away under the pointer.
  const rows = s
    .visible()
    .flatMap((p) => p.leftovers.map((l) => ({ ...l, project: p.name, time: p.last_activity })))
    .filter((l) => l.bytes > 0)
    .sort((a, b) => Number(props.start.includes(b.path)) - Number(props.start.includes(a.path)) || b.bytes - a.bytes);
  const [chosen, setChosen] = createStore<Record<string, boolean>>(Object.fromEntries(props.start.map((p) => [p, true])));
  const [state, setState] = createSignal<"choose" | "busy" | "done">("choose");
  const [done, setDone] = createSignal(0);
  const [freed, setFreed] = createSignal(0);
  const [kept, setKept] = createSignal<{ name: string; why: string }[]>([]);
  const picked = createMemo(() => rows.filter((r) => chosen[r.path]));
  const bytes = () => picked().reduce((n, r) => n + r.bytes, 0);
  const set = (f: (r: (typeof rows)[number]) => boolean) => setChosen(Object.fromEntries(rows.map((r) => [r.path, f(r)])));
  const now = Date.now() / 1000;

  async function remove() {
    setState("busy");
    for (const r of picked()) {
      try {
        const n = await api.remove(r.path);
        setFreed((f) => f + n);
        s.forget(r.path);
      } catch (e) {
        setKept((k) => [...k, { name: `${r.project}/${r.name}`, why: removeError(s.t(), e as RemoveError) }]);
      }
      setDone((d) => d + 1);
    }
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
            <Show when={kept().length}>
              <p>{s.t().kept(kept().length)}</p>
              <ul class="lines"><For each={kept()}>{(k) => <li><span>{k.name}</span><small>{k.why}</small></li>}</For></ul>
            </Show>
            <footer><button class="strong" onClick={close}>{s.t().close}</button></footer>
          </>
        }
      >
        <Show when={rows.length} fallback={<><p>{s.t().sheetEmpty}</p><footer><button onClick={close}>{s.t().close}</button></footer></>}>
          <p>{s.t().sheetText}</p>
          <Show when={s.visible().some((p) => p.compressed)}><p>{s.t().compressed}</p></Show>
          <div class="pick" inert={state() === "busy"}>
            <div class="actions">
              <button onClick={() => set((r) => r.time > 0 && now - r.time > OLD)}>{s.t().selectOld}</button>
              <button onClick={() => set(() => true)}>{s.t().selectAll}</button>
              <button onClick={() => set(() => false)}>{s.t().selectNone}</button>
            </div>
            <ul class="choose">
              <For each={rows}>
                {(r) => (
                  <li>
                    <label>
                      <input type="checkbox" checked={!!chosen[r.path]} onChange={(e) => setChosen(r.path, e.currentTarget.checked)} />
                      <span class="name">{r.project}<small>{r.name}</small></span>
                      <span class="when">{s.ago(r.time)}</span>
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
              {state() === "busy" ? s.t().removing(done(), rows.filter((r) => chosen[r.path]).length) : s.t().remove(picked().length ? s.size(bytes()) : "")}
            </button>
          </footer>
        </Show>
      </Show>
    </Dialog>
  );
}
