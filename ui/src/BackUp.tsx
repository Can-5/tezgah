import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { api, type BackupError, type Project } from "./api";
import { Dialog } from "./Dialog";
import * as s from "./store";
import { backupError } from "./text";

/** Copies projects to another disk, one file each. */
export function BackUp(props: { start: string[] }) {
  // Fixed while open. What has no copy anywhere comes first, as in the list.
  const rows = s.visible().filter((p) => p.files > 0).sort((a, b) => s.RISKS.indexOf(a.risk) - s.RISKS.indexOf(b.risk) || a.name.localeCompare(b.name, s.code()));
  const atRisk = (p: Project) => p.risk !== "safe" && p.risk !== "backed_up";
  const [chosen, setChosen] = createStore<Record<string, boolean>>(
    Object.fromEntries(rows.map((p) => [p.path, props.start.length ? props.start.includes(p.path) : atRisk(p)])),
  );
  const [state, setState] = createSignal<"choose" | "busy" | "done">("choose");
  const [current, setCurrent] = createSignal<Project>();
  const [before, setBefore] = createSignal(0);
  const [now, setNow] = createSignal(0);
  const [saved, setSaved] = createSignal(0);
  const [written, setWritten] = createSignal(0);
  const [left, setLeft] = createSignal<{ name: string; why: string }[]>([]);
  let stopped = false;
  const picked = createMemo(() => rows.filter((p) => chosen[p.path]));
  const bytes = createMemo(() => picked().reduce((n, p) => n + p.work_bytes, 0));
  const folder = () => s.settings().backup_folder;
  const set = (f: (p: Project) => boolean) => setChosen(Object.fromEntries(rows.map((p) => [p.path, f(p)])));

  onMount(() => {
    const listening = api.onCopied(setNow);
    onCleanup(() => listening.then((stop) => stop()));
  });

  async function run() {
    setState("busy");
    for (const p of picked()) {
      if (stopped) break;
      setCurrent(p);
      try {
        const r = await api.backup(p.path);
        setSaved((n) => n + 1);
        setWritten((n) => n + r.backup.bytes);
      } catch (e) {
        const why = e as BackupError;
        if (why.code !== "stopped") setLeft((l) => [...l, { name: p.name, why: backupError(s.t(), why) }]);
        // No other project would fare better.
        if (why.code === "same_disk") break;
      }
      setBefore((n) => n + p.work_bytes);
      setNow(0);
    }
    setState("done");
  }
  function stop() {
    stopped = true;
    api.stopBackup();
  }
  function close() {
    s.setBackupSheet(null);
    if (saved()) s.reload();
  }
  const part = () => (bytes() ? Math.min(1, (before() + now()) / bytes()) : 0);

  return (
    <Dialog title={s.t().backup.title} close={close} locked={state() === "busy"}>
      <Show
        when={state() !== "done"}
        fallback={
          <>
            <p role="status">{s.t().backup.done(saved(), s.size(written()))}</p>
            <Show when={saved()}><p>{s.t().backup.restore}</p></Show>
            <Show when={left().length}>
              <p>{s.t().backup.failed(left().length)}</p>
              <ul class="lines"><For each={left()}>{(l) => <li><span>{l.name}</span><small>{l.why}</small></li>}</For></ul>
            </Show>
            <footer><button class="strong" onClick={close}>{s.t().close}</button></footer>
          </>
        }
      >
        <p>{s.t().backup.text}</p>
        <div class="target" inert={state() === "busy"}>
          <span>{s.t().backup.folder}</span>
          <b>{folder()?.replace(s.initial()!.home, "~") ?? s.t().backup.noFolder}</b>
          <button onClick={() => s.change(api.chooseBackupFolder(s.t().backup.choose))}>{s.t().backup.choose}</button>
        </div>
        <div class="pick" inert={state() === "busy"}>
          <div class="actions">
            <button onClick={() => set(atRisk)}>{s.t().backup.selectRisk}</button>
            <button onClick={() => set(() => true)}>{s.t().selectAll}</button>
            <button onClick={() => set(() => false)}>{s.t().selectNone}</button>
          </div>
          <ul class="choose">
            <For each={rows}>
              {(p) => (
                <li>
                  <label>
                    <input type="checkbox" checked={!!chosen[p.path]} onChange={(e) => setChosen(p.path, e.currentTarget.checked)} />
                    <span class="name">{p.name}<small>{s.summary(p)}</small></span>
                    <i class={`mark ${p.risk}`} />
                    <b>{s.size(p.work_bytes)}</b>
                  </label>
                </li>
              )}
            </For>
          </ul>
        </div>
        <Show when={state() === "busy"}>
          <div class="progress">
            <span role="status">{s.t().backup.busy(current()?.name ?? "")}</span>
            <progress value={part()} aria-label={s.t().backup.title} />
          </div>
        </Show>
        <footer>
          <Show when={state() === "busy"} fallback={<button onClick={close}>{s.t().cancel}</button>}>
            <button onClick={stop}>{s.t().backup.stop}</button>
          </Show>
          <button class="strong" disabled={!picked().length || !folder() || state() === "busy"} onClick={run}>
            {s.t().backup.run(picked().length)}
          </button>
        </footer>
      </Show>
    </Dialog>
  );
}
