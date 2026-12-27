import { createSubscriber } from "svelte/reactivity";

/** Re-run only the expressions that read this scope before its locale was ready. */
export default function createLocaleObserver() {
  let invalidate: (() => void) | undefined;
  let waiting: Promise<unknown> | undefined;
  const subscribe = createSubscriber(update => {
    invalidate = update;
    return () => { invalidate = undefined; };
  });

  return (task: Promise<unknown>) => {
    subscribe();
    if (waiting === task) return;
    waiting = task;
    task.then(() => {
      if (waiting !== task) return;
      waiting = undefined;
      invalidate?.();
    }, error => reportError(error));
  };
}
