# Single source of truth for all vendored ZCode assets.
# Managed by nix/updates/update.py; do not edit hashes by hand unless testing.
{
  version = "4.2.1";

  desktop = {
    x86_64-linux = {
      arch = "x64";
      name = "ZCode-4.2.1-linux-x64.AppImage";
      sha256 = "sha256-Ma4v5lm9LbTze2dUZbNZP4VAd2EyhNnwIsCYwUbWks0=";
    };
    aarch64-linux = {
      arch = "arm64";
      name = "ZCode-4.2.1-linux-arm64.AppImage";
      sha256 = "sha256-pi3jGlQtOVrfJ9XOaq6BYdzoOT7dkTfoSUtb9XfZFlg=";
    };
  };

  server = {
    x86_64-linux = {
      name = "zcode-server-linux-x64.tar.gz";
      sha256 = "sha256-kGd4g/GwU5JFQdn95sy51UTxG4pfB7jHVw0jKhC6LrI=";
      size = 97544737;
    };
    aarch64-linux = {
      name = "zcode-server-linux-arm64.tar.gz";
      sha256 = "sha256-Y9fzbLIJ1+pdymoDVcmX5CBBYfsJhQ+25Ml4t/4gp3k=";
      size = 96716929;
    };
    x86_64-darwin = {
      name = "zcode-server-darwin-x64.tar.gz";
      sha256 = "sha256-lAEM0Ry1SwCl1dDGAQEAEaqx79P9g1VRsNJmMOaIXts=";
      size = 86897934;
    };
    aarch64-darwin = {
      name = "zcode-server-darwin-arm64.tar.gz";
      sha256 = "sha256-2MENnXAv442VQcMEVAfrZ1BA/fmFqJsB84WTjf+qqzk=";
      size = 85074409;
    };
  };
}
