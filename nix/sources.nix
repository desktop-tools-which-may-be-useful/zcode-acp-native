# Single source of truth for all vendored ZCode assets.
# Managed by nix/updates/update.py; do not edit hashes by hand unless testing.
{
  version = "4.2.4";

  desktop = {
    x86_64-linux = {
      arch = "x64";
      name = "ZCode-4.2.4-linux-x64.AppImage";
      sha256 = "sha256-eMHb2VkUct+SVurIaFzZeFZ+ztvx+LShqBEDfxijD+U=";
    };
    aarch64-linux = {
      arch = "arm64";
      name = "ZCode-4.2.4-linux-arm64.AppImage";
      sha256 = "sha256-jdk1ZrvYN2pnHUlYAL+lIxtQXOf7qHXWV8lJWiQ7XyQ=";
    };
  };

  server = {
    x86_64-linux = {
      name = "zcode-server-linux-x64.tar.gz";
      sha256 = "sha256-OhzQYtwxlWiAbHtRc/+93lLMmOMytKdyb0nzEcuKv0Q=";
      size = 97544737;
    };
    aarch64-linux = {
      name = "zcode-server-linux-arm64.tar.gz";
      sha256 = "sha256-AX7CecEj+YjUVKsCk4JqmQOPs+yBIg+jHfOwjfWmiNc=";
      size = 96716929;
    };
    x86_64-darwin = {
      name = "zcode-server-darwin-x64.tar.gz";
      sha256 = "sha256-MxGcpZQ+QwW9xuDm4zJpTSz+eZQrutszo3ULoVdCL40=";
      size = 86897934;
    };
    aarch64-darwin = {
      name = "zcode-server-darwin-arm64.tar.gz";
      sha256 = "sha256-qBxxWS+Ckz9d37g2E4K4UwzI26jdudeGALWWK5F66HE=";
      size = 85074409;
    };
  };
}
