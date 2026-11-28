{ sources }:
rec {
  cdnBase = "https://cdn-zcode.z.ai/zcode/electron/releases";

  desktopUrl = version: asset: "${cdnBase}/${version}/linux-${asset.arch}/${asset.name}";

  serverUrl = version: asset: "${cdnBase}/${version}/${asset.name}";

  assetFor =
    group: system: sources.${group}.${system} or (throw "zcode: no ${group} release for ${system}");

  desktopAssetFor = system: assetFor "desktop" system;
  serverAssetFor = system: assetFor "server" system;
}
