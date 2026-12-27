import { createFileRoute, Outlet } from "@tanstack/react-router";
import { LinguiniProvider, loader } from "../../i18n";

export const Route = createFileRoute("/$locale")({
  loader,
  component: () => <LinguiniProvider><Outlet /></LinguiniProvider>,
});
