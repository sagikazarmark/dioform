import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "dioform-demo",
    compatibilityDate: "2026-12-19",
    entrypoint: "dist/worker/index.js",
    previewUrls: true,
    observability: {
      enabled: true,
    },
    domains: ["dioform-demo.dioxus.cc"],
    env: {
      ASSETS: bindings.assets(),
    },
    assets: {
      notFoundHandling: "single-page-application",
      runWorkerFirst: ["/api/*"],
    },
  },
});
