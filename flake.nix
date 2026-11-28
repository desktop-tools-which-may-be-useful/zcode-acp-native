{
  description = "ZCode ACP stack: native ACP bridge, terminal front end and server packages";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # nixpkgs 26.11 dropped x86_64-darwin; the 26.05 branch still supports it.
    nixpkgs-darwin.url = "github:NixOS/nixpkgs/nixpkgs-26.05-darwin";
    # martty is an external dependency of zcode-acp-tui; keep it in NUR until
    # it is vendored here. Only this package is consumed from the input.
    nur-DataEraserC = {
      url = "github:DataEraserC/nur-packages";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      nixpkgs-darwin,
      nur-DataEraserC,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      lib = nixpkgs.lib;
      nixpkgsFor =
        system:
        import (if system == "x86_64-darwin" then nixpkgs-darwin else nixpkgs) {
          inherit system;
          config.allowUnfree = true;
        };

      sources = import ./nix/sources.nix;
      stackLib = import ./nix/lib.nix { inherit sources; };

      packagesFor =
        system:
        let
          pkgs = nixpkgsFor system;
          isLinux = pkgs.stdenv.hostPlatform.isLinux;
          martty =
            if system == "x86_64-darwin" then
              null
            else
              nur-DataEraserC.legacyPackages.${system}.martty or null;
          call = path: args: pkgs.callPackage path ({ inherit sources stackLib; } // args);

          zcode = if isLinux then call ./nix/packages/zcode.nix { } else null;
          zcode-cli =
            if isLinux && zcode != null then
              call ./nix/packages/zcode-cli.nix { inherit zcode; }
            else
              null;
          zcode-acp-native = call ./nix/packages/zcode-acp-native.nix { inherit self; };
        in
        {
          zcode-server = call ./nix/packages/zcode-server.nix { inherit zcode-cli; };
          zcode-tui = call ./nix/packages/zcode-tui.nix { };
          inherit zcode-acp-native;
          default = zcode-acp-native;
        }
        // lib.optionalAttrs (zcode != null) { inherit zcode; }
        // lib.optionalAttrs (zcode-cli != null) { inherit zcode-cli; }
        // lib.optionalAttrs (martty != null) {
          zcode-acp-tui = call ./nix/packages/zcode-acp-tui.nix {
            inherit martty zcode-acp-native;
          };
        };
    in
    {
      packages = lib.genAttrs systems packagesFor;

      overlays.default =
        final: prev:
        let
          pkgsForSystem = self.packages.${prev.stdenv.hostPlatform.system} or { };
        in
        lib.filterAttrs (_: value: value != null) {
          zcode = pkgsForSystem.zcode or null;
          zcode-cli = pkgsForSystem.zcode-cli or null;
          zcode-server = pkgsForSystem.zcode-server or null;
          zcode-tui = pkgsForSystem.zcode-tui or null;
          zcode-acp-native = pkgsForSystem.zcode-acp-native or null;
          zcode-acp-tui = pkgsForSystem.zcode-acp-tui or null;
        };

      nixosModules.default = import ./nix/modules/default.nix;

      lib = stackLib // {
        inherit sources;
      };

      checks = lib.genAttrs systems (
        system:
        let
          pkgs = nixpkgsFor system;
          pkgsForSystem = self.packages.${system};
        in
        {
          all-packages = pkgs.symlinkJoin {
            name = "zcode-stack-all-packages";
            paths = builtins.attrValues (builtins.removeAttrs pkgsForSystem [ "default" ]);
          };
        }
      );

      devShells = lib.genAttrs systems (
        system:
        let
          pkgs = nixpkgsFor system;
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              clippy
              rustc
              rustfmt
              nixfmt
              nodejs_24
              python3
            ];
          };
        }
      );
    };
}
