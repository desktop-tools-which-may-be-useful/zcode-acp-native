# Updating

`nix/sources.nix` is the single source of truth for ZCode desktop AppImage and server archive versions and hashes.

Run manually:

```bash
python3 nix/updates/update.py
```

Environment overrides:

- `ZCODE_UPDATE_FORCE_VERSION` — pin a version
- `ZCODE_CDN_BASE` — alternate CDN root
- `ZCODE_UPDATE_DRY_RUN=1` — validate without writing
- `ZCODE_UPDATE_SOURCES` — override the sources file path

The GitHub Actions `Update ZCode sources` workflow runs weekly and opens a PR when `sources.nix` changes. `nix flake update` remains separate for nixpkgs and other flake inputs.
