import { createMemo, For } from "solid-js";
import type { Project } from "./api";
import * as s from "./store";

/** Every project to scale in one strip: solid is work, hatched is leftovers. */
export function Board() {
  const parts = createMemo(() => {
    const list = s.visible().map((p) => ({ p, dust: s.leftoverBytes(p), all: p.work_bytes + s.leftoverBytes(p) }));
    const total = list.reduce((n, x) => n + x.all, 0) || 1;
    // Anything under half a percent would be thinner than a line. Those share the end of the strip.
    const big = list.filter((x) => x.all / total > 0.005).sort((a, b) => b.all - a.all);
    return { big, rest: total - big.reduce((n, x) => n + x.all, 0) };
  });
  const label = (p: Project, all: number) => `${p.name}, ${s.size(all)}`;
  return (
    <div class="board" role="group" aria-label={s.t().board}>
      <For each={parts().big}>
        {(x) => (
          <button
            style={{ "flex-grow": x.all }}
            aria-pressed={s.selected() === x.p.path}
            title={label(x.p, x.all)}
            aria-label={label(x.p, x.all)}
            onClick={() => s.select(x.p.path)}
          >
            <span class="fill work" style={{ "flex-grow": x.p.work_bytes }} />
            <span class="fill dust" style={{ "flex-grow": x.dust }} />
            <span class="tag">{x.p.name}</span>
          </button>
        )}
      </For>
      <span class="rest" style={{ "flex-grow": parts().rest }} />
    </div>
  );
}
