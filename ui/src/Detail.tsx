import { createSignal, For, type JSX, Show } from "solid-js";
import { api, type Project, type Repo } from "./api";
import * as s from "./store";
import { advice } from "./text";

export function Detail(props: { project: Project }) {
  const p = props.project;
  const repo = () => (p.git.state === "repo" ? (p.git as Repo) : null);
  const [copied, setCopied] = createSignal(false);
  const steps = () => advice(p, s.code() === "tr" ? "Çalışmayı kaydet" : "Save work");
  const run = (action: Promise<unknown>) => action.catch((e) => s.setError(String(e)));

  async function copy() {
    try {
      await navigator.clipboard.writeText(steps().join("\n"));
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch (e) {
      s.setError(String(e));
    }
  }

  return (
    <article>
      <button class="back" onClick={() => s.select(null)}>{s.t().back}</button>
      <h2>{p.name}</h2>
      <p class={`state ${p.risk}`}><i class={`mark ${p.risk}`} />{s.summary(p)}</p>
      <p class="path">{p.path.replace(s.initial()!.home, "~")}</p>
      <div class="actions">
        <Show when={p.files}><button onClick={() => s.setBackupSheet([p.path])}>{s.t().backup.title}</button></Show>
        <button onClick={() => run(api.open(p.path, "terminal"))}>{s.t().openTerminal}</button>
        <button onClick={() => run(api.open(p.path, "files"))}>{s.t().openFiles}</button>
        <button onClick={() => { s.select(null); s.change(api.setHidden(p.path, true)); }}>{s.t().hide}</button>
      </div>

      <Show when={p.git.state === "failed" && p.git.message}>{(m) => <pre>{m()}</pre>}</Show>

      <Show when={p.secrets.length}>
        <div class="warning">
          <h3>{s.t().secretsTitle}</h3>
          <p>{s.t().secretsText}</p>
          <ul><For each={p.secrets}>{(f) => <li>{f}</li>}</For></ul>
        </div>
      </Show>

      <Show when={steps().length}>
        <div class="how">
          <h3>{s.initial()!.system === "windows" ? s.t().howWindows : s.t().how}</h3>
          <pre>{steps().join("\n")}</pre>
          <button onClick={copy}>{copied() ? s.t().copied : s.t().copy}</button>
        </div>
      </Show>

      <Show when={p.leftovers.length}>
        <div class="block">
          <h3>{s.t().leftovers} <span>{s.size(s.leftoverBytes(p))}</span></h3>
          <ul class="sizes">
            <For each={p.leftovers.slice(0, 6)}>
              {(l) => <li><span>{l.name}</span><b>{s.size(l.bytes)}</b><small>{s.t().kind[l.kind]}</small></li>}
            </For>
          </ul>
          <Show when={p.leftovers.length > 6}><p class="more">{s.t().more(p.leftovers.length - 6)}</p></Show>
          <button onClick={() => s.setSheet(p.leftovers.map((l) => l.path))}>{s.t().clean}</button>
        </div>
      </Show>

      <List title={s.t().inner} text={s.t().innerText} total={p.inner.length} items={p.inner}>
        {(i) => <li><span>{i.name}</span><small>{s.t().innerRisk[i.risk]}</small></li>}
      </List>

      <Show when={repo()}>
        {(r) => (
          <>
            <List title={s.t().unpushed} total={r().unpushed_total} items={r().unpushed}>
              {(c) => <li><span>{c.subject}</span><small>{s.ago(c.time)}</small></li>}
            </List>
            <List title={s.t().changed} total={r().changed_total} items={r().changed}>{(f) => <li><span>{f}</span></li>}</List>
            <List title={s.t().untracked} total={r().untracked_total} items={r().untracked}>{(f) => <li><span>{f}</span></li>}</List>
            <List title={s.t().ignored} text={s.t().ignoredText} total={p.ignored_total} items={p.ignored}>
              {(i) => <li><span>{i.name}</span><small>{s.size(i.bytes)}</small></li>}
            </List>
          </>
        )}
      </Show>

      <dl>
        <dt>{s.t().lastWork}</dt>
        <dd>{p.last_activity ? new Date(p.last_activity * 1000).toLocaleDateString(s.code(), { dateStyle: "long" }) : s.t().none}</dd>
        <Show when={p.backup}>
          {(b) => <><dt>{s.t().backup.last}</dt><dd>{new Date(b().time * 1000).toLocaleString(s.code(), { dateStyle: "long", timeStyle: "short" })}<br />{b().file.replace(s.initial()!.home, "~")}</dd></>}
        </Show>
        <dt>{s.t().size}</dt>
        <dd>{s.size(p.work_bytes)}</dd>
        <Show when={repo()}>
          {(r) => (
            <>
              <dt>{s.t().branch}</dt>
              <dd>{r().branch ?? s.t().detached}</dd>
              <dt>{s.t().remote}</dt>
              <dd>{r().remote ?? s.t().none}</dd>
              <Show when={r().inside}>
                {(i) => <><dt>{s.t().inside}</dt><dd>{i().replace(s.initial()!.home, "~")}</dd></>}
              </Show>
            </>
          )}
        </Show>
      </dl>
      <Show when={repo()?.remote}><p class="more">{s.t().compared}</p></Show>
      <Show when={p.unreadable}><p class="more">{s.t().unreadable(p.unreadable)}</p></Show>
    </article>
  );
}

function List<T>(props: { title: string; text?: string; total: number; items: T[]; children: (item: T) => JSX.Element }) {
  const SHORT = 8;
  const [all, setAll] = createSignal(false);
  const shown = () => (all() ? props.items : props.items.slice(0, SHORT));
  return (
    <Show when={props.total}>
      <div class="block">
        <h3>{props.title} <span>{props.total}</span></h3>
        <Show when={props.text}><p class="more">{props.text}</p></Show>
        <ul class="lines"><For each={shown()}>{props.children}</For></ul>
        <Show when={props.total > shown().length}>
          <Show when={!all() && props.items.length > SHORT} fallback={<p class="more">{s.t().more(props.total - shown().length)}</p>}>
            <button class="link" onClick={() => setAll(true)}>{s.t().more(props.total - SHORT)}</button>
          </Show>
        </Show>
      </div>
    </Show>
  );
}
