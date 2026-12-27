import { useLocation } from "@solidjs/router";
import { createResource, Show, Suspense, type ParentProps } from "solid-js";
import { LinguiniProvider } from "./bindings";
import { pageStore } from "./client";

export function RouteProvider(props: ParentProps) {
  const location = useLocation();
  const [store] = createResource(() => location.pathname, pageStore);
  return (
    <Suspense>
      <Show when={store()}>
        {ready => <LinguiniProvider store={ready()}>{props.children}</LinguiniProvider>}
      </Show>
    </Suspense>
  );
}
