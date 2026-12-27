import { For, Show } from "solid-js";
import { api, type Language } from "./api";
import { Dialog } from "./Dialog";
import * as s from "./store";

export function Folders(props: { close: () => void }) {
  const short = (p: string) => p.replace(s.initial()!.home, "~");
  return (
    <Dialog title={s.t().folders} close={props.close}>
      <p>{s.t().foldersText}</p>
      <ul class="lines">
        <For each={s.settings().roots}>
          {(r) => <li><span>{short(r)}</span><button onClick={() => s.change(api.dropRoot(r), true)}>{s.t().removeRoot}</button></li>}
        </For>
      </ul>
      <button onClick={() => s.change(api.addRoot(s.t().chooseFolder), true)}>{s.t().addFolder}</button>
      <Show when={s.settings().hidden.length}>
        <h3>{s.t().hiddenTitle}</h3>
        <ul class="lines">
          <For each={s.settings().hidden}>
            {(p) => <li><span>{short(p)}</span><button onClick={() => s.change(api.setHidden(p, false))}>{s.t().show}</button></li>}
          </For>
        </ul>
      </Show>
      <h3><label for="language">{s.t().language}</label></h3>
      <select id="language" onChange={(e) => s.change(api.setLanguage(e.currentTarget.value as Language))}>
        <For each={Object.entries(s.t().languages)}>{([k, name]) => <option value={k} selected={s.settings().language === k}>{name}</option>}</For>
      </select>
      <footer>
        <span>Tezgâh {s.initial()!.version}</span>
        <button class="strong" onClick={props.close}>{s.t().close}</button>
      </footer>
    </Dialog>
  );
}
