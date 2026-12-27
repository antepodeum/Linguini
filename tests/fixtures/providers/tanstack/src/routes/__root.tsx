import { createRootRoute, HeadContent, Scripts, useParams } from "@tanstack/react-router";
import type { ReactNode } from "react";

export const Route = createRootRoute({ shellComponent: Document });

function Document({ children }: { children: ReactNode }) {
  const { locale } = useParams({ strict: false });
  return <html lang={locale}>
    <head><HeadContent /></head>
    <body>{children}<Scripts /></body>
  </html>;
}
