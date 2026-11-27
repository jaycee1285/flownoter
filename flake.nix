{
  description = "ferrinode - visualization layer for joverse";

  inputs = {
    config.url = "github:jaycee1285/config";
    nixpkgs.follows = "config/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, config, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        libs = config.lib.runtimeLibs pkgs;

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
          targets = [
            "x86_64-unknown-linux-gnu"
            "aarch64-linux-android"
            "armv7-linux-androideabi"
            "i686-linux-android"
            "x86_64-linux-android"
          ];
        };

        ndkVersion = "27.2.12479018";

        runtimeLibs = libs.tauri;

        buildInputs = runtimeLibs ++ (with pkgs; [
          atk
          harfbuzz
          libxcb
          librsvg
          wayland-protocols
        ]);

        nativeBuildInputs = with pkgs; [
          pkg-config
          gobject-introspection
          wrapGAppsHook3
        ];

      in
      {
        devShells.default = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;

          packages = with pkgs; [
            # Node.js runtime
            nodejs_22

            # Bun package manager
            bun

            # Rust toolchain
            rustToolchain
            cargo-tauri

            # Development utilities
            just
            jdk17
            patchelf
          ];

          # Environment variables for building
          OPENSSL_DIR = "${pkgs.openssl.dev}";
          OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
          OPENSSL_INCLUDE_DIR = "${pkgs.openssl.dev}/include";

          # pkg-config path for native dependencies
          PKG_CONFIG_PATH = pkgs.lib.makeSearchPath "lib/pkgconfig" [
            pkgs.glib.dev
            pkgs.gtk3.dev
            pkgs.webkitgtk_4_1.dev
            pkgs.libsoup_3.dev
            pkgs.cairo.dev
            pkgs.pango.dev
            pkgs.gdk-pixbuf.dev
            pkgs.atk.dev
            pkgs.harfbuzz.dev
            pkgs.openssl.dev
            pkgs.dbus.dev
            pkgs.wayland.dev
            pkgs.libxkbcommon.dev
          ];

          shellHook = ''
            # Library path for runtime
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath runtimeLibs}:$LD_LIBRARY_PATH"

            # GIO modules for HTTPS support
            export GIO_MODULE_DIR="${pkgs.glib-networking}/lib/gio/modules"

            # WebKit settings
            export WEBKIT_DISABLE_COMPOSITING_MODE=1
            # Use the flake's Mesa for EGL/GBM: a system Mesa that differs from the locked
            # nixpkgs aborts WebKit with EGL_BAD_PARAMETER (same fix as DayLight, 2026-11-15).
            export __EGL_VENDOR_LIBRARY_FILENAMES="${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json"
            export LIBGL_DRIVERS_PATH="${pkgs.mesa}/lib/dri"
            export GBM_BACKENDS_PATH="${pkgs.mesa}/lib/gbm"

            # XDG for proper Wayland detection
            export XDG_DATA_DIRS="${pkgs.gtk3}/share/gsettings-schemas/${pkgs.gtk3.name}:${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:$XDG_DATA_DIRS"

            # Android (same shared Nix SDK/NDK as DayLight)
            export PATH="$HOME/.cargo/bin:$PATH"
            export JAVA_HOME="${pkgs.jdk17}"
            ANDROID_SDK_OUTPUT="$(nix build --no-link --print-out-paths "$HOME/repos/config#android-sdk")"
            export ANDROID_HOME="$ANDROID_SDK_OUTPUT/libexec/android-sdk"
            export ANDROID_SDK_ROOT="$ANDROID_HOME"
            export NDK_HOME="$ANDROID_HOME/ndk/${ndkVersion}"
            export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"
            export LD_LIBRARY_PATH="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/lib64:$LD_LIBRARY_PATH"

            echo "══════════════════════════════════════════════"
            echo "  ferrinode dev environment"
            echo "══════════════════════════════════════════════"
            echo "  bun install        - Install JS dependencies"
            echo "  bun run tauri dev  - Run Tauri in dev mode"
            echo "  bun run build      - Build frontend"
            echo "══════════════════════════════════════════════"
          '';
        };
      }
    );
}
