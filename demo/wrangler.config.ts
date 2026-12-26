import { defineWranglerConfig } from "wrangler/experimental-config";

export default defineWranglerConfig({
  noBundle: true,
  // Playwright serves the already built Worker and SPA.
  build: process.env.DEMO_PRODUCTION === "1" ? undefined : {
    command: "just bundle",
  },
  assetsDirectory: "dist/public",
});
