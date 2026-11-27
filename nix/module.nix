# NixOS module for the native ACP bridge.
#
# The bridge itself never depends on systemd or Nix: this module only puts the
# binaries on PATH and (optionally) pins the server binary/root. A systemd unit
# is deliberately not created — the bridge owns the on-demand lifecycle.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.modules.zcode-acp-native;
in
{
  options.modules.zcode-acp-native = {
    enable = lib.mkEnableOption "the native ACP bridge for a zcode-server";

    package = lib.mkOption {
      type = lib.types.package;
      description = "Package providing `zcode-acp-native`.";
    };

    serverPackage = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      description = ''
        Package providing `zcode-server`. When set, the wrapper pins its
        executable via ZCODE_SERVER_BIN and installs it; when null, the wrapper
        resolves `zcode-server` from PATH.
      '';
    };

    serverRoot = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        Optional absolute data root. Defaults to `$HOME/.zcode/server`, which
        shares credentials and sessions with the desktop/TUI. Any other root is
        a separate account/state tree and needs its own credentials.
      '';
    };

    takeOver = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Allow starting an on-demand server in a root that a desktop-managed
        service normally owns. Leave false: the bridge will attach or fail
        with a clear message instead of fighting the desktop service.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    environment.systemPackages =
      [ cfg.package ]
      ++ lib.optional (cfg.serverPackage != null) cfg.serverPackage;

    environment.sessionVariables = lib.mkMerge [
      (lib.mkIf (cfg.serverPackage != null) {
        ZCODE_SERVER_BIN = "${cfg.serverPackage}/bin/zcode-server";
      })
      (lib.mkIf (cfg.serverRoot != null) {
        ZCODE_ACP_SERVER_ROOT = cfg.serverRoot;
      })
      (lib.mkIf cfg.takeOver {
        ZCODE_ACP_TAKE_OVER = "1";
      })
    ];
  };
}
