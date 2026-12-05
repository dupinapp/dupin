{
  perSystem =
    {
      config,
      pkgs,
      rustToolchain,
      ...
    }:
    let
      rustWithEditorSupport = rustToolchain.override (old: {
        extensions = old.extensions ++ [
          "rust-src"
          "rust-analyzer"
        ];
      });
      windowsCompiler = pkgs.pkgsCross.mingwW64.stdenv.cc;
      extensionAuthoring = [
        config.packages.rolldown
        pkgs.typescript
      ];
      formatters = with pkgs; [
        nufmt
        config.treefmt.build.wrapper
        typos
        oxfmt
        actionlint
        zizmor
        gitleaks
      ];
      docsImageEncoders = with pkgs; [
        oxipng
        imagemagick
        libwebp
        ffmpeg-headless
      ];
      webDemoLinkers = with pkgs; [
        lld
        wasm-bindgen-cli_0_2_130
      ];
    in
    {
      devShells.default = pkgs.mkShell {
        inputsFrom = [ config.packages.dupin.baseline ];
        packages =
          with pkgs;
          [
            rustWithEditorSupport
            windowsCompiler
            nushell
            nodejs
            config.packages.pnpm
            config.packages.blacksmith
            just
            config.packages.cargo-hawk
          ]
          ++ extensionAuthoring
          ++ formatters
          ++ docsImageEncoders
          ++ webDemoLinkers
          ++ [ config.repo-hooks.runner ];
        DUPIN_CAPTION_FONT = "${pkgs.inter}/share/fonts/truetype/InterVariable.ttf";
        CC_x86_64_pc_windows_gnu = "${windowsCompiler}/bin/x86_64-w64-mingw32-gcc";
        inherit (config.repo-hooks) shellHook;
      };
    };
}
