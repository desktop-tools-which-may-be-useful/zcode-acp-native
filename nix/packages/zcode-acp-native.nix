{
  lib,
  rustPlatform,
  self,
  sources ? null,
  stackLib ? null,
}:
rustPlatform.buildRustPackage {
  pname = "zcode-acp-native";
  version = "0.2.2";
  src = self;
  cargoLock.lockFile = "${self}/Cargo.lock";
  cargoBuildFlags = [ "-p" "zcode-acp-native" ];

  meta = {
    description = "Native ACP stdio bridge for a running zcode-server";
    homepage = "https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native";
    license = lib.licenses.asl20;
    mainProgram = "zcode-acp-native";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
      "x86_64-darwin"
      "aarch64-darwin"
    ];
  };
}
