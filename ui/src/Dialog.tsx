import { type JSX, onMount } from "solid-js";

export function Dialog(props: { title: string; close: () => void; locked?: boolean; children: JSX.Element }) {
  let box!: HTMLDialogElement;
  onMount(() => box.showModal());
  return (
    <dialog
      ref={box}
      aria-label={props.title}
      onCancel={(e) => props.locked && e.preventDefault()}
      onClose={() => props.close()}
    >
      <h2>{props.title}</h2>
      {props.children}
    </dialog>
  );
}
