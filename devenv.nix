{ pkgs, lib, ... }:
{
  languages = {
    rust = {
      enable = true;

      channel = "nightly";

      components = [
        "rustc"
        "cargo"
        "clippy"
        "rustfmt"
        "rust-analyzer"
      ];

      targets = [
        "wasm32-unknown-unknown"
      ];
    };
  };

  packages = with pkgs; [
    just
    bacon
    sqlite
    leptosfmt
    cargo-leptos
    cargo-seek
    cargo-nextest

    sqlx-cli
    stylance-cli
    wasm-bindgen-cli

    dart-sass
  ];

  git-hooks.hooks = {
    rustfmt = {
      enable = true;

      settings.check = false;
    };

    clippy = {
      enable = true;

      settings.denyWarnings = true;
    };
  };

  env.LD_LIBRARY_PATH = lib.makeLibraryPath [
    pkgs.openssl
  ];

  dotenv.enable = true;
}
