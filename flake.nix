{
  description = "Native ACP stdio bridge for a running zcode-server";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "zcode-acp-native";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          meta = {
            description = "Native ACP stdio bridge for a running zcode-server";
            license = pkgs.lib.licenses.asl20;
            mainProgram = "zcode-acp-native";
            platforms = systems;
          };
        };
        zcode-acp-native = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      });

      nixosModules.default = import ./nix/module.nix;
      overlays.default = _final: prev: {
        zcode-acp-native = self.packages.${prev.stdenv.hostPlatform.system}.default;
      };
    };
}
