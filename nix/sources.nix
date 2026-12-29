# Single source of truth for all vendored ZCode assets.
# Managed by nix/updates/update.py; do not edit hashes by hand unless testing.
{
  version = "4.2.3";

  desktop = {
    x86_64-linux = {
      arch = "x64";
      name = "ZCode-4.2.3-linux-x64.AppImage";
      sha256 = "sha256-W3hkiYyOm9S56LW8RZutyNGigeGwlV/GwYeIkNUwdEk=";
    };
    aarch64-linux = {
      arch = "arm64";
      name = "ZCode-4.2.3-linux-arm64.AppImage";
      sha256 = "sha256-blahvJtDCb6MDYfz/3zsGgNWWPC6489rgwEd65IdRDc=";
    };
  };

  server = {
    x86_64-linux = {
      name = "zcode-server-linux-x64.tar.gz";
      sha256 = "sha256-MachCl75AL18Yut6Bcgs+qE8vGuzHX1P/CpyiLbVahw=";
      size = 97544737;
    };
    aarch64-linux = {
      name = "zcode-server-linux-arm64.tar.gz";
      sha256 = "sha256-d2mRwq7IXMzzRk1/e5vaQRZl8+8W2XZxlh7DXRDXMFw=";
      size = 96716929;
    };
    x86_64-darwin = {
      name = "zcode-server-darwin-x64.tar.gz";
      sha256 = "sha256-oEx20AhVftdGAgt5tjqAknUCZUETJtbyJ0MZO7cKfEc=";
      size = 86897934;
    };
    aarch64-darwin = {
      name = "zcode-server-darwin-arm64.tar.gz";
      sha256 = "sha256-1JlGszP5mZwm4bnVBxWqTaQKVXXLsjafWaReNsluklI=";
      size = 85074409;
    };
  };
}
