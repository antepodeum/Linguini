import { createNextLinguini } from "@antepodeum/linguini-next";
import { catalog } from "../../catalog";

const { getLocale, generateStaticParams } = createNextLinguini(catalog);
export { generateStaticParams };

export default async function Layout({ children, params }: LayoutProps<"/[locale]">) {
  return <html lang={await getLocale(params)}><body>{children}</body></html>;
}
