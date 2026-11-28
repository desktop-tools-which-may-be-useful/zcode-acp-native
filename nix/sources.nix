# Single source of truth for all vendored ZCode assets.
# Managed by nix/updates/update.py; do not edit hashes by hand unless testing.
{
  version = "4.0.0";

  desktop = {
    x86_64-linux = {
      arch = "x64";
      name = "ZCode-4.0.0-linux-x64.AppImage";
      sha256 = "sha256-LO3F/O7h/8x0sAzKKSv6hlIs9yAbqLyT0MVQC2/vzEc=";
    };
    aarch64-linux = {
      arch = "arm64";
      name = "ZCode-4.0.0-linux-arm64.AppImage";
      sha256 = "sha256-79dOo9WwxUCtfim4quNkzYS8DZI0zzj/x9gM9eOehdI=";
    };
  };

  server = {
    x86_64-linux = {
      name = "zcode-server-linux-x64.tar.gz";
      sha256 = "sha256-5o8de5RTa5Uwg0i5+YEC15IFnjyf5FpZJmDwev1esxo=";
      size = 97544737;
    };
    aarch64-linux = {
      name = "zcode-server-linux-arm64.tar.gz";
      sha256 = "sha256-ObH5dWCglWR+/zmknjR12bPKYRr2YdIwM7fttL3+tgA=";
      size = 96716929;
    };
  };
}
