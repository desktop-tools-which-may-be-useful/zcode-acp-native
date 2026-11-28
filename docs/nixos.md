# NixOS module

Import `inputs.zcode-acp-native.nixosModules.default` and enable:

```nix
modules.zcode-acp-native = {
  enable = true;
  # package defaults come from the overlay or the flake input
};
```

## Options

| Option | Type | Description |
|---|---|---|
| `enable` | bool | install the stack |
| `package` | package | bridge package |
| `tuiPackage` | null \| package | Martty front end |
| `cliPackage` | null \| package | vendor `zcode-cli` |
| `serverPackage` | null \| package | `zcode-server` |
| `serverRoot` | null \| string | data root; default `$HOME/.zcode/server` |
| `takeOver` | bool | allow starting in a desktop-owned root |

The module creates no systemd unit. Server lifecycle is owned by the bridge.
