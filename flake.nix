{
  description = "ZCode ACP stack: native ACP bridge, terminal front end and server packages";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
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
      nur-DataEraserC,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      lib = nixpkgs.lib;

      sources = import ./nix/sources.nix;
      stackLib = import ./nix/lib.nix { inherit sources; };

      packagesFor =
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            config.allowUnfree = true;
          };
          martty = nur-DataEraserC.legacyPackages.${system}.martty;
          call = path: args: pkgs.callPackage path ({ inherit sources stackLib; } // args);
        in
        rec {
          zcode = call ./nix/packages/zcode.nix { };
          zcode-cli = call ./nix/packages/zcode-cli.nix { inherit zcode; };
          zcode-server = call ./nix/packages/zcode-server.nix { inherit zcode-cli; };
          zcode-tui = call ./nix/packages/zcode-tui.nix { };
          zcode-acp-native = call ./nix/packages/zcode-acp-native.nix { inherit self; };
          zcode-acp-tui = call ./nix/packages/zcode-acp-tui.nix {
            inherit martty zcode-acp-native;
          };
          default = zcode-acp-native;
        };
    in
    {
      packages = lib.genAttrs systems packagesFor;

      overlays.default = final: prev: {
        zcode = self.packages.${prev.stdenv.hostPlatform.system}.zcode;
        zcode-cli = self.packages.${prev.stdenv.hostPlatform.system}.zcode-cli;
        zcode-server = self.packages.${prev.stdenv.hostPlatform.system}.zcode-server;
        zcode-tui = self.packages.${prev.stdenv.hostPlatform.system}.zcode-tui;
        zcode-acp-native = self.packages.${prev.stdenv.hostPlatform.system}.zcode-acp-native;
        zcode-acp-tui = self.packages.${prev.stdenv.hostPlatform.system}.zcode-acp-tui;
      };

      nixosModules.default = import ./nix/modules/default.nix;

      lib = stackLib // {
        inherit sources;
      };

      checks = lib.genAttrs systems (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            config.allowUnfree = true;
          };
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
          pkgs = import nixpkgs {
            inherit system;
            config.allowUnfree = true;
          };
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
