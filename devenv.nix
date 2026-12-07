{ pkgs, ... }:

{
  # Required by arborium
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  packages = with pkgs; [
    just
    jq

    lld

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  # The demo's end-to-end tests and screenshots (`just demo-e2e`, `just demo-screenshots`), at the
  # Playwright version demo/package-lock.json pins. The tests run the `chromium` channel and keep
  # videos of failures (ffmpeg); the screenshot script runs the default headless shell.
  browsers.playwright = {
    enable = true;
    packageLock = ./demo/package-lock.json;
    browsers = [
      "chromium"
      "chromium-headless-shell"
      "ffmpeg"
    ];
  };

  # `dx`, wasm-bindgen and wasm-opt at the versions demo/Cargo.lock pins
  # (`just demo-build`, `just demo-build-fullstack`, `just demo-components`).
  dioxus = {
    enable = true;

    cargoLock = ./demo/Cargo.lock;
  };

  # Builds the demo's Cloudflare Worker (`just demo-build`), at the version
  # demo/Cargo.lock pins.
  worker-build = {
    enable = true;

    cargoLock = ./demo/Cargo.lock;
  };

  # Deploys the demo (`just demo-deploy`, `just demo-preview`).
  wrangler.enable = true;

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" ];
    };

    javascript = {
      enable = true;

      npm.enable = true;
    };

    tailwindcss = {
      enable = true;
    };
  };
}
