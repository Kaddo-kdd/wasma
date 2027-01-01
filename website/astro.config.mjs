import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import mdx from "@astrojs/mdx";

export default defineConfig({
  site: "https://wasma.org",
  trailingSlash: "always",
  output: "static",
  integrations: [
    starlight({
      title: "Wasma",
      description:
        "De la especificación a componentes WebAssembly verificables.",
      defaultLocale: "root",
      locales: { root: { label: "Español", lang: "es" } },
      disable404Route: true,
      favicon: "/brand/favicon.svg",
      editLink: {
        baseUrl: "https://github.com/Kaddo-kdd/wasma/edit/main/website/",
      },
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/Kaddo-kdd/wasma",
        },
      ],
      customCss: ["./src/styles/docs.css"],
      components: { SiteTitle: "./src/components/DocsTitle.astro" },
      head: [
        {
          tag: "meta",
          attrs: {
            property: "og:image",
            content: "https://wasma.org/brand/social.png",
          },
        },
        {
          tag: "script",
          attrs: {
            type: "module",
            src: "/mermaid-init.js",
          },
        },
        ...(process.env.CONTEXT === "deploy-preview"
          ? [
              {
                tag: "meta",
                attrs: { name: "robots", content: "noindex,nofollow" },
              },
            ]
          : []),
      ],
      sidebar: [
        {
          label: "Empezar",
          items: [
            { label: "Qué es Wasma", slug: "docs" },
            { label: "Descargas", link: "/download/" },
            { label: "Instalación", slug: "docs/installation" },
            { label: "Primer componente", slug: "docs/first-component" },
            { label: "De especificación a WASM", slug: "docs/ai-workflow" },
            { label: "Videos y recursos", slug: "docs/resources" },
          ],
        },
        {
          label: "Entender y construir",
          items: [
            { label: "Conceptos", slug: "docs/concepts" },
            { label: "Semantic IR (v1.0)", slug: "docs/semantic-ir" },
            { label: "Referencia CLI", slug: "docs/cli" },
            { label: "Manifiesto de aplicación", slug: "docs/app-manifest" },
            { label: "Aplicaciones CLI y HTTP", slug: "docs/applications" },
            {
              label: "Inspección, ejecución y fuel",
              slug: "docs/execution-and-fuel",
            },
            { label: "Runtime", slug: "docs/runtime" },
            { label: "Seguridad", slug: "docs/security" },
            { label: "Rendimiento", slug: "docs/performance" },
          ],
        },
        {
          label: "Ejemplos",
          items: [
            { label: "API HTTP (wasma serve)", slug: "docs/examples/http-api" },
            { label: "Aplicación CLI (wasma exec)", slug: "docs/examples/cli-app" },
            { label: "Motor de reglas", slug: "docs/examples/business-rules" },
            {
              label: "Host Rust embebido",
              slug: "docs/examples/embedded-host",
            },
            {
              label: "Node.js y TypeScript",
              slug: "docs/examples/node-ts",
            },
            {
              label: "AWS Lambda",
              slug: "docs/examples/aws-lambda",
            },
            {
              label: "AWS Contenedor (App Runner / ECS)",
              slug: "docs/examples/aws-container",
            },
          ],
        },
        {
          label: "Proyecto",
          items: [
            { label: "Inicio", link: "/" },
            { label: "Roadmap", link: "/roadmap/" },
            { label: "Blog", link: "/blog/" },
          ],
        },
      ],
    }),
    mdx(),
  ],
});
