{
  lib,
  stdenv,
  fetchurl,
  appimageTools,
  sources,
  stackLib,
}:
let
  version = sources.version;
  asset = stackLib.desktopAssetFor stdenv.hostPlatform.system;

  src = fetchurl {
    url = stackLib.desktopUrl version asset;
    inherit (asset) sha256;
  };

  contents = appimageTools.extract {
    pname = "zcode";
    inherit version src;
  };

  # ZCode is a VS Code fork, but its AppImage launcher passes none of the
  # Wayland arguments that buildVscode (and therefore Trae) adds, and that
  # workbuddy and lobsterai add in their wrappers. A second wrapper here keeps
  # every Electron app in this directory on the same backend with the same IME
  # behaviour. The block expands only when both NIXOS_OZONE_WL and
  # WAYLAND_DISPLAY are set, so an X11 session is untouched.
  launcher = ''
    #!/bin/sh
    exec "@out@/bin/.zcode-unwrapped" \
      ''${NIXOS_OZONE_WL:+''${WAYLAND_DISPLAY:+--ozone-platform-hint=auto --enable-features=WaylandWindowDecorations --enable-wayland-ime=true --wayland-text-input-version=3}} \
      "$@"
  '';
in
appimageTools.wrapType2 {
  pname = "zcode";
  inherit version src;
  __structuredAttrs = true;
  strictDeps = true;

  extraInstallCommands = ''
    install -Dm644 ${contents}/zcode.desktop $out/share/applications/zcode.desktop
    substituteInPlace $out/share/applications/zcode.desktop \
      --replace-fail 'Exec=AppRun' 'Exec=zcode'
    install -Dm644 ${contents}/zcode.png $out/share/pixmaps/zcode.png

    mv "$out/bin/zcode" "$out/bin/.zcode-unwrapped"
    printf '%s\n' ${lib.escapeShellArg launcher} > "$out/bin/zcode"
    substituteInPlace "$out/bin/zcode" --replace-fail '@out@' "$out"
    chmod +x "$out/bin/zcode"
  '';

  passthru = {
    updateScript = [ (toString ../updates/update.py) ];
    contents = contents;
  };

  meta = {
    description = "AI coding workspace by Z.ai with multi-agent development";
    homepage = "https://zcode.z.ai/";
    license = lib.licenses.asl20;
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    maintainers = import ../maintainers.nix;
    mainProgram = "zcode";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
    ];
  };
}
